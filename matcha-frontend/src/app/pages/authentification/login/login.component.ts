import { HttpErrorResponse } from '@angular/common/http';
import { Component, inject, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { FormControl, FormGroup, ReactiveFormsModule, Validators } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';
import { Store } from '@ngxs/store';
import { finalize } from 'rxjs';
import { IconComponent } from '../../../components/icon/icon.component';
import { I18nPipe } from '../../../core/pipes/i18n/i18n.pipe';
import { AuthServiceLoginProp } from '../../../core/services/authService/auth.service.types';
import { AuthLogin } from '../../../core/stores/auth/auth.actions';
import { ButtonPrimaryDirective } from '../../../directives/buttons/button-primary.directive';
import { ButtonSecondaryDirective } from '../../../directives/buttons/button-secondary.directive';
import { appFormPrimary } from '../../../directives/forms/form-primary.directive';
import { InputPrimaryDirective } from '../../../directives/inputs/input-primary.directive';
import { MarkupReplacerDirective } from '../../../directives/markupReplacer/markupReplacer.directive';
import { MarkupReplacerTemplate } from '../../../directives/markupReplacer/markupReplacerTemplate.directive';
import { handleBackendValidators } from '../../../helpers/validators/validators.helper';

@Component({
  selector: 'app-login',
  imports: [
    I18nPipe,
    ButtonPrimaryDirective,
    ButtonSecondaryDirective,
    InputPrimaryDirective,
    MarkupReplacerDirective,
    MarkupReplacerTemplate,
    RouterLink,
    ReactiveFormsModule,
    appFormPrimary,
    IconComponent,
  ],
  templateUrl: './login.component.html',
  standalone: true,
})
export class LoginComponent {
  readonly #store = inject(Store);
  readonly #router = inject(Router);

  readonly isLoading = signal(false);
  readonly hasInvalidCredentials = signal(false);

  readonly authForm = new FormGroup({
    emailAddress: new FormControl('', [Validators.required, Validators.email]),
    password: new FormControl('', [Validators.required]),
  });

  get loginPayload(): AuthServiceLoginProp | undefined {
    if (!this.authForm.valid) return undefined;

    return {
      emailAddress: this.authForm.value.emailAddress!,
      password: this.authForm.value.password!,
    };
  }

  constructor() {
    this.authForm.valueChanges
      .pipe(takeUntilDestroyed())
      .subscribe(() => this.hasInvalidCredentials.set(false));
  }

  onSubmit(event: Event) {
    event.preventDefault();
    if (this.authForm.valid) {
      this.hasInvalidCredentials.set(false);
      this.isLoading.set(true);
      this.#store
        .dispatch(new AuthLogin(this.loginPayload as AuthServiceLoginProp))
        .pipe(finalize(() => this.isLoading.set(false)))
        .subscribe({
          next: () => this.#router.navigate(['validate']),
          error: (error: unknown) => {
            if (!(error instanceof HttpErrorResponse)) {
              // TODO: implement notification service for unexpected errors
              return;
            }

            handleBackendValidators(this.authForm, error);
            if (error.status === 401) {
              this.hasInvalidCredentials.set(true);
              return;
            }

            // TODO: implement notification service for login errors
          },
        });
    }
  }
}
