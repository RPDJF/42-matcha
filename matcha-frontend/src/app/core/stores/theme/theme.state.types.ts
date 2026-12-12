export type ThemeMode = 'light' | 'dark';

export interface ThemeStateModel {
  theme: ThemeMode;
}

export interface ThemeUpdatePayload {
  theme: ThemeMode;
  skipStorage?: boolean;
}
