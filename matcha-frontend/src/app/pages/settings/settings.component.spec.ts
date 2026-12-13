import { provideHttpClientTesting, HttpTestingController } from '@angular/common/http/testing';
import { ComponentFixture, TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { provideStore } from '@ngxs/store';
import french from '../../../assets/i18n/french.json';

import { I18nState } from '../../core/stores/i18n/i18n.state';
import { ThemeState } from '../../core/stores/theme/theme.state';
import { SettingsComponent } from './settings.component';

describe('SettingsComponent', () => {
  let component: SettingsComponent;
  let fixture: ComponentFixture<SettingsComponent>;
  let httpMock: HttpTestingController;

  beforeEach(async () => {
    localStorage.setItem('darkTheme', 'light');

    await TestBed.configureTestingModule({
      imports: [SettingsComponent],
      providers: [
        provideStore([I18nState, ThemeState]),
        provideRouter([]),
        provideHttpClientTesting(),
      ],
    }).compileComponents();

    fixture = TestBed.createComponent(SettingsComponent);
    component = fixture.componentInstance;
    httpMock = TestBed.inject(HttpTestingController);
    fixture.detectChanges();
    await fixture.whenStable();
  });

  afterEach(() => {
    httpMock.verify();
    localStorage.removeItem('darkTheme');
    localStorage.removeItem('lang');
  });

  it('should create', () => {
    expect(component).toBeTruthy();
  });

  it('should apply and persist the selected language', async () => {
    const select: HTMLSelectElement =
      fixture.nativeElement.querySelector('#language-select select');

    expect(select.value).toBe('en');

    select.value = 'fr';
    select.dispatchEvent(new Event('change'));

    httpMock.expectOne('assets/i18n/french.json').flush(french);
    await fixture.whenStable();
    fixture.detectChanges();

    expect(component.currentLang()).toBe('fr');
    expect(select.value).toBe('fr');
    expect(localStorage.getItem('lang')).toBe('fr');
    expect(fixture.nativeElement.textContent).toContain('Gérez votre compte et préférences');
  });

  it('should apply and persist the selected theme', () => {
    const themeSwitch: HTMLButtonElement =
      fixture.nativeElement.querySelector('app-paper-switch button');

    themeSwitch.click();

    expect(component.isDarkTheme()).toBe(true);
    expect(document.documentElement.classList.contains('dark')).toBe(true);
    expect(localStorage.getItem('darkTheme')).toBe('dark');
  });
});
