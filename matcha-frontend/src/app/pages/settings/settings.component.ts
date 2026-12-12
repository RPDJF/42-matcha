import { Component, OnInit, signal } from '@angular/core';
import { LayoutHeaderComponent } from '../../components/layout/layout-header/layout-header.component';
import { PaperComponent } from '../../components/paper/paper.component';
import { PaperButtonComponent } from '../../components/paper/views/paper-button/paper-button.component';
import { PaperSwitchComponent } from '../../components/paper/views/paper-switch/paper-switch.component';
import { I18nPipe } from '../../core/pipes/i18n/i18n.pipe';

@Component({
  selector: 'app-settings',
  imports: [
    LayoutHeaderComponent,
    I18nPipe,
    PaperComponent,
    PaperButtonComponent,
    PaperSwitchComponent,
  ],
  templateUrl: './settings.component.html',
  host: {
    class: 'h-full',
  },
})
export class SettingsComponent implements OnInit {
  readonly hasDarkTheme = signal<boolean | undefined>(undefined);

  ngOnInit(): void {
    const localStorageTheme = localStorage.getItem('darkTheme');
    if (localStorageTheme) {
      this.hasDarkTheme.set(localStorageTheme === 'dark' ? true : false);
      return;
    }

    if (window.matchMedia('(prefers-color-scheme: dark)').matches) {
      this.hasDarkTheme.set(true);
    }
  }

  onDarkThemeSwitchChange(event: CustomEvent<boolean>) {
    // TODO: correctly implement dark mode with store
    localStorage.setItem('darkTheme', event.detail ? 'dark' : 'light');
  }
}
