# mgd-reviewer

Desktop app (Tauri v2 and Angular) for reviewing cases with multiple genetic
diagnoses.

The cases are read from a folder of phenopacket cohort files, and the
classification of their variants from the file saved by
[acmg-curator](https://github.com/P2GX/acmg-curator). Both are read only. Press
**Reload** after adding or changing data.

A diagnosis counts as P/LP when enough alleles of its gene are classified as
pathogenic or likely pathogenic for that disease: two for autosomal recessive
inheritance, otherwise one.

```bash
npm install
npm run tauri dev
```
