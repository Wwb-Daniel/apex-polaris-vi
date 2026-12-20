use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSpec {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub resolution: String,
    pub fg_mode: u8, // 0 = Off, 2 = 2x Same-GPU, 3 = 3x Same-GPU
    pub tex_max: u32,
    pub sharpen: f32,
    pub fps_cap: u32,
    pub sun_shadows: bool,
    pub high_lod: bool,
    pub wave64_fix: bool,
    pub audio_on: bool,
    pub mouse_lock: bool,
    pub series_s: bool,
    pub extra_env: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherConfig {
    pub active_profile: String,
    pub game_exe: String,
    pub victory_exe: String,
    pub resolution: String,
    pub fg_mode: u8,
    pub tex_max: u32,
    pub sharpen: f32,
    pub fps_cap: u32,
    pub sun_shadows: bool,
    pub high_lod: bool,
    pub wave64_fix: bool,
    pub audio_on: bool,
    pub mouse_lock: bool,
    pub series_s: bool,
    pub show_hud: bool,
    pub memory_watchdog: bool,
    pub extra_env: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveSwitches {
    pub fps_wave: bool,
    pub shader_replace: bool,
    pub mesh_packed: bool,
    pub indirect_batch8: bool,
    pub floor_gloss_fix: bool,
    pub ambient_safe: bool,
    pub ui_plane_fallback: bool,
    pub audio: bool,
    pub fg: u8,
    pub fpscap: u32,
    pub texmax: u32,
    pub sharpen: f32,
    pub ambient: f32,
    pub shade: u32,
}

impl Default for LiveSwitches {
    fn default() -> Self {
        Self {
            fps_wave: true,
            shader_replace: true,
            mesh_packed: false,
            indirect_batch8: true,
            floor_gloss_fix: true,
            ambient_safe: true,
            ui_plane_fallback: true,
            audio: true,
            fg: 0,
            fpscap: 30,
            texmax: 4096,
            sharpen: 1.3,
            ambient: 3.0,
            shade: 1,
        }
    }
}

pub const EXPERIMENTO_PRO_ENV: &str = "SHVI_EXPERIMENTAL_VEHICLE=1;VICTORY_AMBIENT=1;VICTORY_AMBIENT_FAST=1;VICTORY_AMBIENT_FLOOR=0;VICTORY_ASK_NORESET=1;VICTORY_ASK_SPREAD=1;VICTORY_BAKE_TEXTURES_MS=8000;VICTORY_BATCH_FREE=1;VICTORY_BIND_CACHE=1;VICTORY_BUF_BARRIER_TARGETED=0;VICTORY_BURY_ASYNC=1;VICTORY_CARD_AWAKE=0;VICTORY_CARD_BUFFERS_MB=1024;VICTORY_CARD_BUFFERS_MIN_MB=1;VICTORY_CARD_REHASH_RUNS=1;VICTORY_CARD_ROOM_FOR_BUFFERS=0;VICTORY_CARD_ROOM_FOR_TARGETS_MB=384;VICTORY_CARD_STEPS=2;VICTORY_CLAMP_POOL=1;VICTORY_COMING_AT_SUBMIT=1;VICTORY_DSTORAGE_IO=handles;VICTORY_DSTORAGE_STAGING_MB=128;VICTORY_DSTORAGE_WORKERS=4;VICTORY_DXCACHE_CAP_MB=3500;VICTORY_EARLY_DEPTH=1;VICTORY_EARLY_PIPELINES=1;VICTORY_EMU_INDEXED=1;VICTORY_EMU_VS_CULL=1;VICTORY_EXACT_FENCE_WAIT=1;VICTORY_FILL_AHEAD=1;VICTORY_FILL_TITLE=1;VICTORY_FLIGHT_PACE=1;VICTORY_FRAME_VIEW_CACHE=1;VICTORY_GUARD_LATER=1;VICTORY_HEAP_PASS_ASIDE=1;VICTORY_HEAP_PASS_LITE=1;VICTORY_HELPER_PRIORITY=1;VICTORY_INDIRECT_BATCH=2;VICTORY_INDIRECT_BATCH8=1;VICTORY_INDIRECT_WINDOW=1;VICTORY_JOIN_BARRIERS=1;VICTORY_JOIN_COPIES=1;VICTORY_JOIN_PARTS=16;VICTORY_KEEP_REF_LOCAL=1;VICTORY_L0_MAX_MB=1536;VICTORY_LAND_COALESCE=1;VICTORY_LAND_THREADS=2;VICTORY_LATE_WAIT_LISTS=512;VICTORY_LEGACY_MUL_ADD_ZERO=1;VICTORY_LEVELS_ON_DEMAND=0;VICTORY_LIBRARY_MAP=1;VICTORY_LIBRARY_SAVE_S=600;VICTORY_MAP_THREADS=1;VICTORY_MESH_BATCH=16;VICTORY_MESH_PACKED=0;VICTORY_MESH_SLOT_MB=32;VICTORY_PANEL=1;VICTORY_PIPELINE_BOOK=1;VICTORY_PIPELINE_SCREEN_WORKERS=2;VICTORY_PIPELINE_WORKERS=2;VICTORY_PLACED_ORDER=1;VICTORY_POOL_BLOCK_MB=16;VICTORY_POOL_FULLEST=1;VICTORY_POOL_SPARE_BLOCKS=4;VICTORY_POOL_STAGING_BLOCKS=3;VICTORY_PORT_CONSTANTS=1;VICTORY_PRELUDE_BATCH=1;VICTORY_PROCESS_PRIORITY=above_normal;VICTORY_RECOMP=1;VICTORY_RECORD_THREADS=2;VICTORY_RELAY=2;VICTORY_RELAY_COPY=2;VICTORY_RESIDENCY=1;VICTORY_RESIDENCY_LIMITED=1;VICTORY_RESIDENCY_PRIORITY=1;VICTORY_RIPE_BLOCKS=2;VICTORY_SHADER_REPLACE=1;VICTORY_SKIP_CLEAR=1;VICTORY_SKIP_WC_LAND=1;VICTORY_STAGING_LIMITS=1;VICTORY_STAGING_RAM_RESERVE_MB=1536;VICTORY_SYNC_FINE=1;VICTORY_TABLE_CONTENT_DEDUP=1;VICTORY_TABLE_SLOT_WORDS=1;VICTORY_TEXBACK_PARALLEL=1;VICTORY_TEXPAR=1;VICTORY_TEXTURE_COMPACT=0;VICTORY_TEXTURE_IDLE_FLOOR_MS=15000;VICTORY_TEXTURE_KEEP=2;VICTORY_TEXTURE_NO_WAIT=1;VICTORY_TEXTURE_OVERFLOW_L0=1;VICTORY_TEXTURE_POOL=1;VICTORY_TEXTURE_STORE=0;VICTORY_THIN=1;VICTORY_THIN_THREADS=4;VICTORY_TITLE_HIGHEST=-1;VICTORY_TITLE_PRIORITY_MAX=1;VICTORY_UAV_FOLD=1;VICTORY_UI_PLANE_720=1;VICTORY_UNDER_THREADS=2;VICTORY_UPLOAD_RESIDENT=1;VICTORY_UPLOAD_THREADS=2;VICTORY_VIEW_THREADS=2;VICTORY_VRAM_MARGIN_MB=256;VICTORY_WIDE_BACK=1;VICTORY_WIDE_THREADS=2;VICTORY_WINDOW_IDLE_MS=15000;VICTORY_WINDOW_REUSE=1;VICTORY_XMA_PRIORITY=1;VICTORY_XMA_REFILL=1";

pub const TURBO_1080P_ENV: &str = EXPERIMENTO_PRO_ENV;

pub fn builtin_profiles() -> Vec<ProfileSpec> {
    vec![
        ProfileSpec {
            id: "apex-zero-freeze".into(),
            name: "Apex Polaris VI — Zero-Freeze RX 580 (Recomendado)".into(),
            subtitle: "Verificado 36 min manejando sin freezes en RX 580 2048SP 8 GB + 16 GB RAM (12.3 FPS mediana nativa, Legacy Mul Fast + 1024-shard Texture Layout Cache)".into(),
            resolution: "1280x720".into(),
            fg_mode: 0,
            tex_max: 4096,
            sharpen: 1.3,
            fps_cap: 30,
            sun_shadows: true,
            high_lod: false,
            wave64_fix: true,
            audio_on: true,
            mouse_lock: true,
            series_s: true,
            extra_env: EXPERIMENTO_PRO_ENV.into(),
        },
        ProfileSpec {
            id: "1080p-turbo".into(),
            name: "1080p Turbo RX 580".into(),
            subtitle: "Preset dorado: 1920x1080, FG 2x Same-GPU, Anti-Freeze y Shaders Wave64".into(),
            resolution: "1920x1080".into(),
            fg_mode: 2,
            tex_max: 4096,
            sharpen: 1.3,
            fps_cap: 30,
            sun_shadows: true,
            high_lod: true,
            wave64_fix: true,
            audio_on: true,
            mouse_lock: true,
            series_s: true,
            extra_env: TURBO_1080P_ENV.into(),
        },
        ProfileSpec {
            id: "balanceado-936p".into(),
            name: "Balanceado 936p FG 2x".into(),
            subtitle: "1664x936 con menor presion de VRAM y fluidez estable en exteriores".into(),
            resolution: "1664x936".into(),
            fg_mode: 2,
            tex_max: 2048,
            sharpen: 1.1,
            fps_cap: 30,
            sun_shadows: true,
            high_lod: false,
            wave64_fix: true,
            audio_on: true,
            mouse_lock: true,
            series_s: true,
            extra_env: TURBO_1080P_ENV.into(),
        },
        ProfileSpec {
            id: "maxfps-720p".into(),
            name: "Maximo FPS 720p".into(),
            subtitle: "1280x720, FG 2x, sombras solares OFF y carga minima para Polaris".into(),
            resolution: "1280x720".into(),
            fg_mode: 2,
            tex_max: 1024,
            sharpen: 1.0,
            fps_cap: 45,
            sun_shadows: false,
            high_lod: false,
            wave64_fix: true,
            audio_on: true,
            mouse_lock: true,
            series_s: true,
            extra_env: TURBO_1080P_ENV.into(),
        },
        ProfileSpec {
            id: "igpu-safe".into(),
            name: "iGPU / 2-4 GB VRAM".into(),
            subtitle: "1280x720, FG OFF, texturas 512 y reserva RAM estricta (5700G/5600G)".into(),
            resolution: "1280x720".into(),
            fg_mode: 0,
            tex_max: 512,
            sharpen: 0.8,
            fps_cap: 30,
            sun_shadows: false,
            high_lod: false,
            wave64_fix: true,
            audio_on: true,
            mouse_lock: true,
            series_s: true,
            extra_env: "VICTORY_RELAY=2;VICTORY_MESH_BATCH=16;VICTORY_JOIN_BARRIERS=1;VICTORY_RECOMP=1;VICTORY_STAGING_LIMITS=1;VICTORY_STAGING_RAM_RESERVE_MB=1536;VICTORY_CLAMP_POOL=1;VICTORY_HEAP_PASS_LITE=1;VICTORY_DXCACHE_CAP_MB=2048;VICTORY_SHADER_REPLACE=1;VICTORY_MESH_PACKED=1;VICTORY_INDIRECT_BATCH8=1;VICTORY_PIPELINE_SKIP_MS=1500".into(),
        },
        ProfileSpec {
            id: "nativo-bench".into(),
            name: "Nativo 1080p Benchmark".into(),
            subtitle: "1920x1080 sin Frame Gen con telemetria PREP_PARTS activa para medir ms reales".into(),
            resolution: "1920x1080".into(),
            fg_mode: 0,
            tex_max: 4096,
            sharpen: 1.0,
            fps_cap: 0,
            sun_shadows: true,
            high_lod: true,
            wave64_fix: true,
            audio_on: true,
            mouse_lock: true,
            series_s: true,
            extra_env: format!("{};VICTORY_PREP_PARTS=1", TURBO_1080P_ENV),
        },
    ]
}

pub fn app_data_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    let dir = base.join("ApexPolarisLauncher");
    let _ = fs::create_dir_all(&dir);
    let _ = fs::create_dir_all(dir.join("logs"));
    let _ = fs::create_dir_all(dir.join("backups"));
    dir
}

pub fn config_path() -> PathBuf {
    app_data_dir().join("config.json")
}

pub fn skip_file_path() -> PathBuf {
    app_data_dir().join("skip.txt")
}

pub fn write_sites_path() -> PathBuf {
    app_data_dir().join("write-sites.txt")
}

pub fn detect_default_victory_exe() -> String {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("runtime").join("victory.exe"));
            candidates.push(dir.join("simo").join("victory.exe"));
            candidates.push(dir.join("victory.exe"));
        }
    }

    for c in candidates {
        if c.is_file() {
            return c.to_string_lossy().to_string();
        }
    }
    String::new()
}

