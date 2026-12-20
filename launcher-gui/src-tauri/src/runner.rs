use crate::profiles::{
    app_data_dir, build_memory_patches, skip_file_path, write_sites_path, LauncherConfig,
};
use serde::Serialize;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use tauri::{AppHandle, Emitter};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunnerStatus {
    pub running: bool,
    pub pid: Option<u32>,
    pub mode: String,
    pub exit_code: Option<i32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogLineEvent {
    pub stream: String,
    pub line: String,
}

#[derive(Default)]
pub struct ProcessState {
    pub child: Mutex<Option<Child>>,
    pub mode: Mutex<String>,
}

fn build_env_map(cfg: &LauncherConfig, victory_dir: &Path) -> HashMap<String, String> {
    let mut env = HashMap::new();

    // Parse semicolon-separated ExtraEnv
    for pair in cfg.extra_env.split(';') {
        let trimmed = pair.trim();
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            if !key.is_empty() {
                env.insert(key.to_string(), val.to_string());
            }
        }
    }

    // Core launcher-controlled variables (matching victory.exe's exact env contract)
    env.insert("VICTORY_OUTPUT".into(), cfg.resolution.clone());
    env.insert("VICTORY_SKIP_MOVIES".into(), "1".into());
    env.insert("VICTORY_UPSCALER".into(), "6".into());
    env.insert("VICTORY_FRAME_INTERVAL_MS".into(), "0".into());
    env.insert("VICTORY_EARLY_DEPTH".into(), "1".into());
    env.insert("VICTORY_EMU_VS_CULL".into(), "1".into());
    env.insert("VICTORY_TABLE_SLOT_WORDS".into(), "1".into());
    env.insert("VICTORY_FPS_WAVE".into(), "1".into());
    env.insert("VICTORY_WINDOW_TITLE".into(), "Apex Polaris VI — RX 580 Runtime".into());
    env.insert(
        "VICTORY_AUDIO".into(),
        if cfg.audio_on { "on" } else { "off" }.into(),
    );
    env.insert(
        "VICTORY_MOUSE_CLIP".into(),
        if cfg.mouse_lock { "1" } else { "0" }.into(),
    );
    env.insert(
        "VICTORY_OVERLAY".into(),
        if cfg.show_hud { "1" } else { "0" }.into(),
    );
    if cfg.tex_max > 0 && cfg.tex_max < 4096 {
        env.insert("VICTORY_TEXTURE_MAX".into(), cfg.tex_max.to_string());
    }

    if cfg.fg_mode > 0 {
        env.insert("VICTORY_IGPU_FG".into(), cfg.fg_mode.to_string());
        env.insert("VICTORY_IGPU_FG_SAME_GPU".into(), "1".into());
    } else {
        env.insert("VICTORY_IGPU_FG".into(), "0".into());
    }

    if cfg.wave64_fix {
        env.insert("VICTORY_W32_FIRSTLANE_FIX".into(), "1".into());
        env.insert("VICTORY_W32_DPP_ROWMASK_FIX".into(), "1".into());
    }

    // Trainer / ScriptHook if present next to launcher or victory.exe
    let trainer_candidates = [
        victory_dir.join("trainer"),
        victory_dir
            .parent()
            .map(|p| p.join("trainer"))
            .unwrap_or_default(),
    ];
    for c in trainer_candidates {
        if c.is_dir() {
            env.insert("VICTORY_SCRIPTHOOK".into(), "1".into());
            env.insert(
                "VICTORY_SCRIPTHOOK_DIR".into(),
                c.to_string_lossy().to_string(),
            );
            break;
        }
    }

    // Support files
    let skip_path = skip_file_path();
    if skip_path.is_file() {
        env.insert(
            "VICTORY_SKIP_FILE".into(),
            skip_path.to_string_lossy().to_string(),
        );
    }
    let ws_path = write_sites_path();
    if ws_path.is_file() {
        env.insert(
            "VICTORY_WRITE_SITES".into(),
            ws_path.to_string_lossy().to_string(),
        );
    }

    // FidelityFX directory next to victory.exe or parent
    let ffx_candidates = [
        victory_dir.join("fidelityfx"),
        victory_dir.parent().map(|p| p.join("fidelityfx")).unwrap_or_default(),
    ];
    for c in ffx_candidates {
        if c.is_dir() {
            env.insert(
                "VICTORY_FIDELITYFX_DIR".into(),
                c.to_string_lossy().to_string(),
            );
            break;
        }
    }

    // Reuse existing shader/pipeline cache so user keeps all warmed pipelines
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let existing_cache = PathBuf::from(&local).join("OldWolf").join("cache-simo");
        let existing_data = PathBuf::from(&local).join("OldWolf").join("data-simo");
        if existing_cache.is_dir() && !env.contains_key("VICTORY_CACHE_DIR") {
            env.insert(
                "VICTORY_CACHE_DIR".into(),
                existing_cache.to_string_lossy().to_string(),
            );
        }
        if existing_data.is_dir() && !env.contains_key("VICTORY_DATA_DIR") {
            env.insert(
                "VICTORY_DATA_DIR".into(),
                existing_data.to_string_lossy().to_string(),
            );
        }
    }

    // Memory patches (never modifies exe on disk)
    env.insert(
        "VICTORY_PATCH".into(),
        build_memory_patches(cfg.high_lod, cfg.sun_shadows),
    );
    env.insert(
        "RUST_LOG".into(),
        "victory_gpu::igpu_fg=info,victory_gpu=warn,victory_hle=warn,victory_loader=warn".into(),
    );

    env
}

