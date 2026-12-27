//! The cases, taken from the phenopacket cohort files, with the classification of
//! their variants from the ACMG Curator file.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

const RECESSIVE: &str = "HP:0000007";
const ACCEPTED: [&str; 3] = ["Pathogenic", "Likely pathogenic", "Reduced penetrance"];
const VARIANT_MAPS: [&str; 4] =
    ["hgvsVariants", "structuralVariants", "intergenicVariants", "mitochondrialVariants"];

#[derive(Debug, Default, Serialize)]
pub struct Overview {
    pub cases: Vec<Case>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum Status {
    /// Every diagnosis has enough pathogenic or likely pathogenic alleles
    #[serde(rename = "P/LP")]
    Supported,
    #[default]
    #[serde(rename = "to curate")]
    ToCurate,
    #[serde(rename = "not P/LP")]
    NotSupported,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Case {
    /// PMID and individual, in the form used by cases.tsv
    pub id: String,
    pub pmid: String,
    pub title: String,
    pub individual: String,
    pub sex: String,
    pub age: String,
    pub file: String,
    pub diagnoses: Vec<Diagnosis>,
    /// Alleles in a gene that belongs to none of the diagnoses
    pub other_variants: Vec<Variant>,
    pub phenotypes: Vec<Term>,
    /// Terms reported as absent
    pub excluded: Vec<Term>,
    pub status: Status,
    /// The row of cases.tsv for this case, if there is one
    pub imported: BTreeMap<String, String>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnosis {
    pub disease_id: String,
    pub disease_label: String,
    pub inheritance: Vec<String>,
    pub genes: Vec<String>,
    pub variants: Vec<Variant>,
    /// P/LP alleles needed: two for a recessive disease, otherwise one
    pub needed: u64,
    pub supporting: u64,
    pub status: Status,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct Variant {
    pub gene: String,
    pub label: String,
    pub alleles: u64,
    /// The classification for this disease, or why there is none
    pub assessment: String,
    /// Finished in ACMG Curator
    pub finished: bool,
    pub rejection: String,
    #[serde(skip)]
    pub supports: bool,
    #[serde(skip)]
    pub open: bool,
}

#[derive(Debug, Serialize)]
pub struct Term {
    pub id: String,
    pub label: String,
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn case_id(pmid: &str, individual: &str) -> String {
    format!("{pmid}_{individual}")
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

/// A repeat without its end position, as ACMG Curator adds it and cohort files may not.
fn short_repeat(hgvs: &str) -> String {
    let Some((start, rest)) = hgvs.split_once('_') else {
        return hgvs.to_string();
    };
    let unit = rest.find(|c: char| "ACGT".contains(c)).unwrap_or(rest.len());
    format!("{start}{}", &rest[unit..])
}

fn plain_text(value: &Value) -> String {
    text(value).chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_lowercase()
}

/// Copy number variants of the gene that ACMG Curator has under another description.
fn similar<'a>(acmg: &'a Value, variant: &Value) -> Vec<&'a str> {
    list(&acmg["copyNumberVariants"])
        .iter()
        .filter(|v| v["variant"]["geneSymbol"] == variant["geneSymbol"])
        .filter_map(|v| v["variant"]["label"].as_str())
        .collect()
}

/// The curations that ACMG Curator holds for a phenopacket variant.
fn curations<'a>(acmg: &'a Value, key: &str, variant: &Value) -> Option<&'a [Value]> {
    let by_key = |field: &str| {
        list(&acmg[field])
            .iter()
            .find(|v| v["variant"]["variantKey"].as_str() == Some(key))
    };
    // repeat expansions have keys of their own, so compare the description
    let repeat = || {
        list(&acmg["repeatVariants"]).iter().find(|r| {
            r["gene"] == variant["symbol"]
                && r["transcript"] == variant["transcript"]
                && short_repeat(&text(&r["hgvs"])) == short_repeat(&text(&variant["hgvs"]))
        })
    };
    // copy number variants match if gene and description are the same
    let copy_number = || {
        list(&acmg["copyNumberVariants"]).iter().find(|v| {
            v["variant"]["geneSymbol"] == variant["geneSymbol"]
                && plain_text(&v["variant"]["label"]) == plain_text(&variant["label"])
        })
    };
    by_key("variants")
        .or_else(|| variant["label"].is_string().then(copy_number).flatten())
        .or_else(repeat)
        .map(|v| list(&v["curations"]))
}

fn assessed(mut variant: Variant, found: Option<&[Value]>, disease_id: &str) -> Variant {
    variant.open = true;
    let Some(found) = found else {
        variant.assessment = "not in ACMG file".to_string();
        return variant;
    };
    let Some(curation) = found.iter().find(|c| c["diseaseId"] == disease_id) else {
        variant.assessment = "not curated for this disease".to_string();
        return variant;
    };
    // sequence and copy number verdicts are objects, repeat verdicts are text
    let verdict = &curation["verdict"];
    let class = verdict["classification"].as_str().or_else(|| verdict.as_str());
    variant.finished = curation["finished"].as_bool().unwrap_or(false);
    variant.rejection = text(&curation["rejection"]);
    variant.supports = variant.rejection.is_empty() && class.is_some_and(|c| ACCEPTED.contains(&c));
    variant.open = variant.rejection.is_empty() && !variant.finished;
    variant.assessment = class.unwrap_or("not evaluated").to_string();
    variant
}

/// Read one row of a cohort file.
fn case(cohort: &Value, row: &Value, acmg: &Value, file: &str) -> Case {
    let data = &row["individualData"];
    let pmid = text(&data["pmid"]).replace(':', "_");
    let individual = text(&data["individualId"]);
    let alleles: Vec<(&String, u64)> = row["alleleCountMap"]
        .as_object()
        .map(|m| m.iter().map(|(k, v)| (k, v.as_u64().unwrap_or(0))).collect())
        .unwrap_or_default();
    let described = |key: &str| {
        VARIANT_MAPS.iter().map(|m| &cohort[*m][key]).find(|v| v.is_object()).unwrap_or(&Value::Null)
    };
    let plain = |key: &str, count: u64| {
        let v = described(key);
        let gene = [&v["symbol"], &v["geneSymbol"]].iter().find_map(|g| g.as_str()).unwrap_or("");
        let label = [&v["hgvs"], &v["label"]].iter().find_map(|g| g.as_str()).unwrap_or(key);
        Variant { gene: gene.to_string(), label: label.to_string(), alleles: count, ..Variant::default() }
    };

    let mut used = BTreeSet::new();
    let diagnoses: Vec<Diagnosis> = list(&row["diseaseIdList"])
        .iter()
        .filter_map(Value::as_str)
        .map(|id| {
            let disease = list(&cohort["diseaseList"])
                .iter()
                .find(|d| d["diseaseId"] == id)
                .unwrap_or(&Value::Null);
            let genes: Vec<String> = list(&disease["geneTranscriptList"])
                .iter()
                .map(|g| text(&g["geneSymbol"]))
                .collect();
            let modes = list(&disease["modeOfInheritanceList"]);
            let needed = if modes.iter().any(|m| m["hpoId"] == RECESSIVE) { 2 } else { 1 };
            let variants: Vec<Variant> = alleles
                .iter()
                .filter(|(key, count)| genes.contains(&plain(key, *count).gene))
                .map(|(key, count)| {
                    used.insert((*key).clone());
                    let found = curations(acmg, key, described(key));
                    let mut variant = assessed(plain(key, *count), found, id);
                    let others = similar(acmg, described(key));
                    if found.is_none() && described(key)["label"].is_string() && !others.is_empty() {
                        variant.assessment = format!(
                            "no match; ACMG Curator describes a {} variant as: {}",
                            variant.gene,
                            others.join(", ")
                        );
                    }
                    variant
                })
                .collect();
            let supporting = variants.iter().filter(|v| v.supports).map(|v| v.alleles).sum();
            let status = if supporting >= needed {
                Status::Supported
            } else if variants.iter().any(|v| v.open) {
                Status::ToCurate
            } else {
                Status::NotSupported
            };
            Diagnosis {
                disease_id: id.to_string(),
                disease_label: text(&disease["diseaseLabel"]),
                inheritance: modes.iter().map(|m| text(&m["hpoLabel"])).collect(),
                genes,
                variants,
                needed,
                supporting,
                status,
            }
        })
        .collect();

    let status = if diagnoses.iter().any(|d| d.status == Status::NotSupported) {
        Status::NotSupported
    } else if !diagnoses.is_empty() && diagnoses.iter().all(|d| d.status == Status::Supported) {
        Status::Supported
    } else {
        Status::ToCurate
    };
    // other types, such as an age of onset, also mean that the term was observed
    let terms = |wanted: fn(&str) -> bool| -> Vec<Term> {
        list(&cohort["hpoHeaders"])
            .iter()
            .zip(list(&row["hpoData"]))
            .filter(|(_, value)| value["type"].as_str().is_some_and(wanted))
            .map(|(term, _)| Term { id: text(&term["hpoId"]), label: text(&term["hpoLabel"]) })
            .collect()
    };
    let phenotypes = terms(|t| t != "Na" && t != "Excluded");
    let excluded = terms(|t| t == "Excluded");

    Case {
        id: case_id(&pmid, &individual),
        pmid: pmid.trim_start_matches("PMID_").to_string(),
        title: text(&data["title"]),
        individual,
        sex: text(&data["sex"]),
        age: text(&data["ageAtLastEncounter"]),
        file: file.to_string(),
        other_variants: alleles
            .iter()
            .filter(|(key, _)| !used.contains(*key))
            .map(|(key, count)| plain(key, *count))
            .collect(),
        diagnoses,
        phenotypes,
        excluded,
        status,
        imported: BTreeMap::new(),
    }
}

fn read_json(path: &Path) -> Result<Value, String> {
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&content).map_err(|e| e.to_string())
}

pub fn load(cohorts: &str, acmg: Option<&str>, tsv: Option<&str>) -> Result<Overview, String> {
    let acmg = match acmg {
        Some(path) => {
            let value = read_json(Path::new(path)).map_err(|e| format!("{path}: {e}"))?;
            if !value["schemaVersion"].is_string() {
                return Err(format!("{path} is not an ACMG Curator file"));
            }
            value
        }
        None => Value::Null,
    };
    let mut files: Vec<_> = fs::read_dir(cohorts)
        .map_err(|e| format!("Could not read {cohorts}: {e}"))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();

    let mut overview = Overview::default();
    let mut found: BTreeMap<String, Case> = BTreeMap::new();
    for path in files {
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let cohort = match read_json(&path) {
            Ok(value) if value["rows"].is_array() => value,
            Ok(_) => {
                overview.warnings.push(format!("{name}: not a cohort file, skipped"));
                continue;
            }
            Err(e) => {
                overview.warnings.push(format!("{name}: {e}"));
                continue;
            }
        };
        for row in list(&cohort["rows"]) {
            let case = case(&cohort, row, &acmg, &name);
            match found.get(&case.id) {
                Some(first) => overview.warnings.push(format!(
                    "{} is in {} and in {name}; the first is shown",
                    case.id, first.file
                )),
                None => {
                    found.insert(case.id.clone(), case);
                }
            }
        }
    }
    if let Some(path) = tsv {
        let content = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        for (id, row) in crate::tsv::parse(&content)? {
            // the same normalisation as for the cohort files
            match found.get_mut(&case_id(&id, "")) {
                Some(case) => case.imported = row,
                None => overview.warnings.push(format!("{id} is in the TSV file but in no cohort file")),
            }
        }
    }
    overview.cases = found.into_values().collect();
    Ok(overview)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn cohort() -> Value {
        json!({
            "diseaseList": [
                {"diseaseId": "OMIM:1", "diseaseLabel": "Dominant",
                 "modeOfInheritanceList": [{"hpoId": "HP:0000006", "hpoLabel": "AD"}],
                 "geneTranscriptList": [{"geneSymbol": "AAA"}]},
                {"diseaseId": "OMIM:2", "diseaseLabel": "Recessive",
                 "modeOfInheritanceList": [{"hpoId": RECESSIVE, "hpoLabel": "AR"}],
                 "geneTranscriptList": [{"geneSymbol": "BBB"}]}
            ],
            "hpoHeaders": [{"hpoId": "HP:1", "hpoLabel": "one"}, {"hpoId": "HP:2", "hpoLabel": "two"}],
            "hgvsVariants": {
                "a": {"symbol": "AAA", "hgvs": "c.1A>G"},
                "b": {"symbol": "BBB", "hgvs": "c.2A>G"}
            },
            "rows": [{
                "individualData": {"pmid": "PMID:5", "individualId": "Family 2, III-3"},
                "diseaseIdList": ["OMIM:1", "OMIM:2"],
                "alleleCountMap": {"a": 1, "b": 2},
                "hpoData": [{"type": "Observed"}, {"type": "Excluded"}]
            }]
        })
    }

    fn curated(disease: &str, class: &str, finished: bool) -> Value {
        json!([{"diseaseId": disease, "verdict": {"classification": class}, "finished": finished}])
    }

    fn run(acmg: Value) -> Case {
        let cohort = cohort();
        case(&cohort, &cohort["rows"][0], &acmg, "x.json")
    }

    #[test]
    fn derives_the_case_from_the_cohort() {
        let case = run(Value::Null);
        assert_eq!(case.id, "PMID_5_Family_2_III_3");
        assert_eq!((case.pmid.as_str(), case.phenotypes.len()), ("5", 1));
        assert_eq!(case.status, Status::ToCurate);
        assert_eq!(case.diagnoses[1].needed, 2);
    }

    #[test]
    fn takes_the_status_from_the_acmg_file() {
        let file = |second: Value| {
            json!({"variants": [
                {"variant": {"variantKey": "a"}, "curations": curated("OMIM:1", "Likely pathogenic", false)},
                {"variant": {"variantKey": "b"}, "curations": second}
            ]})
        };
        // homozygous: one curated variant supplies both alleles
        assert_eq!(run(file(curated("OMIM:2", "Pathogenic", true))).status, Status::Supported);
        assert_eq!(run(file(curated("OMIM:2", "Uncertain significance", true))).status, Status::NotSupported);
        assert_eq!(run(file(curated("OMIM:2", "Uncertain significance", false))).status, Status::ToCurate);
        assert_eq!(run(file(curated("OMIM:9", "Pathogenic", true))).status, Status::ToCurate);
    }

    #[test]
    fn matches_repeats_and_copy_number_variants_by_description() {
        assert_eq!(short_repeat("c.*224_*283CTG[1000]"), "c.*224CTG[1000]");
        assert_eq!(short_repeat("c.*224CTG[1000]"), "c.*224CTG[1000]");
        let acmg = json!({"copyNumberVariants": [
            {"variant": {"variantKey": "x", "geneSymbol": "PMP22", "label": "PMP-22 duplication"}, "curations": []}
        ]});
        let same = json!({"geneSymbol": "PMP22", "label": "PMP22 Duplication"});
        assert!(curations(&acmg, "y", &same).is_some());
        let other = json!({"geneSymbol": "PMP22", "label": "PMP22 deletion"});
        assert!(curations(&acmg, "y", &other).is_none());
    }

    /// MGD_COHORTS=<folder> ACMG_FILE=<file> cargo test reads_real -- --ignored --nocapture
    #[test]
    #[ignore = "needs your files"]
    fn reads_real_files() {
        let cohorts = std::env::var("MGD_COHORTS").unwrap();
        let acmg = std::env::var("ACMG_FILE").ok();
        let overview = load(&cohorts, acmg.as_deref(), std::env::var("CASES_TSV").ok().as_deref()).unwrap();
        println!("with TSV row {}", overview.cases.iter().filter(|c| !c.imported.is_empty()).count());
        let count = |status| overview.cases.iter().filter(|c| c.status == status).count();
        println!(
            "{} cases: {} P/LP, {} to curate, {} not P/LP",
            overview.cases.len(),
            count(Status::Supported),
            count(Status::ToCurate),
            count(Status::NotSupported)
        );
        let others = overview.cases.iter().filter(|c| !c.other_variants.is_empty()).count();
        let bare = overview.cases.iter().flat_map(|c| &c.diagnoses).filter(|d| d.variants.is_empty()).count();
        println!("cases with unassigned alleles {others}, diagnoses without variants {bare}");
        for variant in overview.cases.iter().flat_map(|c| &c.diagnoses).flat_map(|d| &d.variants) {
            if variant.assessment != "not in ACMG file" {
                println!("{} {} {}", variant.gene, variant.label, variant.assessment);
            }
        }
        overview.warnings.iter().for_each(|w| println!("{w}"));
    }
}
