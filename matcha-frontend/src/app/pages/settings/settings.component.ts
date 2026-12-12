import { Component, OnInit, inject, signal } from '@angular/core';
import { Store } from '@ngxs/store';
import { LayoutHeaderComponent } from '../../components/layout/layout-header/layout-header.component';
import { PaperComponent } from '../../components/paper/paper.component';
import { PaperButtonComponent } from '../../components/paper/views/paper-button/paper-button.component';
import {
  PaperDropdownComponent,
  PaperDropdownOption,
} from '../../components/paper/views/paper-dropdown/paper-dropdown.component';
import { PaperSwitchComponent } from '../../components/paper/views/paper-switch/paper-switch.component';
import { I18nPipe } from '../../core/pipes/i18n/i18n.pipe';
import { I18nUpdateLang } from '../../core/stores/i18n/i18n.actions';
import { I18nState } from '../../core/stores/i18n/i18n.state';
import { LangCode, SUPPORTED_LANGUAGES } from '../../core/stores/i18n/i18n.state.types';

const languageNames = new Intl.DisplayNames(['en'], { type: 'language' });

@Component({
  selector: 'app-settings',
  imports: [
    LayoutHeaderComponent,
    I18nPipe,
    PaperComponent,
    PaperDropdownComponent,
    PaperButtonComponent,
    PaperSwitchComponent,
  ],
  templateUrl: './settings.component.html',
  host: {
    class: 'h-full',
  },
})
export class SettingsComponent implements OnInit {
  readonly #store = inject(Store);

  readonly hasDarkTheme = signal<boolean | undefined>(undefined);
  readonly currentLang = this.#store.selectSignal(I18nState.getLang);
  readonly languages: PaperDropdownOption[] = (Object.keys(SUPPORTED_LANGUAGES) as LangCode[])
    .map((code) => ({
      value: code,
      label: languageNames.of(code) ?? code,
    }))
    .sort((codeA, codeB) => codeA.label.localeCompare(codeB.label));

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

  onLanguageChange(event: CustomEvent<string>): void {
    const langCode = event.detail;

    if (!Object.hasOwn(SUPPORTED_LANGUAGES, langCode)) {
      console.error(`Unsupported language selected: ${langCode}`);
      return;
    }

    this.#store.dispatch(
      new I18nUpdateLang({
        langCode: langCode as LangCode,
      }),
    );
  }
}
