mod cases;
mod curation;
mod settings;
mod tsv;

use cases::Overview;
use curation::{CaseCuration, CurationFile};
use settings::Settings;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// Read the cohort, ACMG Curator and TSV files afresh. Nothing is written.
#[tauri::command]
fn load_cases(cohorts: String, acmg: Option<String>, tsv: Option<String>) -> Result<Overview, String> {
    cases::load(&cohorts, acmg.as_deref(), tsv.as_deref())
}

#[tauri::command]
fn open_curation(path: String) -> Result<CurationFile, String> {
    curation::read(&path)
}

/// Start an empty curation file; an existing one is opened unchanged.
#[tauri::command]
fn new_curation(path: String) -> Result<CurationFile, String> {
    let file = curation::read(&path)?;
    curation::write(&path, &file)?;
    Ok(file)
}

#[tauri::command]
fn save_case(path: String, id: String, entry: CaseCuration) -> Result<(), String> {
    curation::save_case(&path, id, entry)
}

fn settings_file(app: &AppHandle) -> Result<PathBuf, String> {
    let folder = app.path().app_config_dir().map_err(|e| e.to_string())?;
    Ok(folder.join("settings.json"))
}

#[tauri::command]
fn load_settings(app: AppHandle) -> Result<Option<Settings>, String> {
    settings::read(&settings_file(&app)?)
}

#[tauri::command]
fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    settings::write(&settings_file(&app)?, &settings)
}

#[tauri::command]
fn missing_paths(settings: Settings) -> Vec<&'static str> {
    settings.missing()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            load_cases,
            open_curation,
            new_curation,
            save_case,
            load_settings,
            save_settings,
            missing_paths
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
