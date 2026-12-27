import { Component } from '@angular/core';
import { CaseListComponent } from '../case-list/case-list.component';

@Component({
  selector: 'app-home',
  standalone: true,
  imports: [CaseListComponent],
  templateUrl: './home.component.html',
  styleUrl: './home.component.scss'
})
export class HomeComponent {}
