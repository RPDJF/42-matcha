import { Injectable, inject } from '@angular/core';
import { Store } from '@ngxs/store';
import { Observable, of } from 'rxjs';
import { ThemeUpdate } from '../../stores/theme/theme.actions';
import { ThemeMode } from '../../stores/theme/theme.state.types';
import { HydratableService } from '../hydratableService/hydratableService';

@Injectable({
  providedIn: 'root',
})
export class ThemeService extends HydratableService {
  readonly #store = inject(Store);

  hydrateService(): Observable<void> {
    const storedTheme = localStorage.getItem('darkTheme');
    const theme: ThemeMode =
      storedTheme === 'light' || storedTheme === 'dark'
        ? storedTheme
        : window.matchMedia('(prefers-color-scheme: dark)').matches
          ? 'dark'
          : 'light';

    this.#store.dispatch(
      new ThemeUpdate({
        theme,
        skipStorage: true,
      }),
    );

    return of(undefined);
  }
}
