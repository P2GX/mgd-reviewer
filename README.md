# mgd-reviewer

Desktop app (Tauri v2 and Angular) for reviewing cases with multiple genetic
diagnoses.

The cases are read from a folder of phenopacket cohort files, and the
classification of their variants from the file saved by
[acmg-curator](https://github.com/P2GX/acmg-curator). Both are never changed. Press
**Reload** after adding or changing data. Further columns about each case are
read from an optional TSV file with a `case_id` column.

For each case you record whether the HPO terms match each diagnosis, whether
family structure and segregation fit, and your review notes. These answers are
saved as you type, in a JSON file of your choice, together with the imported
fields and the variant classifications at that time.

A diagnosis counts as P/LP when enough alleles of its gene are classified as
pathogenic or likely pathogenic for that disease: two for autosomal recessive
inheritance, otherwise one.

```bash
npm install
npm run tauri dev
```
