import { Component, inject } from '@angular/core';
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
import { ThemeUpdate } from '../../core/stores/theme/theme.actions';
import { ThemeState } from '../../core/stores/theme/theme.state';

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
export class SettingsComponent {
  readonly #store = inject(Store);

  readonly currentLang = this.#store.selectSignal(I18nState.getLang);
  readonly isDarkTheme = this.#store.selectSignal(ThemeState.isDark);
  readonly languages: PaperDropdownOption[] = (Object.keys(SUPPORTED_LANGUAGES) as LangCode[])
    .map((code) => ({
      value: code,
      label: languageNames.of(code) ?? code,
    }))
    .sort((codeA, codeB) => codeA.label.localeCompare(codeB.label));

  onDarkThemeSwitchChange(event: CustomEvent<boolean>) {
    this.#store.dispatch(
      new ThemeUpdate({
        theme: event.detail ? 'dark' : 'light',
      }),
    );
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
