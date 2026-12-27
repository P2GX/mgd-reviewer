import { Component, inject, signal } from '@angular/core';
import { MatDialog } from '@angular/material/dialog';
import { openUrl } from '@tauri-apps/plugin-opener';
import { OrcidDialogComponent } from 'ng-hpo-uikit';
import { CaseListComponent } from '../case-list/case-list.component';

const ORCID_KEY = 'mgd-reviewer.orcid';

@Component({
  selector: 'app-home',
  standalone: true,
  imports: [CaseListComponent],
  templateUrl: './home.component.html',
  styleUrl: './home.component.scss'
})
export class HomeComponent {
  private dialog = inject(MatDialog);
  readonly orcid = signal(localStorage.getItem(ORCID_KEY) ?? '');

  setOrcid(): void {
    const dialogRef = this.dialog.open(OrcidDialogComponent, {
      width: '500px',
      disableClose: true,
      data: { currentOrcid: this.orcid() }
    });
    dialogRef.componentInstance.externalLinkClicked.subscribe((url: string) => openUrl(url));
    dialogRef.afterClosed().subscribe((result: string | undefined) => {
      if (!result) return;
      this.orcid.set(result);
      localStorage.setItem(ORCID_KEY, result);
    });
  }
}
