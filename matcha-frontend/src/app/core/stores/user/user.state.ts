import { inject, Injectable } from '@angular/core';
import { Action, createSelector, Selector, State, StateContext } from '@ngxs/store';
import { catchError, tap, throwError } from 'rxjs';
import { ServiceApiStatus } from '../../interfaces/http.interfaces';
import { UserService } from '../../services/userService/user.service';
import { UserOnboardingPostPayload } from '../../services/userService/user.service.types';
import {
  UserFetchMe,
  UserLogout,
  UserOnboardingUpdate,
  UserSetUser,
  UserUpdateProfile,
} from './user.actions';
import { FullUser, UserOnboardingUpdateProp } from './user.state.types';

export interface UserStateModel {
  me: FullUser | undefined;
  loginApiStatus: ServiceApiStatus;
  registerApiStatus: ServiceApiStatus;
  enforce2faApiStatus: ServiceApiStatus;
  updateProfileApiStatus: ServiceApiStatus;
}

@State<UserStateModel>({
  name: 'user',
  defaults: {
    me: undefined,
    loginApiStatus: {
      status: undefined,
    },
    registerApiStatus: {
      status: undefined,
    },
    enforce2faApiStatus: {
      status: undefined,
    },
    updateProfileApiStatus: {
      status: undefined,
    },
  },
})
@Injectable()
export class UserState {
  readonly #userService = inject(UserService);

  @Selector()
  static getState(state: UserStateModel) {
    return state;
  }

  @Selector()
  static getMe(state: UserStateModel) {
    return state.me;
  }

  /**
   * Check if user profile is complete
   */
  static isProfileComplete = createSelector([UserState], (state: UserStateModel) =>
    Boolean(state.me?.location && state.me.pictures.length && state.me.biography),
  );

  @Action(UserSetUser)
  userSetUser(ctx: StateContext<UserStateModel>, { user }: UserSetUser) {
    return ctx.patchState({
      me: user,
    });
  }

  @Action(UserFetchMe)
  userFetchMe(ctx: StateContext<UserStateModel>, {}: UserFetchMe) {
    return this.#userService.fetchMe().pipe<FullUser>(
      tap({
        next: (user) => {
          ctx.patchState({ me: user });
          localStorage.setItem('isLogged', 'true');
        },
      }),
    );
  }

  @Action(UserLogout)
  userLogout(ctx: StateContext<UserStateModel>, {}: UserLogout) {
    return this.#userService.logout().pipe(
      tap(() => {
        ctx.patchState({ me: undefined });
        localStorage.removeItem('isLogged');
      }),
    );
  }

  @Action(UserUpdateProfile)
  userUpdateProfile(ctx: StateContext<UserStateModel>, { payload }: UserUpdateProfile) {
    const stateModel = ctx.getState();
    if (stateModel.updateProfileApiStatus.status === 'loading') return;
    ctx.patchState({
      updateProfileApiStatus: {
        status: 'loading',
      },
    });

    return this.#userService.updateUserProfile(payload).pipe(
      tap((value) => {
        ctx.patchState({
          me: {
            ...(stateModel.me || {}),
            ...value,
          },
          updateProfileApiStatus: {
            status: 'success',
          },
        });
      }),
      catchError((error) => {
        ctx.patchState({
          updateProfileApiStatus: {
            normalizedSarifHttpResponse: {
              status: error.status,
              detail: error.message ?? 'UpdateProfile failed',
            },
            status: 'error',
          },
        });
        return throwError(() => error);
      }),
    );
  }

  @Action(UserOnboardingUpdate)
  userOnboardingUpdate(ctx: StateContext<UserStateModel>, { payload }: UserOnboardingUpdate) {
    const stateModel = ctx.getState();

    return this.#userService.postUserOnboarding(payload satisfies UserOnboardingPostPayload).pipe(
      tap((value) => {
        type onboardingKey = keyof UserOnboardingUpdateProp;

        (Object.entries(payload) as [onboardingKey, unknown][]).forEach(([key, value]) => {
          switch (key) {
            case 'basicInformation': {
              const data = value as UserOnboardingUpdateProp['basicInformation'];
              ctx.patchState({
                me: {
                  ...ctx.getState().me!,
                  ...data,
                },
              });
              break;
            }

            case 'interests': {
              const data = value as UserOnboardingUpdateProp['interests'];
              ctx.patchState({
                me: {
                  ...ctx.getState().me!,
                  interests: data!,
                },
              });
              break;
            }

            case 'pictures': {
              const data = value as UserOnboardingUpdateProp['pictures'];
              ctx.patchState({
                me: {
                  ...ctx.getState().me!,
                  pictures: data!,
                },
              });
              break;
            }

            case 'preferences': {
              const data = value as UserOnboardingUpdateProp['preferences'];
              ctx.patchState({
                me: {
                  ...ctx.getState().me!,
                  sexuality: data?.sexuality!,
                  preferences: {
                    ...ctx.getState().me!.preferences!,
                    distance: data?.distance!,
                    maxAge: data?.maxAge!,
                    minAge: data?.minAge!,
                  },
                },
              });
            }
          }
        });
      }),
      catchError((error) => {
        ctx.patchState({
          updateProfileApiStatus: {
            normalizedSarifHttpResponse: {
              status: error.status,
              detail: error.message ?? 'UpdateProfile failed',
            },
            status: 'error',
          },
        });
        return throwError(() => error);
      }),
    );
  }
}