pub fn detect_default_game_exe() -> String {
    String::new()
}

pub fn seed_support_files_if_missing() {
    let dst_skip = skip_file_path();
    let dst_ws = write_sites_path();
    let mut skip_sources: Vec<PathBuf> = Vec::new();
    let mut ws_sources: Vec<PathBuf> = Vec::new();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            skip_sources.push(dir.join("preset").join("skip.txt"));
            skip_sources.push(dir.join("presets").join("skip.txt"));
            ws_sources.push(dir.join("preset").join("write-sites.txt"));
            ws_sources.push(dir.join("presets").join("write-sites.txt"));
            ws_sources.push(dir.join("rx580").join("write-sites.txt"));
        }
    }

    if !dst_skip.is_file() {
        for s in skip_sources {
            if s.is_file() && fs::copy(&s, &dst_skip).is_ok() {
                break;
            }
        }
    }
    if !dst_ws.is_file() {
        for s in ws_sources {
            if s.is_file() && fs::copy(&s, &dst_ws).is_ok() {
                break;
            }
        }
    }
}

impl Default for LauncherConfig {
    fn default() -> Self {
        let p = &builtin_profiles()[0];
        Self {
            active_profile: p.id.clone(),
            game_exe: detect_default_game_exe(),
            victory_exe: detect_default_victory_exe(),
            resolution: p.resolution.clone(),
            fg_mode: p.fg_mode,
            tex_max: p.tex_max,
            sharpen: p.sharpen,
            fps_cap: p.fps_cap,
            sun_shadows: p.sun_shadows,
            high_lod: p.high_lod,
            wave64_fix: p.wave64_fix,
            audio_on: p.audio_on,
            mouse_lock: p.mouse_lock,
            series_s: p.series_s,
            show_hud: true,
            memory_watchdog: true,
            extra_env: p.extra_env.clone(),
        }
    }
}

