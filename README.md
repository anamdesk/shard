# SHARD

### Ultra-Fast Native Image Optimizer by **anamdesk**

**SHARD** is a high-performance, privacy-focused image compression tool built with **Rust** and **Svelte**. Designed with a clean macOS-native aesthetic, it offers professional-grade optimization without the bloat.

---

## 🚀 Core Philosophy

* **Multi-Engine Power:** Optimized via OxiPNG, Imagequant, and WebP for both lossless and lossy compression.
* **Native Performance:** Zero-overhead execution powered by a dedicated Rust backend.
* **Intuitive Workflow:** A seamless, drag-and-drop experience built for the modern desktop.
* **Privacy First:** All processing occurs locally on your machine. No cloud uploads, no tracking.

---

## 🛠 Technology Stack

| Layer | Technology |
| --- | --- |
| **Backend** | Rust v1.94+ / Tauri v2 |
| **Frontend** | SvelteKit / TypeScript |
| **Runtime** | Bun v1.3+ |
| **Design** | Apple Human Interface Guidelines (Glassmorphism) |

---

## 💻 Development Setup

Since your environment is already configured for Apple Silicon with dual architecture support, follow these steps to get started:

### 1. Clone & Install

```bash
git clone https://github.com/anamdesk/shard.git
cd shard
bun install

```

### 2. Run in Dev Mode

This will launch the application natively on your arm64 architecture:

```bash
bun tauri dev

```

---

## 📦 Production Build

Tauri compiles the Rust code into a highly optimized native binary.

### macOS (Universal Binary)

To support both Intel-based and Apple Silicon (M1/M2/M3) Macs in a single app bundle:

```bash
# Ensure targets are installed
rustup target add x86_64-apple-darwin aarch64-apple-darwin

# Build the Universal App
bun tauri build --target universal-apple-darwin

```

### Windows / Linux

To build for a specific platform:

```bash
bun tauri build

```

---

## 📂 Project Structure

```plaintext
├── src/                # SvelteKit Frontend
│   ├── routes/         # UI Pages (+page.svelte, +layout.ts)
│   └── app.html        # HTML Template
├── src-tauri/          # Rust Backend (Tauri)
│   ├── src/            # Core Logic (main.rs, lib.rs)
│   ├── icons/          # App Icons
│   ├── Cargo.toml      # Rust Dependencies
│   └── tauri.conf.json # Tauri Configuration
├── static/             # Static Assets
├── bun.lock            # Bun Lockfile
├── package.json        # Frontend Dependencies
└── vite.config.js      # Vite Configuration
```

---

## 🎨 App Icon Generation

To regenerate icons for all platforms using your source image:

```bash
bun tauri icon ./app-icon.png

```

---

> **Verified Env:** Mac M1 (arm64) | Rust 1.94 | Bun 1.3 | Node 24
> Crafted with care by **[anamdesk](https://www.google.com/search?q=https://github.com/anamdesk)**