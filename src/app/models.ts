/** Matches src-tauri/src/cases.rs */
export type Status = 'P/LP' | 'to curate' | 'not P/LP';

export interface Variant {
  gene: string;
  label: string;
  alleles: number;
  assessment: string;
  finished: boolean;
  rejection: string;
}

export interface Diagnosis {
  diseaseId: string;
  diseaseLabel: string;
  inheritance: string[];
  genes: string[];
  variants: Variant[];
  needed: number;
  supporting: number;
  status: Status;
}

export interface Case {
  id: string;
  pmid: string;
  title: string;
  individual: string;
  sex: string;
  age: string;
  file: string;
  diagnoses: Diagnosis[];
  otherVariants: Variant[];
  phenotypes: { id: string; label: string }[];
  excluded: { id: string; label: string }[];
  status: Status;
  imported: Record<string, string>;
}

export interface Overview {
  cases: Case[];
  warnings: string[];
}

/** Matches src-tauri/src/curation.rs */
export type Answer = 'Yes' | 'No' | 'Insufficient information';

export interface VariantJudgement {
  diseaseId: string;
  diseaseLabel: string;
  gene: string;
  variant: string;
  alleles: number;
  assessment: string;
}

export interface CaseCuration {
  imported: Record<string, string>;
  clinicalMatch: Record<string, Answer>;
  clinicalComment: string;
  cosegregation?: Answer;
  cosegregationComment: string;
  paperDecision: string;
  notes: string;
  variants: VariantJudgement[];
  variantStatus: string;
  curatorOrcid: string;
  date: string;
}

/** Matches src-tauri/src/settings.rs */
export interface Settings {
  cohorts: string;
  acmg: string;
  tsv: string;
  curation: string;
}

export interface CurationFile {
  schemaVersion: string;
  cases: Record<string, CaseCuration>;
}
