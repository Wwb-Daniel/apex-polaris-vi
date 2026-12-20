(() => {
  const isTauri = Boolean(window.__TAURI__ && window.__TAURI__.core);
  const invoke = isTauri
    ? (cmd, args = {}) => window.__TAURI__.core.invoke(cmd, args)
    : mockInvoke;
  const listen = isTauri
    ? (event, cb) => window.__TAURI__.event.listen(event, cb)
    : async () => () => {};

  let profiles = [];
  let config = null;
  let switches = null;
  let isRunning = false;
  let toastTimer = null;
  const logLines = [];

  const $ = (id) => document.getElementById(id);

  // ---- Toast notifications with Popover API + ariaNotify / live-region fallback ----
  function showToast(message) {
    const toast = $("app-toast");
    const msgEl = $("toast-message");
    msgEl.textContent = message;

    if (typeof document.ariaNotify === "function") {
      document.ariaNotify(message);
    } else {
      const sr = $("sr-announcer");
      sr.textContent = "";
      requestAnimationFrame(() => {
        sr.textContent = message;
      });
    }

    if (typeof toast.showPopover === "function") {
      try {
        toast.showPopover();
      } catch {
        // already open
      }
    } else {
      toast.classList.add(":popover-open");
    }

    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      if (toast.contains(document.activeElement)) return;
      if (typeof toast.hidePopover === "function") {
        try {
          toast.hidePopover();
        } catch {}
      } else {
        toast.classList.remove(":popover-open");
      }
    }, 4500);
  }

  // ---- Accessible Tabs with Keyboard Arrow Navigation ----
  function initTabs() {
    const tabs = Array.from(document.querySelectorAll('[role="tab"]'));
    const panels = Array.from(document.querySelectorAll('[role="tabpanel"]'));

    function selectTab(targetTab, focusIt = false) {
      for (const tab of tabs) {
        const active = tab === targetTab;
        tab.setAttribute("aria-selected", String(active));
        tab.tabIndex = active ? 0 : -1;
      }
      const panelId = targetTab.dataset.panel;
      for (const panel of panels) {
        panel.hidden = panel.id !== panelId;
      }
      if (focusIt) targetTab.focus();
    }

    tabs.forEach((tab, idx) => {
      tab.tabIndex = idx === 0 ? 0 : -1;
      tab.addEventListener("click", () => selectTab(tab));
      tab.addEventListener("keydown", (e) => {
        let next = -1;
        if (e.key === "ArrowRight") next = (idx + 1) % tabs.length;
        else if (e.key === "ArrowLeft") next = (idx - 1 + tabs.length) % tabs.length;
        else if (e.key === "Home") next = 0;
        else if (e.key === "End") next = tabs.length - 1;
        if (next >= 0) {
          e.preventDefault();
          selectTab(tabs[next], true);
        }
      });
    });
  }

  // ---- Render Profiles ----
  function renderProfiles() {
    const host = $("profiles-list");
    host.innerHTML = "";
    for (const p of profiles) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "profile-item";
      btn.setAttribute("role", "radio");
      const active = config && config.activeProfile === p.id;
      btn.setAttribute("aria-checked", String(active));
      btn.innerHTML = `
        <span class="profile-main">
          <span class="profile-name">${escapeHtml(p.name)}</span>
          <span class="profile-sub">${escapeHtml(p.subtitle)}</span>
        </span>
        <span class="profile-specs mono">
          <strong>${escapeHtml(p.resolution)}</strong>
          <span>${p.fgMode > 0 ? `FG ${p.fgMode}x` : "FG OFF"} · ${p.texMax}px</span>
        </span>
      `;
      btn.addEventListener("click", () => applyProfile(p));
      host.appendChild(btn);
    }
  }

  async function applyProfile(p) {
    config = {
      ...config,
      activeProfile: p.id,
      resolution: p.resolution,
      fgMode: p.fgMode,
      texMax: p.texMax,
      sharpen: p.sharpen,
      fpsCap: p.fpsCap,
      sunShadows: p.sunShadows,
      highLod: p.highLod,
      wave64Fix: p.wave64Fix,
      audioOn: p.audioOn,
      mouseLock: p.mouseLock,
      seriesS: p.seriesS,
      extraEnv: p.extraEnv,
    };
    syncConfigToForm();
    renderProfiles();
    await persistConfig();
    showToast(`Perfil aplicado: ${p.name}`);
  }

  function syncConfigToForm() {
    if (!config) return;
    $("active-profile-tag").textContent = config.activeProfile;
    $("cfg-resolution").value = config.resolution;
    $("cfg-fg").value = String(config.fgMode);
    $("cfg-texmax").value = String(config.texMax);
    $("cfg-fpscap").value = String(config.fpsCap);
    $("cfg-sun").checked = Boolean(config.sunShadows);
    $("cfg-lod").checked = Boolean(config.highLod);
    $("cfg-wave64").checked = Boolean(config.wave64Fix);
    $("cfg-audio").checked = Boolean(config.audioOn);
    $("cfg-mouselock").checked = Boolean(config.mouseLock);
    $("cfg-hud").checked = Boolean(config.showHud);
    $("cfg-game-exe").value = config.gameExe || "";
    $("cfg-victory-exe").value = config.victoryExe || "";
    $("cfg-extra-env").value = config.extraEnv || "";
  }

  function readFormIntoConfig() {
    config = {
      ...config,
      resolution: $("cfg-resolution").value,
      fgMode: Number($("cfg-fg").value),
      texMax: Number($("cfg-texmax").value),
      fpsCap: Math.max(0, Number($("cfg-fpscap").value) || 0),
      sunShadows: $("cfg-sun").checked,
      highLod: $("cfg-lod").checked,
      wave64Fix: $("cfg-wave64").checked,
      audioOn: $("cfg-audio").checked,
      mouseLock: $("cfg-mouselock").checked,
      showHud: $("cfg-hud").checked,
      gameExe: $("cfg-game-exe").value.trim(),
      victoryExe: $("cfg-victory-exe").value.trim(),
      extraEnv: $("cfg-extra-env").value.trim(),
    };
  }

  async function persistConfig() {
    try {
      await invoke("update_config", { config });
    } catch (err) {
      showToast(`Error guardando configuracion: ${err}`);
    }
  }

  // ---- Hardware Diagnostics ----
  async function refreshHardware() {
    if (!config) return;
    const hw = await invoke("get_hardware_info", {
      victoryExe: config.victoryExe,
      gameExe: config.gameExe,
    });
    $("hw-gpu").textContent = hw.gpuName;
    $("hw-cpu").textContent = `${hw.cpuName} (${hw.logicalCores}T)`;
    $("hw-mem").textContent = `${hw.ramTotalGb.toFixed(1)} GB RAM / ${hw.commitTotalGb.toFixed(1)} GB Commit`;

    setChip("chk-victory", hw.victoryFound);
    setChip("chk-agility", hw.agilitySdkFound);
    setChip("chk-shaders", hw.shaderReplaceFound);
    setChip("chk-game", hw.gameFound);

    const warnBox = $("hw-warnings");
    if (hw.warnings && hw.warnings.length > 0) {
      warnBox.hidden = false;
      warnBox.innerHTML = hw.warnings.map((w) => `<div>• ${escapeHtml(w)}</div>`).join("");
    } else {
      warnBox.hidden = true;
      warnBox.textContent = "";
    }
  }

  function setChip(id, ok) {
    const el = $(id);
    el.classList.toggle("ok", Boolean(ok));
    el.classList.toggle("missing", !ok);
  }

  // ---- Live Switches ----
  async function loadSwitches() {
    switches = await invoke("get_live_switches");
    $("sw-fps-wave").checked = switches.fpsWave;
    $("sw-shader-replace").checked = switches.shaderReplace;
    $("sw-mesh-packed").checked = switches.meshPacked;
    $("sw-indirect-batch8").checked = switches.indirectBatch8;
    $("sw-floor-gloss").checked = switches.floorGlossFix;
    $("sw-ambient-safe").checked = switches.ambientSafe;
    $("sw-ui-plane").checked = switches.uiPlaneFallback;
    $("sw-audio").checked = switches.audio;
    $("sw-fg").value = String(switches.fg);
    $("sw-fpscap").value = String(switches.fpscap);
    $("sw-texmax").value = String(switches.texmax);
    $("sw-sharpen").value = String(switches.sharpen);
    $("sw-ambient").value = String(switches.ambient);
    $("sw-shade").value = String(switches.shade);
  }

  async function saveSwitches() {
    switches = {
      fpsWave: $("sw-fps-wave").checked,
      shaderReplace: $("sw-shader-replace").checked,
      meshPacked: $("sw-mesh-packed").checked,
      indirectBatch8: $("sw-indirect-batch8").checked,
      floorGlossFix: $("sw-floor-gloss").checked,
      ambientSafe: $("sw-ambient-safe").checked,
      uiPlaneFallback: $("sw-ui-plane").checked,
      audio: $("sw-audio").checked,
      fg: Number($("sw-fg").value),
      fpscap: Math.max(0, Number($("sw-fpscap").value) || 0),
      texmax: Number($("sw-texmax").value),
      sharpen: Number($("sw-sharpen").value) || 1.0,
      ambient: Number($("sw-ambient").value) || 1.6,
      shade: Number($("sw-shade").value) || 1,
    };
    try {
      await invoke("save_live_switches", { switches });
      showToast("Switches guardados en skip.txt (aplicados en vivo).");
    } catch (err) {
      showToast(`Error guardando switches: ${err}`);
    }
  }

  // ---- Console & Runner ----
  function appendLog(line) {
    logLines.push(line);
    if (logLines.length > 600) logLines.shift();
    const box = $("console-output");
    box.textContent = logLines.join("\n");
    box.scrollTop = box.scrollHeight;

    // Parse live frametime / FPS if present in victory.exe output
    const fpsMatch = line.match(/(\d+(?:\.\d+)?)\s*fps/i);
    const msMatch = line.match(/(\d+(?:\.\d+)?)\s*ms\/frame/i);
    if (fpsMatch && msMatch) {
      $("metric-fps").textContent = `${fpsMatch[1]} FPS (${msMatch[1]} ms)`;
    } else if (fpsMatch) {
      $("metric-fps").textContent = `${fpsMatch[1]} FPS`;
    } else if (msMatch) {
      $("metric-fps").textContent = `${msMatch[1]} ms/f`;
    }
  }

  function updateRunnerUi(status) {
    isRunning = Boolean(status.running);
    const badge = $("status-badge");
    const txt = $("status-text");
    badge.classList.remove("status-idle", "status-running", "status-error");

    if (isRunning) {
      badge.classList.add("status-running");
      const label = status.mode === "warming"
        ? `Warm Cache (PID ${status.pid})`
        : status.mode === "dry-run"
          ? `Dry-Run (PID ${status.pid})`
          : `En Juego (PID ${status.pid})`;
      txt.textContent = label;
    } else if (status.exitCode && status.exitCode !== 0) {
      badge.classList.add("status-error");
      txt.textContent = `Salida (${status.exitCode})`;
    } else {
      badge.classList.add("status-idle");
      txt.textContent = "Listo";
    }

    $("btn-launch").disabled = isRunning;
    $("btn-dryrun").disabled = isRunning;
    $("btn-warm-cache").disabled = isRunning;
    $("btn-stop").disabled = !isRunning;
  }

  async function launch(dryRun) {
    readFormIntoConfig();
    await persistConfig();
    logLines.length = 0;
    appendLog(`[APEX] Iniciando victory.exe (${dryRun ? "Dry-Run" : config.activeProfile}) sin Old Wolf...`);
    try {
      const status = await invoke("launch_game", { config, dryRun });
      updateRunnerUi(status);
      showToast(dryRun ? "Verificacion Dry-Run iniciada." : "Juego lanzado directamente con victory.exe.");
    } catch (err) {
      appendLog(`[ERROR] ${err}`);
      showToast(`${err}`);
    }
  }

  // ---- Telemetry Polling ----
  async function pollMetrics() {
    try {
      const m = await invoke("get_live_metrics");
      $("metric-ram").textContent = `${m.ramUsedGb.toFixed(1)} / ${m.ramTotalGb.toFixed(1)} GB (${m.ramPercent}%)`;
      $("metric-cpu").textContent = `${m.cpuUsage.toFixed(0)}%`;
    } catch {}
  }

  function escapeHtml(s) {
    return String(s).replace(/[&<>"']/g, (c) => ({
      "&": "&amp;",
      "<": "&lt;",
      ">": "&gt;",
      '"': "&quot;",
      "'": "&#39;",
    }[c]));
  }

  // ---- Wire Events ----
  function wireEvents() {
    const autoSaveIds = [
      "cfg-resolution", "cfg-fg", "cfg-texmax", "cfg-fpscap",
      "cfg-sun", "cfg-lod", "cfg-wave64", "cfg-audio",
      "cfg-mouselock", "cfg-hud", "cfg-game-exe", "cfg-victory-exe",
    ];
    for (const id of autoSaveIds) {
      $(id).addEventListener("change", async () => {
        readFormIntoConfig();
        await persistConfig();
        if (id === "cfg-game-exe" || id === "cfg-victory-exe") {
          await refreshHardware();
        }
      });
    }

    $("btn-refresh-hw").addEventListener("click", async () => {
      await refreshHardware();
      showToast("Hardware y runtime reescaneados.");
    });

    $("btn-pick-game").addEventListener("click", async () => {
      const p = await invoke("pick_exe_file", { title: "Selecciona game_scarlett_master.exe" });
      if (p) {
        $("cfg-game-exe").value = p;
        readFormIntoConfig();
        await persistConfig();
        await refreshHardware();
      }
    });

    $("btn-pick-victory").addEventListener("click", async () => {
      const p = await invoke("pick_exe_file", { title: "Selecciona victory.exe" });
      if (p) {
        $("cfg-victory-exe").value = p;
        readFormIntoConfig();
        await persistConfig();
        await refreshHardware();
      }
    });

    $("btn-launch").addEventListener("click", () => launch(false));
    $("btn-dryrun").addEventListener("click", () => launch(true));
    $("btn-stop").addEventListener("click", async () => {
      const status = await invoke("stop_game");
      updateRunnerUi(status);
      appendLog("[APEX] Proceso victory.exe detenido por el usuario.");
      showToast("Proceso detenido.");
    });

    $("btn-reload-switches").addEventListener("click", async () => {
      await loadSwitches();
      showToast("Switches recargados desde skip.txt.");
    });
    $("btn-save-switches").addEventListener("click", saveSwitches);

    $("btn-copy-log").addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText($("console-output").textContent);
        showToast("Log copiado al portapapeles.");
      } catch {
        showToast("No se pudo copiar al portapapeles.");
      }
    });
    $("btn-clear-log").addEventListener("click", () => {
      logLines.length = 0;
      $("console-output").textContent = "Consola limpiada.";
    });
    $("btn-open-logs").addEventListener("click", () => invoke("open_data_folder", { subfolder: "logs" }));
    $("btn-open-appdata").addEventListener("click", () => invoke("open_data_folder", { subfolder: "" }));
    $("btn-open-backups").addEventListener("click", () => invoke("open_data_folder", { subfolder: "backups" }));

    $("btn-backup-saves").addEventListener("click", async () => {
      try {
        const msg = await invoke("backup_saves");
        showToast(msg);
      } catch (err) {
        showToast(`Error en backup: ${err}`);
      }
    });

    $("btn-warm-cache").addEventListener("click", async () => {
      readFormIntoConfig();
      try {
        const status = await invoke("warm_cache", { config });
        updateRunnerUi(status);
        appendLog("[APEX] Ejecutando victory.exe warm --used...");
        showToast("Precalentamiento de pipelines iniciado.");
      } catch (err) {
        showToast(`${err}`);
      }
    });

    $("btn-save-env").addEventListener("click", async () => {
      readFormIntoConfig();
      await persistConfig();
      showToast("Variables VICTORY_* guardadas.");
    });
  }

  // ---- Preview Mock (used only when opened in a browser outside Tauri) ----
  async function mockInvoke(cmd) {
    if (cmd === "get_profiles") {
      return [
        { id: "1080p-turbo", name: "1080p Turbo RX 580", subtitle: "Preset dorado: 1920x1080, FG 2x Same-GPU, Anti-Freeze y Shaders Wave64", resolution: "1920x1080", fgMode: 2, texMax: 4096, sharpen: 1.3, fpsCap: 30, sunShadows: true, highLod: true, wave64Fix: true, audioOn: true, mouseLock: true, seriesS: true, extraEnv: "VICTORY_RELAY=2;VICTORY_MESH_BATCH=16;VICTORY_SHADER_REPLACE=1;VICTORY_MESH_PACKED=1" },
        { id: "balanceado-936p", name: "Balanceado 936p FG 2x", subtitle: "1664x936 con menor presion de VRAM y fluidez estable en exteriores", resolution: "1664x936", fgMode: 2, texMax: 2048, sharpen: 1.1, fpsCap: 30, sunShadows: true, highLod: false, wave64Fix: true, audioOn: true, mouseLock: true, seriesS: true, extraEnv: "VICTORY_RELAY=2" },
        { id: "maxfps-720p", name: "Maximo FPS 720p", subtitle: "1280x720, FG 2x, sombras solares OFF y carga minima para Polaris", resolution: "1280x720", fgMode: 2, texMax: 1024, sharpen: 1.0, fpsCap: 45, sunShadows: false, highLod: false, wave64Fix: true, audioOn: true, mouseLock: true, seriesS: true, extraEnv: "VICTORY_RELAY=2" },
        { id: "igpu-safe", name: "iGPU / 2-4 GB VRAM", subtitle: "1280x720, FG OFF, texturas 512 y reserva RAM estricta (5700G/5600G)", resolution: "1280x720", fgMode: 0, texMax: 512, sharpen: 0.8, fpsCap: 30, sunShadows: false, highLod: false, wave64Fix: true, audioOn: true, mouseLock: true, seriesS: true, extraEnv: "VICTORY_RELAY=2" },
        { id: "nativo-bench", name: "Nativo 1080p Benchmark", subtitle: "1920x1080 sin Frame Gen con telemetria PREP_PARTS activa para medir ms reales", resolution: "1920x1080", fgMode: 0, texMax: 4096, sharpen: 1.0, fpsCap: 0, sunShadows: true, highLod: true, wave64Fix: true, audioOn: true, mouseLock: true, seriesS: true, extraEnv: "VICTORY_PREP_PARTS=1" },
      ];
    }
    if (cmd === "get_config") {
      return {
        activeProfile: "apex-zero-freeze",
        gameExe: "C:\\Games\\XboxSeriesTitle\\game_scarlett_master.exe",
        victoryExe: ".\\simo\\victory.exe",
        resolution: "1280x720",
        fgMode: 0,
        texMax: 4096,
        sharpen: 1.3,
        fpsCap: 30,
        sunShadows: true,
        highLod: false,
        wave64Fix: true,
        audioOn: true,
        mouseLock: true,
        seriesS: true,
        showHud: true,
        memoryWatchdog: true,
        extraEnv: "VICTORY_RELAY=2;VICTORY_MESH_BATCH=16;VICTORY_JOIN_BARRIERS=1;VICTORY_RECOMP=1;VICTORY_SHADER_REPLACE=1;VICTORY_MESH_PACKED=0;VICTORY_INDIRECT_BATCH8=1;VICTORY_TEXTURE_STORE=0;VICTORY_TEXTURE_COMPACT=0;VICTORY_STAGING_RAM_RESERVE_MB=1536;VICTORY_VRAM_MARGIN_MB=256;VICTORY_L0_MAX_MB=1536;VICTORY_LEGACY_MUL_ADD_ZERO=1",
      };
    }
    if (cmd === "get_hardware_info") {
      return {
        cpuName: "AMD Ryzen 5 3600 6-Core Processor",
        logicalCores: 12,
        gpuName: "AMD Radeon RX 580 2048SP",
        ramTotalGb: 16.0,
        ramUsedGb: 6.4,
        ramFreeGb: 9.6,
        swapTotalGb: 32.0,
        commitTotalGb: 48.0,
        victoryFound: true,
        agilitySdkFound: true,
        shaderReplaceFound: true,
        gameFound: true,
        warnings: [],
      };
    }
    if (cmd === "get_live_metrics") {
      return { ramUsedGb: 6.4, ramTotalGb: 16.0, ramPercent: 40, cpuUsage: 14 };
    }
    if (cmd === "get_live_switches") {
      return {
        fpsWave: true, shaderReplace: true, meshPacked: true, indirectBatch8: true,
        floorGlossFix: true, ambientSafe: true, uiPlaneFallback: true, audio: true,
        fg: 2, fpscap: 30, texmax: 4096, sharpen: 1.3, ambient: 1.6, shade: 1,
      };
    }
    return { running: false, pid: null, mode: "idle", exitCode: 0 };
  }

  // ---- Bootstrap ----
  async function init() {
    initTabs();
    wireEvents();
    profiles = await invoke("get_profiles");
    config = await invoke("get_config");
    renderProfiles();
    syncConfigToForm();
    await refreshHardware();
    await loadSwitches();
    await pollMetrics();
    setInterval(pollMetrics, 2500);

    await listen("victory-log", (ev) => {
      if (ev.payload && ev.payload.line) {
        appendLog(ev.payload.line);
      }
    });
    await listen("victory-status", (ev) => {
      if (ev.payload) {
        updateRunnerUi(ev.payload);
      }
    });
  }

  document.addEventListener("DOMContentLoaded", init);
})();
