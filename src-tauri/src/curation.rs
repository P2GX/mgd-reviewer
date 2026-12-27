//! The curator's answers, in a JSON file with one entry for each curated case.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;

use serde::{Deserialize, Serialize};

const SCHEMA_VERSION: &str = "1.0";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Answer {
    Yes,
    No,
    #[serde(rename = "Insufficient information")]
    Insufficient,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurationFile {
    pub schema_version: String,
    /// Keyed by case ID, the form used by cases.tsv
    #[serde(default)]
    pub cases: BTreeMap<String, CaseCuration>,
}

impl Default for CurationFile {
    fn default() -> Self {
        Self { schema_version: SCHEMA_VERSION.to_string(), cases: BTreeMap::new() }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaseCuration {
    /// Bibliographic and other columns of cases.tsv, under their column names
    #[serde(default)]
    pub imported: BTreeMap<String, String>,
    /// Do the HPO terms match the diagnosis? Keyed by disease ID
    #[serde(default)]
    pub clinical_match: BTreeMap<String, Answer>,
    #[serde(default)]
    pub clinical_comment: String,
    /// Do family structure and segregation of the variants fit?
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cosegregation: Option<Answer>,
    #[serde(default)]
    pub cosegregation_comment: String,
    #[serde(default)]
    pub paper_decision: String,
    #[serde(default)]
    pub pedigree_description: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub decision_check: String,
    /// The variants and their classification when the case was last changed
    #[serde(default)]
    pub variants: Vec<VariantJudgement>,
    #[serde(default)]
    pub variant_status: String,
    #[serde(default)]
    pub curator_orcid: String,
    #[serde(default)]
    pub date: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantJudgement {
    pub disease_id: String,
    pub disease_label: String,
    pub gene: String,
    pub variant: String,
    pub alleles: u64,
    pub assessment: String,
}

/// A file that does not exist yet is an empty one; anything unreadable is an
/// error, so that it can never be overwritten.
pub fn read(path: &str) -> Result<CurationFile, String> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(CurationFile::default()),
        Err(e) => return Err(format!("Could not read {path}: {e}")),
    };
    let file: CurationFile = serde_json::from_str(&content)
        .map_err(|e| format!("{path} is not a case curation file: {e}"))?;
    if file.schema_version != SCHEMA_VERSION {
        return Err(format!("Unsupported schema version {}", file.schema_version));
    }
    Ok(file)
}

/// Write to a temporary file first, so a failure cannot truncate existing work.
pub fn write(path: &str, file: &CurationFile) -> Result<(), String> {
    let json = serde_json::to_string_pretty(file).map_err(|e| e.to_string())?;
    let temporary = format!("{path}.tmp");
    fs::write(&temporary, json)
        .and_then(|()| fs::rename(&temporary, path))
        .map_err(|e| format!("Could not save {path}: {e}"))
}

/// Store one case, leaving all others as they are on disk.
pub fn save_case(path: &str, id: String, entry: CaseCuration) -> Result<(), String> {
    let mut file = read(path)?;
    file.cases.insert(id, entry);
    write(path, &file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_one_case_at_a_time() {
        let path = std::env::temp_dir().join(format!("mgd-test-{}.json", std::process::id()));
        let path = path.to_str().unwrap();
        let _ = fs::remove_file(path);
        let entry = CaseCuration { cosegregation: Some(Answer::Insufficient), ..Default::default() };
        save_case(path, "a".into(), entry.clone()).unwrap();
        save_case(path, "b".into(), entry).unwrap();
        assert_eq!(read(path).unwrap().cases.len(), 2);
        assert!(fs::read_to_string(path).unwrap().contains("\"Insufficient information\""));
        fs::write(path, "{\"other\": 1}").unwrap();
        assert!(save_case(path, "c".into(), CaseCuration::default()).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "{\"other\": 1}");
        fs::remove_file(path).unwrap();
    }
}
