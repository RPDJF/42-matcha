import { TestBed } from '@angular/core/testing';
import { provideStore, Store } from '@ngxs/store';
import { ThemeUpdate } from './theme.actions';
import { ThemeState } from './theme.state';

describe('Theme store', () => {
  let store: Store;

  beforeEach(() => {
    localStorage.removeItem('darkTheme');
    document.documentElement.classList.remove('dark');
    document.documentElement.classList.remove('scheme-dark');

    TestBed.configureTestingModule({
      providers: [provideStore([ThemeState])],
    });

    store = TestBed.inject(Store);
  });

  afterEach(() => {
    localStorage.removeItem('darkTheme');
    document.documentElement.classList.remove('dark');
    document.documentElement.classList.remove('scheme-dark');
  });

  it('should apply and persist dark mode', () => {
    store.dispatch(new ThemeUpdate({ theme: 'dark' }));

    expect(store.selectSnapshot(ThemeState.isDark)).toBe(true);
    expect(document.documentElement.classList.contains('dark')).toBe(true);
    expect(document.documentElement.classList.contains('scheme-dark')).toBe(true);
    expect(localStorage.getItem('darkTheme')).toBe('dark');
  });

  it('should apply light mode without persisting when requested', () => {
    store.dispatch(new ThemeUpdate({ theme: 'dark' }));
    store.dispatch(new ThemeUpdate({ theme: 'light', skipStorage: true }));

    expect(store.selectSnapshot(ThemeState.isDark)).toBe(false);
    expect(document.documentElement.classList.contains('dark')).toBe(false);
    expect(document.documentElement.classList.contains('scheme-dark')).toBe(false);
    expect(localStorage.getItem('darkTheme')).toBe('dark');
  });
});
