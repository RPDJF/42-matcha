import { DOCUMENT } from '@angular/common';
import { inject, Injectable } from '@angular/core';
import { Action, Selector, State, StateContext } from '@ngxs/store';
import { ThemeUpdate } from './theme.actions';
import { ThemeMode, ThemeStateModel } from './theme.state.types';

@State<ThemeStateModel>({
  name: 'theme',
  defaults: {
    theme: 'light',
  },
})
@Injectable()
export class ThemeState {
  readonly #document = inject(DOCUMENT);

  @Selector()
  static getState(state: ThemeStateModel) {
    return state;
  }

  @Selector()
  static getTheme(state: ThemeStateModel) {
    return state.theme;
  }

  @Selector()
  static isDark(state: ThemeStateModel) {
    return state.theme === 'dark';
  }

  @Action(ThemeUpdate)
  updateTheme(ctx: StateContext<ThemeStateModel>, { payload }: ThemeUpdate) {
    ctx.patchState({ theme: payload.theme });
    this.#applyTheme(payload.theme);

    if (!payload.skipStorage) {
      localStorage.setItem('darkTheme', payload.theme);
    }
  }

  #applyTheme(theme: ThemeMode): void {
    const isDark = theme === 'dark';
    this.#document.documentElement.classList.toggle('dark', isDark);
    this.#document.documentElement.classList.toggle('scheme-dark', isDark);
  }
}