pub fn spawn_victory(
    app: AppHandle,
    state: Arc<ProcessState>,
    cfg: &LauncherConfig,
    dry_run: bool,
) -> Result<RunnerStatus, String> {
    {
        let mut guard = state.child.lock().map_err(|_| "Lock error".to_string())?;
        if let Some(ref mut c) = *guard {
            if c.try_wait().ok().flatten().is_none() {
                return Err("victory.exe ya se encuentra en ejecucion.".into());
            }
        }
    }

    let victory_path = PathBuf::from(&cfg.victory_exe);
    if !victory_path.is_file() {
        return Err(format!("No se encontro victory.exe en: {}", cfg.victory_exe));
    }
    let game_path = PathBuf::from(&cfg.game_exe);
    if !game_path.is_file() {
        return Err(format!(
            "No se encontro el ejecutable del juego en: {}",
            cfg.game_exe
        ));
    }

    let victory_dir = victory_path
        .parent()
        .ok_or_else(|| "Directorio de victory.exe invalido".to_string())?;

    let console_arg = if cfg.series_s { "series-s" } else { "series-x" };
    let mut args = vec![
        "run".to_string(),
        "--console".to_string(),
        console_arg.to_string(),
        "--unimplemented".to_string(),
        "zero".to_string(),
    ];
    if !dry_run {
        args.push("--execute".to_string());
    }
    args.push(cfg.game_exe.clone());

    let env_map = build_env_map(cfg, victory_dir);

    let mut cmd = Command::new(&victory_path);
    cmd.current_dir(victory_dir)
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW);

    // Clear stale VICTORY_* from parent environment before applying clean profile
    for (k, _) in std::env::vars() {
        if k.to_ascii_uppercase().starts_with("VICTORY_") {
            cmd.env_remove(&k);
        }
    }
    for (k, v) in env_map {
        cmd.env(k, v);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Error al iniciar victory.exe: {}", e))?;

    let pid = child.id();
    let mode_str = if dry_run { "dry-run" } else { "playing" }.to_string();

    let log_path = app_data_dir().join("logs").join("run.log");
    let log_file = Arc::new(Mutex::new(File::create(&log_path).ok()));

    if let Some(stdout) = child.stdout.take() {
        let app_clone = app.clone();
        let lf = log_file.clone();
        thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                if let Ok(mut guard) = lf.lock() {
                    if let Some(ref mut f) = *guard {
                        let _ = writeln!(f, "[OUT] {}", line);
                    }
                }
                let _ = app_clone.emit(
                    "victory-log",
                    LogLineEvent {
                        stream: "stdout".into(),
                        line,
                    },
                );
            }
        });
    }

    if let Some(stderr) = child.stderr.take() {
        let app_clone = app.clone();
        let lf = log_file.clone();
        thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines().map_while(Result::ok) {
                if let Ok(mut guard) = lf.lock() {
                    if let Some(ref mut f) = *guard {
                        let _ = writeln!(f, "[ERR] {}", line);
                    }
                }
                let _ = app_clone.emit(
                    "victory-log",
                    LogLineEvent {
                        stream: "stderr".into(),
                        line,
                    },
                );
            }
        });
    }

    {
        let mut guard = state.child.lock().map_err(|_| "Lock error".to_string())?;
        *guard = Some(child);
        if let Ok(mut m) = state.mode.lock() {
            *m = mode_str.clone();
        }
    }

    // Monitor thread for exit notification
    let state_mon = state.clone();
    let app_mon = app.clone();
    let mode_mon = mode_str.clone();
    thread::spawn(move || loop {
        thread::sleep(std::time::Duration::from_millis(500));
        let exited = {
            if let Ok(mut guard) = state_mon.child.lock() {
                if let Some(ref mut c) = *guard {
                    match c.try_wait() {
                        Ok(Some(status)) => {
                            *guard = None;
                            Some(status.code().unwrap_or(-1))
                        }
                        _ => None,
                    }
                } else {
                    break;
                }
            } else {
                break;
            }
        };
        if let Some(code) = exited {
            if let Ok(mut m) = state_mon.mode.lock() {
                *m = "idle".into();
            }
            let _ = app_mon.emit(
                "victory-status",
                RunnerStatus {
                    running: false,
                    pid: None,
                    mode: mode_mon,
                    exit_code: Some(code),
                },
            );
            break;
        }
    });

    let status = RunnerStatus {
        running: true,
        pid: Some(pid),
        mode: mode_str,
        exit_code: None,
    };
    let _ = app.emit("victory-status", status.clone());
    Ok(status)
}

