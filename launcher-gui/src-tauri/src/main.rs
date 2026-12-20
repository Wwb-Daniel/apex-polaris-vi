#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod profiles;
mod runner;
mod system;

use profiles::{
    app_data_dir, builtin_profiles, load_config, read_live_switches, save_config,
    write_live_switches, LauncherConfig, LiveSwitches, ProfileSpec,
};
use runner::{
    backup_saves_now, spawn_victory, spawn_warm_cache, stop_victory, ProcessState, RunnerStatus,
};
use std::process::Command;
use std::sync::{Arc, Mutex};
use sysinfo::System;
use system::{collect_hardware_info, sample_live_metrics, HardwareInfo, LiveMetrics};
use tauri::{AppHandle, State};

struct AppState {
    process: Arc<ProcessState>,
    sys: Mutex<System>,
}

#[tauri::command]
fn get_profiles() -> Vec<ProfileSpec> {
    builtin_profiles()
}

#[tauri::command]
fn get_config() -> LauncherConfig {
    load_config()
}

#[tauri::command]
fn update_config(config: LauncherConfig) -> Result<(), String> {
    save_config(&config)
}

#[tauri::command]
fn get_hardware_info(victory_exe: String, game_exe: String) -> HardwareInfo {
    collect_hardware_info(&victory_exe, &game_exe)
}

#[tauri::command]
fn get_live_metrics(state: State<'_, AppState>) -> LiveMetrics {
    let mut sys = state.sys.lock().unwrap();
    sample_live_metrics(&mut sys)
}

#[tauri::command]
fn get_live_switches() -> LiveSwitches {
    read_live_switches()
}

#[tauri::command]
fn save_live_switches(switches: LiveSwitches) -> Result<(), String> {
    write_live_switches(&switches)
}

#[tauri::command]
fn launch_game(
    app: AppHandle,
    state: State<'_, AppState>,
    config: LauncherConfig,
    dry_run: bool,
) -> Result<RunnerStatus, String> {
    save_config(&config)?;
    spawn_victory(app, state.process.clone(), &config, dry_run)
}

#[tauri::command]
fn warm_cache(
    app: AppHandle,
    state: State<'_, AppState>,
    config: LauncherConfig,
) -> Result<RunnerStatus, String> {
    spawn_warm_cache(app, state.process.clone(), &config)
}

#[tauri::command]
fn stop_game(app: AppHandle, state: State<'_, AppState>) -> Result<RunnerStatus, String> {
    stop_victory(app, state.process.clone())
}

#[tauri::command]
fn pick_exe_file(title: String) -> Option<String> {
    rfd::FileDialog::new()
        .set_title(&title)
        .add_filter("Ejecutable", &["exe"])
        .pick_file()
        .map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
fn backup_saves() -> Result<String, String> {
    backup_saves_now()
}

#[tauri::command]
fn open_data_folder(subfolder: String) -> Result<(), String> {
    let target = if subfolder.is_empty() {
        app_data_dir()
    } else {
        app_data_dir().join(subfolder)
    };
    Command::new("explorer")
        .arg(&target)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn main() {
    let state = AppState {
        process: Arc::new(ProcessState::default()),
        sys: Mutex::new(System::new_all()),
    };

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_profiles,
            get_config,
            update_config,
            get_hardware_info,
            get_live_metrics,
            get_live_switches,
            save_live_switches,
            launch_game,
            warm_cache,
            stop_game,
            pick_exe_file,
            backup_saves,
            open_data_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Apex Polaris Launcher");
}
