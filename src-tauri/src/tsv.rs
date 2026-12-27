//! The columns of cases.tsv.

use std::collections::BTreeMap;

fn unquote(cell: &str) -> String {
    let cell = cell.trim();
    match cell.strip_prefix('"').and_then(|c| c.strip_suffix('"')) {
        Some(inner) => inner.replace("\"\"", "\""),
        None => cell.to_string(),
    }
}

/// Each row as column name and value, keyed by its case_id.
pub fn parse(text: &str) -> Result<Vec<(String, BTreeMap<String, String>)>, String> {
    let mut lines = text.trim_start_matches('\u{feff}').lines().filter(|l| !l.trim().is_empty());
    let header: Vec<String> = lines.next().unwrap_or_default().split('\t').map(unquote).collect();
    let id = header
        .iter()
        .position(|h| h == "case_id")
        .ok_or("The TSV file has no column case_id")?;
    Ok(lines
        .map(|line| {
            let cells: Vec<String> = line.split('\t').map(unquote).collect();
            let row = header
                .iter()
                .enumerate()
                .map(|(i, name)| (name.clone(), cells.get(i).cloned().unwrap_or_default()))
                .collect();
            (cells.get(id).cloned().unwrap_or_default(), row)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_quoted_cells_and_windows_line_ends() {
        let rows = parse("case_id\ttitle\tnotes\r\nPMID_1_a\t\"A \"\"quoted\"\" title\"\t\r\n").unwrap();
        assert_eq!(rows[0].0, "PMID_1_a");
        assert_eq!(rows[0].1["title"], "A \"quoted\" title");
        assert_eq!(rows[0].1["notes"], "");
        assert!(parse("a\tb\n").is_err());
    }
}
