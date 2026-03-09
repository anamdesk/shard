use std::path::PathBuf;
use std::fs;
use std::process::Command;
use serde::Serialize;
use tauri::Emitter; // Required for emitting progress events

// Engines
use lodepng;
use imagequant;
use oxipng::{optimize, Options, InFile, OutFile, StripChunks};
use image::{GenericImageView, codecs::jpeg::JpegEncoder};
use webp;

#[derive(Serialize, Clone)]
pub struct BatchResult {
    pub total_files: usize,
    pub old_size: u64,
    pub new_size: u64,
    pub saved_kb: u64,
    pub percentage: f64,
    pub last_output_path: String,
}

// --- INTERNAL ENGINES (Helpers) ---

async fn process_png(path: &PathBuf, level: u8, strip_meta: bool) -> Result<PathBuf, String> {
    let min_q = 95 - (level * 8); 
    let max_q = 100 - (level * 4);
    let bitmap = lodepng::decode32_file(path).map_err(|e| e.to_string())?;
    let mut liq = imagequant::new();
    let _ = liq.set_quality(min_q, max_q);
    let mut img = liq.new_image(bitmap.buffer, bitmap.width, bitmap.height, 0.0).map_err(|_| "IQ Error".to_string())?;
    let mut res = liq.quantize(&mut img).map_err(|_| "Quant Error".to_string())?;
    let (palette, pixels) = res.remapped(&mut img).map_err(|_| "Remap Error".to_string())?;
    let mut encoder = lodepng::Encoder::new();
    encoder.set_palette(&palette).unwrap();
    let compressed_data = encoder.encode(&pixels, bitmap.width, bitmap.height).unwrap();
    let temp_path = path.with_extension("temp_shard.png");
    fs::write(&temp_path, compressed_data).unwrap();
    let mut output_path = path.clone();
    let stem = path.file_stem().unwrap().to_str().unwrap();
    output_path.set_file_name(format!("{}_shard.png", stem));
    let mut oxipng_options = Options::from_preset(level.clamp(0, 6));
    oxipng_options.strip = if strip_meta { StripChunks::All } else { StripChunks::None };
    optimize(&InFile::Path(temp_path.clone()), &OutFile::Path { path: Some(output_path.clone()), preserve_attrs: true }, &oxipng_options).map_err(|e| e.to_string())?;
    let _ = fs::remove_file(temp_path);
    Ok(output_path)
}

async fn process_jpg(path: &PathBuf, level: u8) -> Result<PathBuf, String> {
    let img = image::open(path).map_err(|e| e.to_string())?;
    let quality = 100 - (level * 10);
    let mut output_path = path.clone();
    let stem = path.file_stem().unwrap().to_str().unwrap();
    output_path.set_file_name(format!("{}_shard.jpg", stem));
    let mut file = fs::File::create(&output_path).unwrap();
    let mut encoder = JpegEncoder::new_with_quality(&mut file, quality);
    encoder.encode(img.as_bytes(), img.width(), img.height(), img.color().into()).map_err(|e| e.to_string())?;
    Ok(output_path)
}

async fn process_webp(path: &PathBuf, level: u8) -> Result<PathBuf, String> {
    let img = image::open(path).map_err(|e| e.to_string())?;
    let quality = 95.0 - (level as f32 * 8.0);
    let (width, height) = img.dimensions();
    let rgba = img.to_rgba8();
    let encoder = webp::Encoder::from_rgba(rgba.as_raw(), width, height);
    let webp_data = encoder.encode(quality);
    let mut output_path = path.clone();
    let stem = path.file_stem().unwrap().to_str().unwrap();
    output_path.set_file_name(format!("{}_shard.webp", stem));
    fs::write(&output_path, &*webp_data).map_err(|e| e.to_string())?;
    Ok(output_path)
}

// --- TAURI COMMANDS ---

#[tauri::command]
async fn compress_batch(
    window: tauri::Window, // Added window access for emitting events
    input_paths: Vec<String>, 
    level: u8, 
    strip_meta: bool
) -> Result<BatchResult, String> {
    let mut total_old = 0;
    let mut total_new = 0;
    let mut last_path = String::new();
    let mut processed_count = 0;
    let total_to_process = input_paths.len();

    for (index, path_str) in input_paths.iter().enumerate() {
        let path = PathBuf::from(path_str);
        if !path.exists() { continue; }
        
        let initial_size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        
        let process_result = match ext.as_str() {
            "png" => process_png(&path, level, strip_meta).await,
            "jpg" | "jpeg" => process_jpg(&path, level).await,
            "webp" => process_webp(&path, level).await,
            _ => continue,
        };

        if let Ok(out_path) = process_result {
            total_old += initial_size;
            total_new += fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);
            last_path = out_path.to_string_lossy().to_string();
            processed_count += 1;
        }

        // Emit progress update after each file is handled
        let current_progress = ((index + 1) as f32 / total_to_process as f32) * 100.0;
        let _ = window.emit("progress_update", current_progress);
    }

    if processed_count == 0 { 
        return Err("No valid images were processed.".to_string()); 
    }

    let saved = total_old.saturating_sub(total_new);
    Ok(BatchResult {
        total_files: processed_count,
        old_size: total_old,
        new_size: total_new,
        saved_kb: saved / 1024,
        percentage: if total_old > 0 { (saved as f64 / total_old as f64) * 100.0 } else { 0.0 },
        last_output_path: last_path,
    })
}

#[tauri::command]
fn reveal_in_finder(path: String) {
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg("-R").arg(path).spawn();
}

// --- RUNNER ---
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init()) 
        .invoke_handler(tauri::generate_handler![
            compress_batch, 
            reveal_in_finder
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}