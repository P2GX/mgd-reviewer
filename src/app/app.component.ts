import { Component, OnInit, signal } from '@angular/core';
import { getVersion } from '@tauri-apps/api/app';
import { FooterComponent } from 'ng-hpo-uikit';
import { RouterOutlet } from '@angular/router';
import { openUrl } from '@tauri-apps/plugin-opener';
import { isTauri } from '@tauri-apps/api/core';


@Component({
  selector: 'app-root',
  standalone: true,
  templateUrl: './app.component.html',
  styleUrls: ['./app.component.css', '../styles.scss'],
  imports: [
    FooterComponent,
    RouterOutlet,

]
})
export class AppComponent implements OnInit {
  readonly appVersion = signal('');

  async ngOnInit(): Promise<void> {
    if (isTauri()) this.appVersion.set(await getVersion());
  }

  handleHelpNavigation() {
    this.handleExternalNavigation("https://github.com/P2GX/mgd-reviewer");
  }


  private async handleExternalNavigation(url: string): Promise<void> {
    try {
      await openUrl(url);
    } catch (error) {
      console.warn('Tauri environment missing, falling back to standard web navigation.', error);
      window.open(url, '_blank', 'noopener,noreferrer');
    }
  }
}