pub fn load_config() -> LauncherConfig {
    seed_support_files_if_missing();
    let path = config_path();
    if let Ok(text) = fs::read_to_string(&path) {
        if let Ok(mut cfg) = serde_json::from_str::<LauncherConfig>(&text) {
            if cfg.victory_exe.is_empty() || !Path::new(&cfg.victory_exe).is_file() {
                let detected = detect_default_victory_exe();
                if !detected.is_empty() {
                    cfg.victory_exe = detected;
                }
            }
            if cfg.game_exe.is_empty() || !Path::new(&cfg.game_exe).is_file() {
                let detected = detect_default_game_exe();
                if !detected.is_empty() {
                    cfg.game_exe = detected;
                }
            }
            // Auto-migrate legacy pre-v2.0.0 configs that lacked VICTORY_TEXTURE_POOL / VICTORY_THIN
            // or still had VICTORY_TEXTURE_STORE=1 enabled (which causes 5 FPS / driving freezes on 16 GB RAM).
            if cfg.active_profile == "favorito-experimento"
                || !cfg.extra_env.contains("VICTORY_TEXTURE_POOL=1")
                || !cfg.extra_env.contains("VICTORY_THIN=1")
                || cfg.extra_env.contains("VICTORY_TEXTURE_STORE=1")
            {
                cfg.active_profile = "apex-zero-freeze".into();
                cfg.extra_env = EXPERIMENTO_PRO_ENV.into();
                let _ = save_config(&cfg);
            }
            return cfg;
        }
    }
    let cfg = LauncherConfig::default();
    let _ = save_config(&cfg);
    cfg
}

