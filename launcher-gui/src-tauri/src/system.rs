use serde::Serialize;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use sysinfo::System;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareInfo {
    pub cpu_name: String,
    pub logical_cores: usize,
    pub gpu_name: String,
    pub ram_total_gb: f64,
    pub ram_used_gb: f64,
    pub ram_free_gb: f64,
    pub swap_total_gb: f64,
    pub commit_total_gb: f64,
    pub victory_found: bool,
    pub agility_sdk_found: bool,
    pub shader_replace_found: bool,
    pub game_found: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveMetrics {
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub ram_percent: f64,
    pub cpu_usage: f32,
}

fn detect_gpu_name() -> String {
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "(Get-CimInstance Win32_VideoController | Where-Object { $_.Name -and $_.Name -notmatch 'Microsoft Basic|Parsec|Virtual' } | Sort-Object AdapterRAM -Descending | Select-Object -First 1 -ExpandProperty Name)",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if let Ok(o) = out {
        let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
        if !s.is_empty() {
            return s;
        }
    }
    "GPU DirectX 12".into()
}

pub fn collect_hardware_info(victory_exe: &str, game_exe: &str) -> HardwareInfo {
    let mut sys = System::new_all();
    sys.refresh_memory();
    sys.refresh_cpu_all();

    let cpu_name = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "CPU x64".into());

    let logical_cores = sys.cpus().len().max(1);
    let gb = 1024.0 * 1024.0 * 1024.0;
    let ram_total_gb = (sys.total_memory() as f64 / gb * 10.0).round() / 10.0;
    let ram_used_gb = (sys.used_memory() as f64 / gb * 10.0).round() / 10.0;
    let ram_free_gb = ((ram_total_gb - ram_used_gb).max(0.0) * 10.0).round() / 10.0;
    let swap_total_gb = (sys.total_swap() as f64 / gb * 10.0).round() / 10.0;
    let commit_total_gb = ((ram_total_gb + swap_total_gb) * 10.0).round() / 10.0;

    let v_path = Path::new(victory_exe);
    let victory_found = !victory_exe.is_empty() && v_path.is_file();
    let v_dir = v_path.parent();
    let agility_sdk_found = v_dir
        .map(|d| d.join("D3D12").join("D3D12Core.dll").is_file())
        .unwrap_or(false);
    let shader_replace_found = v_dir
        .map(|d| d.join("shader-replace").is_dir())
        .unwrap_or(false);
    let game_found = !game_exe.is_empty() && Path::new(game_exe).is_file();

    let mut warnings = Vec::new();
    if !victory_found {
        warnings.push("No se encontro victory.exe; selecciona el binario en Configuracion.".into());
    }
    if !game_found {
        warnings.push("Selecciona game_scarlett_master.exe para poder lanzar el titulo.".into());
    }
    if victory_found && !agility_sdk_found {
        warnings.push("Falta D3D12\\D3D12Core.dll junto a victory.exe (Agility SDK 620).".into());
    }
    if commit_total_gb > 0.0 && commit_total_gb < 34.0 {
        warnings.push(format!(
            "RAM + Pagefile ({:.1} GB) bajo 34 GB: recomienda archivo de paginacion en SSD.",
            commit_total_gb
        ));
    }

    HardwareInfo {
        cpu_name,
        logical_cores,
        gpu_name: detect_gpu_name(),
        ram_total_gb,
        ram_used_gb,
        ram_free_gb,
        swap_total_gb,
        commit_total_gb,
        victory_found,
        agility_sdk_found,
        shader_replace_found,
        game_found,
        warnings,
    }
}

pub fn sample_live_metrics(sys: &mut System) -> LiveMetrics {
    sys.refresh_memory();
    sys.refresh_cpu_usage();
    let gb = 1024.0 * 1024.0 * 1024.0;
    let ram_total_gb = (sys.total_memory() as f64 / gb * 10.0).round() / 10.0;
    let ram_used_gb = (sys.used_memory() as f64 / gb * 10.0).round() / 10.0;
    let ram_percent = if ram_total_gb > 0.0 {
        (ram_used_gb / ram_total_gb * 100.0).round()
    } else {
        0.0
    };
    let cpu_usage = (sys.global_cpu_usage() * 10.0).round() / 10.0;
    LiveMetrics {
        ram_used_gb,
        ram_total_gb,
        ram_percent,
        cpu_usage,
    }
}
