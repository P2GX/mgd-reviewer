/** Pure functions on a case and the curator's answers. */
import type { Case, CaseCuration, VariantJudgement } from './models';

export function judgements(c: Case): VariantJudgement[] {
  return c.diagnoses.flatMap(d => d.variants.map(v => ({
    diseaseId: d.diseaseId, diseaseLabel: d.diseaseLabel, gene: v.gene, variant: v.label,
    alleles: v.alleles,
    assessment: v.rejection ? `rejected: ${v.rejection}` : v.assessment
  })));
}

/** Columns the curator edits, by their names in cases.tsv */
const EDITABLE = ['paper_decision', 'pedigree_description', 'notes', 'decision_check'];

/** The bibliographic columns; the phenopacket fills in if there is no TSV row */
export function importedFields(c: Case): Record<string, string> {
  const fromCohort: Record<string, string> = {
    case_id: c.id, pmid: c.pmid, title: c.title, sex: c.sex, age: c.age,
    n_diagnoses: String(c.diagnoses.length),
    diagnoses: c.diagnoses.map(d => `${d.diseaseId} ${d.diseaseLabel}`).join('; ')
  };
  const fromTsv = Object.fromEntries(Object.entries(c.imported).filter(([key]) => !EDITABLE.includes(key)));
  return { ...fromCohort, ...fromTsv };
}

/** What the form shows: the stored answers, otherwise what the TSV file says */
export function draft(c: Case, stored: CaseCuration | undefined): CaseCuration {
  if (stored) return stored;
  return {
    imported: importedFields(c),
    clinicalMatch: {},
    clinicalComment: '',
    cosegregationComment: '',
    paperDecision: c.imported['paper_decision'] ?? '',
    pedigreeDescription: c.imported['pedigree_description'] ?? '',
    notes: c.imported['notes'] ?? '',
    decisionCheck: c.imported['decision_check'] ?? '',
    variants: [],
    variantStatus: '',
    curatorOrcid: '',
    date: ''
  };
}

/** Both questions answered, the clinical one for every diagnosis */
export function isComplete(c: Case, curation: CaseCuration | undefined): boolean {
  return !!curation?.cosegregation && c.diagnoses.every(d => !!curation.clinicalMatch[d.diseaseId]);
}

/** Whether variants or their classification differ from when the case was curated */
export function variantsChanged(c: Case, curation: CaseCuration | undefined): boolean {
  if (!curation) return false;
  const text = (list: VariantJudgement[]) =>
    list.map(v => [v.diseaseId, v.gene, v.variant, v.alleles, v.assessment].join('|')).sort().join('\n');
  return text(curation.variants) !== text(judgements(c));
}
