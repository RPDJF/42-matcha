import { HttpClient } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { environment } from '../../../../../environments/environment';
import { UserService } from '../userService/user.service';
import {
  AuthServiceEnforce2faProp,
  AuthServiceEnforce2faApiPayload as AuthServiceValidateApiPayload,
  AuthServiceLoginProp,
  AuthServiceOauth2LoginUrlResponse,
  AuthServiceRegisterProp,
  AuthServiceValidateApiResponse,
} from './auth.service.types';

@Injectable({
  providedIn: 'root',
})
export class AuthService {
  readonly #userService = inject(UserService);
  readonly #httpClient = inject(HttpClient);

  constructor() {}

  postAuthLogin(prop: AuthServiceLoginProp) {
    return this.#httpClient.post<void>(`${environment.CORE_ENDPOINT}/v1/auth/login`, prop);
  }

  postAuthValidate({ code }: AuthServiceEnforce2faProp) {
    const authValidateBody: AuthServiceValidateApiPayload = {
      otpCode: code,
    };

    return this.#httpClient.post<AuthServiceValidateApiResponse>(
      `${environment.CORE_ENDPOINT}/v1/auth/validate`,
      authValidateBody,
    );
  }

  postAuthRegister(props: AuthServiceRegisterProp) {
    return this.#httpClient.post<void>(`${environment.CORE_ENDPOINT}/v1/auth/register`, props);
  }

  // TODO: implement oauth2 login once backend is ready
  fetchOauth2LoginUrl() {
    return this.#httpClient.get<AuthServiceOauth2LoginUrlResponse>(
      `${environment.CORE_ENDPOINT}/oauth2/login?client_id=${this.#userService.getClientId()}`,
    );
  }
}
