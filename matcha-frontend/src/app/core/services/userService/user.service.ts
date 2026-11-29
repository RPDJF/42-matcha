import { HttpClient, HttpHeaders } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { Store } from '@ngxs/store';
import { catchError, Observable, of } from 'rxjs';
import { environment } from '../../../../../environments/environment';
import { UserFetchMe } from '../../stores/user/user.actions';
import { FullUser } from '../../stores/user/user.state.types';
import { HydratableService } from '../hydratableService/hydratableService';
import {
  UserOnboardingPostPayload,
  UserOnboardingResponse,
  UserUpdateProfileProp,
} from './user.service.types';

@Injectable({
  providedIn: 'root',
})
export class UserService extends HydratableService {
  readonly #httpClient = inject(HttpClient);
  readonly #store = inject(Store);

  hydrateService(): Observable<void> {
    if (localStorage.getItem('isLogged')) {
      return this.#store.dispatch(new UserFetchMe());
    } else {
      return of(undefined);
    }
  }

  getClientId() {
    let clientId: string | null;

    if ((clientId = localStorage.getItem('clientId'))) return clientId;
    clientId = crypto.randomUUID();
    localStorage.setItem('clientId', clientId);
    return clientId;
  }

  fetchMe() {
    return this.#httpClient.get<FullUser>(`${environment.CORE_ENDPOINT}/users/me`);
  }

  fetchUser(userUuid: FullUser['userUUID']) {
    return this.#httpClient.get<FullUser>(
      `${environment.CORE_ENDPOINT}/users/${userUuid.toString()}`,
    );
  }

  logout() {
    return this.#httpClient
      .get<undefined>(`${environment.CORE_ENDPOINT}/users/logout`)
      .pipe(catchError(() => of(undefined)));
  }

  updateUserProfile({ emailAddress, password }: UserUpdateProfileProp) {
    const formData = new FormData();

    if (emailAddress) formData.set('EmailAddress', emailAddress);
    if (password) formData.set('Password', password);

    return this.#httpClient.put<FullUser>(`${environment.CORE_ENDPOINT}/users/update`, formData, {
      headers: new HttpHeaders({
        enctype: 'multipart/form-data',
      }),
    });
  }

  fetchUserOnboarding(): Observable<UserOnboardingResponse> {
    return this.#httpClient.get<UserOnboardingResponse>(
      `${environment.CORE_ENDPOINT}/v1/users/onboarding`,
    );
  }

  postUserOnboarding(prop: UserOnboardingPostPayload): Observable<void> {
    return this.#httpClient.post<void>(`${environment.CORE_ENDPOINT}/v1/users/onboarding`, prop);
  }
}
