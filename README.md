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

## Installation

Download the installer for your system from the
[latest release](https://github.com/P2GX/mgd-reviewer/releases/latest):
`.dmg` for macOS (Apple silicon), `.exe` for Windows, `.deb` or `.rpm` for Linux.

The installers are not signed with a developer certificate, so your system warns
you the first time.

- **macOS:** open the app once, then go to System Settings → Privacy & Security
  and choose **Open Anyway**. If macOS says the app is damaged, run
  `xattr -cr /Applications/mgd-reviewer.app` in a terminal.
- **Windows:** in the SmartScreen window, choose **More info** → **Run anyway**.

## Development

```bash
npm install
npm run tauri dev
```

## Releasing

With everything committed:

```bash
npm version patch
git push --follow-tags
```

This raises the version number and pushes a tag. GitHub Actions then builds the
installers and attaches them to a draft release, which you publish on the
releases page.