pub fn save_config(cfg: &LauncherConfig) -> Result<(), String> {
    let path = config_path();
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

pub fn read_live_switches() -> LiveSwitches {
    let mut sw = LiveSwitches::default();
    let path = skip_file_path();
    if let Ok(content) = fs::read_to_string(&path) {
        for raw in content.lines() {
            let line = raw.trim();
            if let Some(rest) = line.strip_prefix('@') {
                if let Some((k, v)) = rest.split_once('=') {
                    let key = k.trim();
                    let val = v.trim();
                    match key {
                        "fps_wave" => sw.fps_wave = val != "0",
                        "shader_replace" => sw.shader_replace = val != "0",
                        "mesh_packed" => sw.mesh_packed = val != "0",
                        "indirect_batch8" => sw.indirect_batch8 = val != "0",
                        "floor_gloss_fix" => sw.floor_gloss_fix = val != "0",
                        "ambient_safe" => sw.ambient_safe = val != "0",
                        "ui_plane_fallback" => sw.ui_plane_fallback = val != "0",
                        "audio" => sw.audio = val != "0",
                        "fg" => {
                            if let Ok(n) = val.parse::<u8>() {
                                sw.fg = n;
                            }
                        }
                        "fpscap" => {
                            if let Ok(n) = val.parse::<u32>() {
                                sw.fpscap = n;
                            }
                        }
                        "texmax" => {
                            if let Ok(n) = val.parse::<u32>() {
                                sw.texmax = n;
                            }
                        }
                        "sharpen" => {
                            if let Ok(n) = val.parse::<f32>() {
                                sw.sharpen = n;
                            }
                        }
                        "ambient" => {
                            if let Ok(n) = val.parse::<f32>() {
                                sw.ambient = n;
                            }
                        }
                        "shade" => {
                            if let Ok(n) = val.parse::<u32>() {
                                sw.shade = n;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    sw
}

pub fn write_live_switches(sw: &LiveSwitches) -> Result<(), String> {
    let path = skip_file_path();
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let mut body_lines: Vec<String> = Vec::new();
    for line in existing.lines() {
        if !line.trim_start().starts_with('@') {
            body_lines.push(line.to_string());
        }
    }

    let mut pairs: BTreeMap<&str, String> = BTreeMap::new();
    pairs.insert("ambient", format!("{:.1}", sw.ambient));
    pairs.insert("texmax", sw.texmax.to_string());
    pairs.insert("shade", sw.shade.to_string());
    pairs.insert("sharpen", format!("{:.1}", sw.sharpen));
    pairs.insert("fpscap", sw.fpscap.to_string());
    pairs.insert("fps_wave", if sw.fps_wave { "1" } else { "0" }.into());
    pairs.insert(
        "shader_replace",
        if sw.shader_replace { "1" } else { "0" }.into(),
    );
    pairs.insert("mesh_packed", if sw.mesh_packed { "1" } else { "0" }.into());
    pairs.insert(
        "indirect_batch8",
        if sw.indirect_batch8 { "1" } else { "0" }.into(),
    );
    pairs.insert(
        "floor_gloss_fix",
        if sw.floor_gloss_fix { "1" } else { "0" }.into(),
    );
    pairs.insert(
        "ambient_safe",
        if sw.ambient_safe { "1" } else { "0" }.into(),
    );
    pairs.insert(
        "ui_plane_fallback",
        if sw.ui_plane_fallback { "1" } else { "0" }.into(),
    );
    pairs.insert("lod_scale", "0.05".into());
    pairs.insert("small_cull", "7".into());
    pairs.insert("veh_cut", "1".into());
    pairs.insert("fg", sw.fg.to_string());
    pairs.insert("fg_min_fps", "15".into());
    pairs.insert("nonlasting_wait", "50".into());
    pairs.insert("audio", if sw.audio { "1" } else { "0" }.into());

    for (k, v) in pairs {
        body_lines.push(format!("@{}={}", k, v));
    }

    fs::write(&path, body_lines.join("\n") + "\n").map_err(|e| e.to_string())
}

pub fn build_memory_patches(high_lod: bool, sun_shadows: bool) -> String {
    let mut patches: Vec<&str> = if high_lod {
        vec![
            "0x28d0d60=31c0c3:ffc9f7c1f7ffffff0f94c0c3",
            "0x1c9bea0=31c085c9b980000000c605c48b8b0601909090c4e279f7c9890582578b0683c007890d61578b0689055f578b06c3:31c085c9b980000000c605c48b8b06010f9fc0c4e279f7c9890582578b0683c007890d61578b0689055f578b06c3",
            "0x224360a=b83333b33e8905ebabf107c5f96ec090:c5fa1086d4000000c5fa1105e6abf107",
            "0x2243651=c705f161600400000040909090909090:c5fa10860c010000c5fa1105eb616004",
            "0x2243720=c70526d1d9060000003f909090:c5fa108684010000e813bcca03",
            "0x1df504d=c5f81105af913608:c5f81105ab913608",
        ]
    } else {
        vec![
            "0x28d0d60=31c0c3:ffc9f7c1f7ffffff0f94c0c3",
            "0x1c9bea0=31c085c9b980000000c605c48b8b0601909090c4e279f7c9890582578b0683c007890d61578b0689055f578b06c3:31c085c9b980000000c605c48b8b06010f9fc0c4e279f7c9890582578b0683c007890d61578b0689055f578b06c3",
            "0x224360a=b80000803f8905ebabf107c5f96ec090:c5fa1086d4000000c5fa1105e6abf107",
            "0x2243651=c705f161600400006040909090909090:c5fa10860c010000c5fa1105eb616004",
            "0x2243720=c70526d1d9060000c03f909090:c5fa108684010000e813bcca03",
            "0x1df504d=c5f81105af913608:c5f81105ab913608",
        ]
    };

    patches.extend_from_slice(&[
        "0x22436ff=31c990909090:8b8e78010000",
        "0x2243715=31c990909090:8b8e78010000",
        "0x22436e9=31c990909090:8a8e7c010000",
        "0x224370a=31c990909090:8b8e80010000",
        "0x2243738=31c931d29090909090909090:8b8e800000008b96b8000000",
        "0x224375c=31c990909090:8b8e6c010000",
        "0x2243751=31c990909090:8b8ea8000000",
        "0x22436c7=31c990909090:8b8e94010000",
        "0x22436d5=31c990909090:8b8e90010000",
        "0x2243602=31c990:8b4e74",
        "0x5702764=39c09090:83797400",
        "0x5b830cf=b80001000090894604b89000000090894608:8b87a00100008946048b87a4010000894608",
        "0x5b83101=31c990909090:8b8fbc010000",
        "0x2243767=31c931d29090909090:8b4e608b96d0000000",
        "0x224361f=31c931d29090909090:8b4e708b9628010000",
        "0x2243639=31c090909090:8b86b0000000",
        "0x1a66060=41b90100000090:448b8f8c010000",
        "0x45f48b=9090909090909090:c5fa5f05457ab605",
    ]);

    if !sun_shadows {
        patches.extend_from_slice(&[
            "0x5705b63=c705cb72dd0200000000:c705cb72dd0204000000",
            "0x97dc50=b90000000083f800:b90400000083f804",
            "0xcc146b=c70000004842:c7003d8d3043",
            "0x1ce8bb7=be0002000083fa03eb0d:be0004000083fa03770d",
            "0x5ad0b19=31c090909090:8b805c010000",
            "0x22436f4=31c990909090:8b8e54010000",
            "0x5ad0a87=31c990909090:8a8659010000",
            "0x5ad0a66=c5f857c090909090:c5fa1086bc000000",
            "0x5ad09fd=c5f857c090909090:c5fa1086c4010000",
            "0xcc1a8c=31c990:8b4868",
            "0x2243775=31c99090909090:837e68030f9dc1",
        ]);
    }

    patches.join(",")
}