pub fn spawn_warm_cache(
    app: AppHandle,
    state: Arc<ProcessState>,
    cfg: &LauncherConfig,
) -> Result<RunnerStatus, String> {
    {
        let mut guard = state.child.lock().map_err(|_| "Lock error".to_string())?;
        if let Some(ref mut c) = *guard {
            if c.try_wait().ok().flatten().is_none() {
                return Err("Ya hay un proceso de victory.exe en ejecucion.".into());
            }
        }
    }

    let victory_path = PathBuf::from(&cfg.victory_exe);
    if !victory_path.is_file() {
        return Err("No se encontro victory.exe.".into());
    }
    let victory_dir = victory_path
        .parent()
        .ok_or_else(|| "Directorio de victory.exe invalido".to_string())?;

    let mut cmd = Command::new(&victory_path);
    cmd.current_dir(victory_dir)
        .args(["warm", "--used", "--jobs", "6"])
        .env("VICTORY_EARLY_DEPTH", "1")
        .env("VICTORY_EMU_VS_CULL", "1")
        .env("VICTORY_TABLE_SLOT_WORDS", "1")
        .env("VICTORY_LIBRARY_MAP", "1")
        .env("VICTORY_DXCACHE_CAP_MB", "3500")
        .env("VICTORY_SHADER_REPLACE", "1")
        .env("VICTORY_MESH_PACKED", "0")
        .env("VICTORY_INDIRECT_BATCH8", "1")
        .env("VICTORY_LEGACY_MUL_ADD_ZERO", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW);

    // Reuse existing compiled shader/pipeline cache if present
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let existing_cache = PathBuf::from(&local).join("OldWolf").join("cache-simo");
        let existing_data = PathBuf::from(&local).join("OldWolf").join("data-simo");
        if existing_cache.is_dir() {
            cmd.env("VICTORY_CACHE_DIR", existing_cache);
        }
        if existing_data.is_dir() {
            cmd.env("VICTORY_DATA_DIR", existing_data);
        }
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Error al iniciar victory warm: {}", e))?;

    let pid = child.id();
    if let Some(stdout) = child.stdout.take() {
        let app_c = app.clone();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _ = app_c.emit(
                    "victory-log",
                    LogLineEvent {
                        stream: "stdout".into(),
                        line,
                    },
                );
            }
        });
    }
    if let Some(stderr) = child.stderr.take() {
        let app_c = app.clone();
        thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let _ = app_c.emit(
                    "victory-log",
                    LogLineEvent {
                        stream: "stderr".into(),
                        line,
                    },
                );
            }
        });
    }

    {
        let mut guard = state.child.lock().map_err(|_| "Lock error".to_string())?;
        *guard = Some(child);
        if let Ok(mut m) = state.mode.lock() {
            *m = "warming".into();
        }
    }

    let status = RunnerStatus {
        running: true,
        pid: Some(pid),
        mode: "warming".into(),
        exit_code: None,
    };
    let _ = app.emit("victory-status", status.clone());
    Ok(status)
}

pub fn stop_victory(app: AppHandle, state: Arc<ProcessState>) -> Result<RunnerStatus, String> {
    let mut guard = state.child.lock().map_err(|_| "Lock error".to_string())?;
    if let Some(ref mut c) = *guard {
        let _ = c.kill();
        let _ = c.wait();
    }
    *guard = None;
    if let Ok(mut m) = state.mode.lock() {
        *m = "idle".into();
    }
    let status = RunnerStatus {
        running: false,
        pid: None,
        mode: "idle".into(),
        exit_code: Some(0),
    };
    let _ = app.emit("victory-status", status.clone());
    Ok(status)
}

pub fn backup_saves_now() -> Result<String, String> {
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
    let dest = app_data_dir().join("backups").join(format!("saves-{}", stamp));
    fs::create_dir_all(&dest).map_err(|e| e.to_string())?;

    let mut copied = 0usize;
    let mut sources = Vec::new();
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        sources.push(PathBuf::from(&local).join("victory").join("saves"));
        sources.push(PathBuf::from(&local).join("victory-rx580"));
        sources.push(PathBuf::from(&local).join("ApexPolarisLauncher"));
    }

    for src in sources {
        if src.is_dir() {
            if let Ok(entries) = fs::read_dir(&src) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_file() {
                        if let Some(name) = p.file_name() {
                            if fs::copy(&p, dest.join(name)).is_ok() {
                                copied += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(format!(
        "Backup completado ({} archivos) en {}",
        copied,
        dest.to_string_lossy()
    ))
}
