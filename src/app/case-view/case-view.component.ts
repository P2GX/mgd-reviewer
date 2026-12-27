import { Component, computed, input, output } from '@angular/core';
import { openUrl } from '@tauri-apps/plugin-opener';
import { variantsChanged } from '../curation';
import { Answer, Case, CaseCuration } from '../models';

/** One case with everything needed to answer the questions about it. */
@Component({
  selector: 'app-case-view',
  standalone: true,
  templateUrl: './case-view.component.html',
  styleUrl: './case-view.component.scss'
})
export class CaseViewComponent {
  readonly case = input.required<Case>();
  readonly curation = input.required<CaseCuration>();
  /** False until a curation file is chosen, since answers would be lost */
  readonly editable = input.required<boolean>();
  readonly changed = output<Partial<CaseCuration>>();
  readonly newFile = output<void>();
  readonly openFile = output<void>();

  readonly answers: Answer[] = ['Yes', 'No', 'Insufficient information'];
  readonly variantsChanged = computed(() =>
    this.curation().date !== '' && variantsChanged(this.case(), this.curation()));

  /** The listed choices, plus whatever an imported file has in addition */
  choices(known: string[], current: string): string[] {
    return current && !known.includes(current) ? [...known, current] : known;
  }

  answerClinical(diseaseId: string, answer: Answer): void {
    this.changed.emit({ clinicalMatch: { ...this.curation().clinicalMatch, [diseaseId]: answer } });
  }

  openPaper(): void {
    const pmid = this.case().pmid;
    if (/^\d+$/.test(pmid)) openUrl(`https://pubmed.ncbi.nlm.nih.gov/${pmid}/`);
  }

  openOmim(diseaseId: string): void {
    const match = /^OMIM:(\d+)$/.exec(diseaseId);
    if (match) openUrl(`https://omim.org/entry/${match[1]}`);
  }
}
