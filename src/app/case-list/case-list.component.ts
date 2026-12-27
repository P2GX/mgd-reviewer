import { Component, computed, inject, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { openUrl } from '@tauri-apps/plugin-opener';
import { NotificationService } from 'ng-hpo-uikit';
import { Case, Overview, Status } from '../models';

const COHORTS_KEY = 'mgd-reviewer.cohorts';
const ACMG_KEY = 'mgd-reviewer.acmg';

/** The cases with the state of their variants; read only. */
@Component({
  selector: 'app-case-list',
  standalone: true,
  imports: [FormsModule],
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

  readonly shown = computed(() => {
    const words = this.search().trim().toLowerCase().split(/\s+/).filter(Boolean);
    return this.overview().cases.filter(c =>
      (this.filter() === 'all' || c.status === this.filter())
      && words.every(word => this.searchText(c).includes(word)));
  });
  readonly selected = computed(() => this.overview().cases.find(c => c.id === this.selectedId()));

  ngOnInit(): void {
    if (isTauri() && this.cohorts()) this.reload();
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
        { cohorts: this.cohorts(), acmg: this.acmg() || null }));
    } catch (error: unknown) {
      this.notificationService.showError(String(error));
    } finally {
      this.busy.set(false);
    }
  }

  openPaper(pmid: string): void {
    if (/^\d+$/.test(pmid)) openUrl(`https://pubmed.ncbi.nlm.nih.gov/${pmid}/`);
  }

  private searchText(c: Case): string {
    return [c.id, c.pmid, c.title, ...c.diagnoses.flatMap(d => [d.diseaseId, d.diseaseLabel, ...d.genes])]
      .join(' ').toLowerCase();
  }
}
