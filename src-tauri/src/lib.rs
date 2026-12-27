mod cases;
mod curation;
mod tsv;

use cases::Overview;
use curation::{CaseCuration, CurationFile};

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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![load_cases, open_curation, new_curation, save_case])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
