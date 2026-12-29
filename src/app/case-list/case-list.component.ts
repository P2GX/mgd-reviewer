import { Component, computed, inject, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { dirname, join } from '@tauri-apps/api/path';
import { open, save } from '@tauri-apps/plugin-dialog';
import { NotificationService } from 'ng-hpo-uikit';
import { CaseViewComponent } from '../case-view/case-view.component';
import { draft, importedFields, isComplete, judgements } from '../curation';
import { Case, CaseCuration, CurationFile, Overview, Settings, Status } from '../models';

/** Where the locations were kept before there was a settings file */
const OLD_KEYS: Settings = {
  cohorts: 'mgd-reviewer.cohorts',
  acmg: 'mgd-reviewer.acmg',
  tsv: 'mgd-reviewer.tsv',
  curation: 'mgd-reviewer.curation'
};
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
  readonly cohorts = signal('');
  readonly acmg = signal('');
  readonly overview = signal<Overview>({ cases: [], warnings: [] });
  readonly filter = signal<Status | 'all'>('all');
  readonly search = signal('');
  readonly selectedId = signal('');
  readonly busy = signal(false);
  readonly tsv = signal('');
  /** The curation file last opened successfully */
  readonly curationPath = signal('');
  /** Which of the chosen locations are not there */
  readonly missing = signal<(keyof Settings)[]>([]);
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

  async ngOnInit(): Promise<void> {
    if (!isTauri()) return;
    await this.restore();
    const missing = this.missing();
    // without one of its input files, the cases would be shown incompletely
    if (this.cohorts() && !missing.some(name => name !== 'curation')) this.reload();
    // a missing curation file would be opened as an empty one
    if (this.curationPath() && !missing.includes('curation')) {
      this.load('open_curation', this.curationPath());
    }
  }

  /** The locations used last time */
  private async restore(): Promise<void> {
    try {
      const stored = await invoke<Settings | null>('load_settings');
      const settings = stored ?? this.oldSettings();
      this.cohorts.set(settings.cohorts);
      this.acmg.set(settings.acmg);
      this.tsv.set(settings.tsv);
      this.curationPath.set(settings.curation);
      if (!stored) await this.saveSettings();
      await this.checkPaths();
    } catch (error: unknown) {
      this.notificationService.showError(String(error));
    }
  }

  private oldSettings(): Settings {
    const read = (key: string): string => localStorage.getItem(key) ?? '';
    return {
      cohorts: read(OLD_KEYS.cohorts),
      acmg: read(OLD_KEYS.acmg),
      tsv: read(OLD_KEYS.tsv),
      curation: read(OLD_KEYS.curation)
    };
  }

  private settings(): Settings {
    return { cohorts: this.cohorts(), acmg: this.acmg(), tsv: this.tsv(), curation: this.curationPath() };
  }

  private async saveSettings(): Promise<void> {
    try {
      await invoke('save_settings', { settings: this.settings() });
      await this.checkPaths();
    } catch (error: unknown) {
      this.notificationService.showError(String(error));
    }
  }

  private async checkPaths(): Promise<void> {
    this.missing.set(await invoke<(keyof Settings)[]>('missing_paths', { settings: this.settings() }));
  }

  complete(c: Case): boolean {
    return isComplete(c, this.curations()[c.id]);
  }

  async chooseTsv(): Promise<void> {
    const path = await open({ filters: [{ name: 'TSV', extensions: ['tsv'] }], defaultPath: this.tsv() || undefined });
    if (!path) return;
    this.tsv.set(path);
    await this.saveSettings();
    if (this.cohorts()) await this.reload();
  }

  async openCuration(): Promise<void> {
    const path = await open({ filters: JSON_FILES, defaultPath: this.curationPath() || undefined });
    if (path) await this.load('open_curation', path);
  }

  async newCuration(): Promise<void> {
    // next to the last curation file, but not proposing to replace it
    const last = this.curationPath();
    const defaultPath = last ? await join(await dirname(last), 'case-curation.json') : 'case-curation.json';
    const path = await save({ filters: JSON_FILES, defaultPath });
    if (path) await this.load('new_curation', path);
  }

  private async load(command: string, path: string): Promise<void> {
    this.curationReady.set(false);
    this.curations.set({});
    try {
      const file = await invoke<CurationFile>(command, { path });
      this.curations.set(file.cases);
      this.curationPath.set(path);
      this.curationReady.set(true);
      await this.saveSettings();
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
    const path = await open(
      { directory: true, title: 'Folder with the cohort files', defaultPath: this.cohorts() || undefined });
    if (!path) return;
    this.cohorts.set(path);
    await this.saveSettings();
    await this.reload();
  }

  async chooseAcmg(): Promise<void> {
    const path = await open(
      { filters: [{ name: 'ACMG Curator file', extensions: ['json'] }], defaultPath: this.acmg() || undefined });
    if (!path) return;
    this.acmg.set(path);
    await this.saveSettings();
    if (this.cohorts()) await this.reload();
  }

  /** Reads all files again, to pick up new data */
  async reload(): Promise<void> {
    this.busy.set(true);
    try {
      await this.checkPaths();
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
