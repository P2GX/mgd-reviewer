import { Component, computed, inject, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';
import { NotificationService } from 'ng-hpo-uikit';
import { CaseViewComponent } from '../case-view/case-view.component';
import { draft, importedFields, isComplete, judgements } from '../curation';
import { Case, CaseCuration, CurationFile, Overview, Status } from '../models';

const COHORTS_KEY = 'mgd-reviewer.cohorts';
const ACMG_KEY = 'mgd-reviewer.acmg';
const TSV_KEY = 'mgd-reviewer.tsv';
const CURATION_KEY = 'mgd-reviewer.curation';
const ORCID_KEY = 'mgd-reviewer.orcid';
const JSON_FILES = [{ name: 'JSON', extensions: ['json'] }];

/** The list of cases, and the curation of one of them at a time. */
@Component({
  selector: 'app-case-list',
  standalone: true,
  imports: [FormsModule, CaseViewComponent],
  templateUrl: './case-list.component.html',
  styleUrl: './case-list.component.scss'
})
export class CaseListComponent implements OnInit {
  private notificationService = inject(NotificationService);

  readonly statuses: (Status | 'all')[] = ['all', 'P/LP', 'to curate', 'not P/LP'];
  readonly cohorts = signal(localStorage.getItem(COHORTS_KEY) ?? '');
  readonly acmg = signal(localStorage.getItem(ACMG_KEY) ?? '');
  readonly overview = signal<Overview>({ cases: [], warnings: [] });
  readonly filter = signal<Status | 'all'>('all');
  readonly search = signal('');
  readonly selectedId = signal('');
  readonly busy = signal(false);
  readonly tsv = signal(localStorage.getItem(TSV_KEY) ?? '');
  readonly curationPath = signal(localStorage.getItem(CURATION_KEY) ?? '');
  readonly curations = signal<Record<string, CaseCuration>>({});
  /** The saved file was read, so writing to it is safe */
  readonly curationReady = signal(false);
  private saving: Promise<unknown> = Promise.resolve();

  readonly shown = computed(() => {
    const words = this.search().trim().toLowerCase().split(/\s+/).filter(Boolean);
    return this.overview().cases.filter(c =>
      (this.filter() === 'all' || c.status === this.filter())
      && words.every(word => this.searchText(c).includes(word)));
  });
  readonly selected = computed(() => this.overview().cases.find(c => c.id === this.selectedId()));
  readonly position = computed(() => this.shown().findIndex(c => c.id === this.selectedId()));
  readonly curated = computed(() =>
    this.overview().cases.filter(c => isComplete(c, this.curations()[c.id])).length);
  readonly current = computed(() => {
    const c = this.selected();
    return c ? draft(c, this.curations()[c.id]) : undefined;
  });

  ngOnInit(): void {
    if (!isTauri()) return;
    if (this.cohorts()) this.reload();
    if (this.curationPath()) this.load('open_curation', this.curationPath());
  }

  complete(c: Case): boolean {
    return isComplete(c, this.curations()[c.id]);
  }

  async chooseTsv(): Promise<void> {
    const path = await open({ filters: [{ name: 'TSV', extensions: ['tsv'] }] });
    if (!path) return;
    this.tsv.set(path);
    localStorage.setItem(TSV_KEY, path);
    if (this.cohorts()) await this.reload();
  }

  async openCuration(): Promise<void> {
    const path = await open({ filters: JSON_FILES });
    if (path) await this.load('open_curation', path);
  }

  async newCuration(): Promise<void> {
    const path = await save({ filters: JSON_FILES, defaultPath: 'case-curation.json' });
    if (path) await this.load('new_curation', path);
  }

  private async load(command: string, path: string): Promise<void> {
    this.curationReady.set(false);
    this.curations.set({});
    this.curationPath.set(path);
    try {
      const file = await invoke<CurationFile>(command, { path });
      this.curations.set(file.cases);
      this.curationReady.set(true);
      localStorage.setItem(CURATION_KEY, path);
    } catch (error: unknown) {
      this.notificationService.showError(String(error));
    }
  }

  /** Every change is written at once, one after the other */
  change(c: Case, change: Partial<CaseCuration>): void {
    if (!this.curationReady()) return;
    const entry: CaseCuration = {
      ...draft(c, this.curations()[c.id]),
      ...change,
      imported: importedFields(c),
      variants: judgements(c),
      variantStatus: c.status,
      curatorOrcid: localStorage.getItem(ORCID_KEY) ?? '',
      date: new Date().toLocaleDateString('sv-SE')
    };
    this.curations.update(all => ({ ...all, [c.id]: entry }));
    const path = this.curationPath();
    this.saving = this.saving
      .then(() => invoke('save_case', { path, id: c.id, entry }))
      .catch(error => this.notificationService.showError(`Not saved: ${error}`));
  }

  step(by: number): void {
    const next = this.shown()[this.position() + by];
    if (next) this.show(next.id);
  }

  nextUncurated(): void {
    const list = this.shown();
    const from = this.position() + 1;
    const next = [...list.slice(from), ...list.slice(0, from)].find(c => !this.complete(c));
    if (next) this.show(next.id);
  }

  show(id: string): void {
    this.selectedId.set(id);
    window.scrollTo({ top: 0 });
  }

  count(status: Status | 'all'): number {
    const cases = this.overview().cases;
    return status === 'all' ? cases.length : cases.filter(c => c.status === status).length;
  }

  genes(c: Case): string {
    return c.diagnoses.map(d => d.genes.join('/')).join(' + ');
  }

  async chooseCohorts(): Promise<void> {
    const path = await open({ directory: true, title: 'Folder with the cohort files' });
    if (!path) return;
    this.cohorts.set(path);
    localStorage.setItem(COHORTS_KEY, path);
    await this.reload();
  }

  async chooseAcmg(): Promise<void> {
    const path = await open({ filters: [{ name: 'ACMG Curator file', extensions: ['json'] }] });
    if (!path) return;
    this.acmg.set(path);
    localStorage.setItem(ACMG_KEY, path);
    if (this.cohorts()) await this.reload();
  }

  /** Reads all files again, to pick up new data */
  async reload(): Promise<void> {
    this.busy.set(true);
    try {
      this.overview.set(await invoke<Overview>('load_cases',
        { cohorts: this.cohorts(), acmg: this.acmg() || null, tsv: this.tsv() || null }));
    } catch (error: unknown) {
      this.notificationService.showError(String(error));
    } finally {
      this.busy.set(false);
    }
  }

  private searchText(c: Case): string {
    return [c.id, c.pmid, c.title, ...c.diagnoses.flatMap(d => [d.diseaseId, d.diseaseLabel, ...d.genes])]
      .join(' ').toLowerCase();
  }
}
