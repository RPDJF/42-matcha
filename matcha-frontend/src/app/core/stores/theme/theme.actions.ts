import { ThemeUpdatePayload } from './theme.state.types';

export class ThemeUpdate {
  static readonly type = '[Theme] Update';
  constructor(readonly payload: ThemeUpdatePayload) {}
}
