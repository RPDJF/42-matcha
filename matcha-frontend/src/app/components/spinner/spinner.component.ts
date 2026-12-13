import { Component } from '@angular/core';
import { I18nPipe } from '../../core/pipes/i18n/i18n.pipe';

@Component({
  selector: 'app-spinner',
  imports: [I18nPipe],
  templateUrl: './spinner.component.html',
})
export class SpinnerComponent {}
