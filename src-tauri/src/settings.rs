//! The locations of the files last used, in settings.json in the app's
//! configuration folder.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// An empty string means that nothing has been chosen
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub cohorts: String,
    pub acmg: String,
    pub tsv: String,
    pub curation: String,
}

impl Settings {
    /// The names of the chosen locations that are not there (any more)
    pub fn missing(&self) -> Vec<&'static str> {
        [
            ("cohorts", &self.cohorts, Path::new(&self.cohorts).is_dir()),
            ("acmg", &self.acmg, Path::new(&self.acmg).is_file()),
            ("tsv", &self.tsv, Path::new(&self.tsv).is_file()),
            ("curation", &self.curation, Path::new(&self.curation).is_file()),
        ]
        .into_iter()
        .filter(|(_, path, found)| !path.is_empty() && !found)
        .map(|(name, _, _)| name)
        .collect()
    }
}

/// None if there is no settings file yet
pub fn read(file: &Path) -> Result<Option<Settings>, String> {
    let content = match fs::read_to_string(file) {
        Ok(content) => content,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Could not read {}: {e}", file.display())),
    };
    serde_json::from_str(&content)
        .map(Some)
        .map_err(|e| format!("{} is not a settings file: {e}", file.display()))
}

pub fn write(file: &Path, settings: &Settings) -> Result<(), String> {
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    let temporary = file.with_extension("json.tmp");
    file.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&temporary, json))
        .and_then(|()| fs::rename(&temporary, file))
        .map_err(|e| format!("Could not save {}: {e}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_what_was_saved_and_reports_missing_files() {
        let folder = std::env::temp_dir().join(format!("mgd-settings-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let file = folder.join("config").join("settings.json");
        assert_eq!(read(&file).unwrap(), None);

        let mut settings = Settings {
            cohorts: folder.display().to_string(),
            curation: file.display().to_string(),
            ..Default::default()
        };
        write(&file, &settings).unwrap();
        assert_eq!(read(&file).unwrap().unwrap(), settings);
        assert!(settings.missing().is_empty());

        settings.acmg = folder.join("gone.json").display().to_string();
        settings.curation = folder.display().to_string(); // a folder, not a file
        assert_eq!(settings.missing(), ["acmg", "curation"]);

        fs::write(&file, "not JSON").unwrap();
        assert!(read(&file).is_err());
        fs::remove_dir_all(&folder).unwrap();
    }
}
