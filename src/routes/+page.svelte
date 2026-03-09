<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open } from "@tauri-apps/plugin-dialog";
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWebview } from "@tauri-apps/api/webview";

  let statusMessage = "Ready to optimize";
  let isProcessing = false;
  let selectedPaths: string[] = [];
  let stats: any = null;
  
  // Progress & ETA Logic
  let progress = 0;
  let startTime: number;
  let timeRemaining = "";
  
  let optimizationLevel = 3; 
  let stripMetadata = true;
  let isOver = false;

  onMount(async () => {
    // 1. Progress Listener from Rust
    const unlistenProgress = await listen("progress_update", (event) => {
      progress = event.payload as number;
      
      // Calculate ETA
      const elapsed = (Date.now() - startTime) / 1000;
      const estimatedTotal = elapsed / (progress / 100);
      const remaining = Math.round(estimatedTotal - elapsed);
      
      if (progress < 100 && remaining > 0) {
        timeRemaining = `~${remaining}s remaining`;
      } else {
        timeRemaining = "";
      }
    });

    // 2. macOS Native Drag & Drop
    const unlistenDrag = await getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type === 'hover') {
        isOver = true;
      } else if (event.payload.type === 'drop') {
        isOver = false;
        selectedPaths = event.payload.paths;
        stats = null;
        statusMessage = `${selectedPaths.length} file(s) ready.`;
      } else {
        isOver = false;
      }
    });

    return () => {
      unlistenProgress();
      unlistenDrag();
    };
  });

  async function handlePick() {
    const selected = await open({
      multiple: true,
      filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp'] }]
    });
    if (selected && Array.isArray(selected)) {
      selectedPaths = selected;
      stats = null;
      statusMessage = `${selectedPaths.length} file(s) selected.`;
    }
  }

  async function runOptimization() {
    if (selectedPaths.length === 0) return;
    isProcessing = true;
    progress = 0;
    startTime = Date.now();
    statusMessage = "Engine is working...";

    try {
      const result: any = await invoke("compress_batch", { 
        inputPaths: selectedPaths,
        level: optimizationLevel,
        stripMeta: stripMetadata
      });
      stats = result;
      progress = 100;
      statusMessage = `✅ Success! Saved ${result.saved_kb} KB.`;
    } catch (err) {
      statusMessage = "Error: " + err;
    } finally {
      isProcessing = false;
      timeRemaining = "";
    }
  }

  function formatSize(bytes: number) {
    if (bytes === 0) return "0 B";
    const k = 1024;
    const sizes = ['B', 'KB', 'MB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
  }
</script>

<main>
  <div class="glass-panel {isOver ? 'drag-over' : ''}">
    <header>
      <div class="logo-group">
        <span class="logo-text">Shard</span><span class="pro-tag">PRO</span>
      </div>
      <span class="version">v1.2 Native</span>
    </header>

    <div 
      class="selection-card" 
      on:click={handlePick}
      on:keydown={(e) => (e.key === 'Enter' || e.key === ' ') && handlePick()}
      role="button"
      tabindex="0"
    >
      <div class="icon-circle">
        {#if selectedPaths.length > 1} 📚 {:else if selectedPaths.length === 1} 🖼️ {:else} 📥 {/if}
      </div>
      <div class="file-info">
        <span class="file-name">
          {selectedPaths.length > 0 
            ? (selectedPaths.length > 1 ? `${selectedPaths.length} Images Selected` : selectedPaths[0].split('/').pop())
            : "Choose or Drop Images"}
        </span>
        <span class="status-text {stats ? 'ready' : ''}">
          {stats ? `Saved ${stats.percentage.toFixed(1)}% in total` : "Supports PNG, JPG, WebP"}
        </span>
      </div>
    </div>

    <div class="stats-grid">
      <div class="stat-item">
        <span class="stat-label">Original</span>
        <span class="stat-value">{stats ? formatSize(stats.old_size) : (selectedPaths.length > 0 ? '---' : '0 MB')}</span>
      </div>
      <div class="stat-item">
        <span class="stat-label">Optimized</span>
        <span class="stat-value {stats ? 'success' : ''}">{stats ? formatSize(stats.new_size) : '---'}</span>
      </div>
    </div>

    {#if isProcessing}
      <div class="progress-section">
        <div class="progress-header">
          <span class="progress-title">Optimizing Assets</span>
          <span class="progress-eta">{timeRemaining}</span>
        </div>
        <div class="progress-track">
          <div class="progress-fill" style="width: {progress}%"></div>
        </div>
      </div>
    {/if}

    <div class="settings-section">
      <div class="control-block">
        <div class="control-row">
          <div class="label-group">
            <span class="main-label">Quality Level</span>
            <span class="sub-label">Balance quality vs file size</span>
          </div>
          <span class="lv-tag">Lv. {optimizationLevel}</span>
        </div>
        <input type="range" min="1" max="6" bind:value={optimizationLevel} />
      </div>

      <div class="control-row">
        <div class="label-group">
          <span class="main-label">Strip Metadata</span>
          <span class="sub-label">Privacy: Remove EXIF/GPS data</span>
        </div>
        <input type="checkbox" bind:checked={stripMetadata} class="macos-checkbox" />
      </div>
    </div>

    <button class="btn-primary" on:click={runOptimization} disabled={isProcessing || selectedPaths.length === 0}>
      {#if isProcessing}
        Processing {progress.toFixed(0)}%
      {:else}
        {selectedPaths.length > 0 ? `Optimize ${selectedPaths.length} Files` : "Select Files to Start"}
      {/if}
    </button>

    <footer>
      <p class="status-msg">{statusMessage}</p>
      <p class="owner-tag">Product by <span>anamdesk</span></p>
    </footer>
  </div>
</main>

<style>
  /* Base Styles from previous versions */
  :global(body) {
    margin: 0; padding: 0; background: #000;
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", sans-serif;
    color: #fff; display: flex; align-items: center; justify-content: center;
    height: 100vh; -webkit-font-smoothing: antialiased;
  }

  .glass-panel {
    width: 360px;
    background: rgba(28, 28, 30, 0.7);
    backdrop-filter: blur(50px) saturate(210%);
    border: 0.5px solid rgba(255, 255, 255, 0.15);
    border-radius: 28px;
    padding: 24px;
    box-shadow: 0 30px 60px rgba(0, 0, 0, 0.6);
    display: flex; flex-direction: column; gap: 20px;
    transition: all 0.3s ease;
  }

  .glass-panel.drag-over { border-color: #007aff; background: rgba(0, 122, 255, 0.1); transform: scale(1.02); }

  header { display: flex; justify-content: space-between; align-items: center; }
  .logo-text { font-weight: 800; font-size: 1.2rem; letter-spacing: -0.5px; }
  .pro-tag { font-size: 9px; background: #ff4500; padding: 2px 6px; border-radius: 4px; font-weight: 900; margin-left: 6px; }
  .version { font-size: 10px; color: rgba(255, 255, 255, 0.25); }

  .selection-card {
    background: rgba(255, 255, 255, 0.05);
    border: 0.5px solid rgba(255, 255, 255, 0.1);
    border-radius: 16px; padding: 16px;
    display: flex; align-items: center; gap: 14px;
    cursor: pointer; transition: 0.2s;
  }
  .selection-card:hover { background: rgba(255, 255, 255, 0.08); }

  .icon-circle { width: 44px; height: 44px; background: rgba(255,255,255,0.05); border-radius: 12px; display: flex; align-items: center; justify-content: center; font-size: 20px; }
  .file-name { font-weight: 600; font-size: 14px; display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 220px; }
  .status-text { font-size: 11px; color: rgba(255, 255, 255, 0.4); }
  .status-text.ready { color: #30d158; font-weight: 600; }

  .stats-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
  .stat-item { background: rgba(0, 0, 0, 0.2); padding: 12px; border-radius: 14px; border: 0.5px solid rgba(255,255,255,0.05); }
  .stat-label { font-size: 9px; font-weight: 700; color: rgba(255, 255, 255, 0.3); text-transform: uppercase; display: block; margin-bottom: 4px; }
  .stat-value { font-size: 15px; font-weight: 600; font-family: "SF Mono", monospace; }
  .stat-value.success { color: #30d158; }

  /* Progress Bar UI */
  .progress-section { padding: 0 4px; }
  .progress-header { display: flex; justify-content: space-between; margin-bottom: 6px; }
  .progress-title { font-size: 10px; font-weight: 700; color: #007aff; text-transform: uppercase; }
  .progress-eta { font-size: 10px; color: rgba(255,255,255,0.4); font-family: "SF Mono", monospace; }
  .progress-track { height: 4px; background: rgba(255, 255, 255, 0.1); border-radius: 2px; overflow: hidden; }
  .progress-fill { height: 100%; background: #007aff; box-shadow: 0 0 10px rgba(0, 122, 255, 0.5); transition: width 0.3s ease-out; }

  .settings-section { background: rgba(0, 0, 0, 0.2); border-radius: 16px; padding: 16px; display: flex; flex-direction: column; gap: 18px; }
  .control-row { display: flex; justify-content: space-between; align-items: center; }
  .main-label { font-size: 13px; font-weight: 500; }
  .sub-label { font-size: 11px; color: rgba(255,255,255,0.4); display: block; }
  .lv-tag { color: #007aff; font-weight: 700; font-size: 11px; }

  input[type="range"] { -webkit-appearance: none; height: 4px; background: rgba(255,255,255,0.1); border-radius: 2px; width: 100%; margin-top: 8px; }
  input[type="range"]::-webkit-slider-thumb { -webkit-appearance: none; height: 18px; width: 18px; background: #fff; border-radius: 50%; border: 0.5px solid rgba(0,0,0,0.1); cursor: pointer; }

  .macos-checkbox { width: 18px; height: 18px; accent-color: #007aff; cursor: pointer; }

  .btn-primary {
    background: #007aff; color: #fff; border: none; padding: 14px; border-radius: 12px;
    font-weight: 600; font-size: 14px; cursor: pointer; transition: 0.2s;
    box-shadow: 0 4px 12px rgba(0, 122, 255, 0.3);
  }
  .btn-primary:hover:not(:disabled) { background: #0071eb; }
  .btn-primary:disabled { background: rgba(255, 255, 255, 0.1); color: rgba(255, 255, 255, 0.3); box-shadow: none; }

  footer { text-align: center; }
  .status-msg { font-size: 11px; color: #30d158; font-weight: 500; margin: 0; }
  .owner-tag { font-size: 9px; color: rgba(255, 255, 255, 0.15); text-transform: uppercase; letter-spacing: 1px; margin-top: 8px; }
  .owner-tag span { color: rgba(255, 255, 255, 0.3); font-weight: 700; }
</style>