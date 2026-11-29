import { UserUpdateProfileProp } from '../../services/userService/user.service.types';
import { FullUser, UserOnboardingUpdateProp } from './user.state.types';

export class UserSetUser {
  static readonly type = '[User] SetUser';
  constructor(readonly user: FullUser) {}
}

export class UserFetchMe {
  static readonly type = '[User] FetchMe';
  constructor() {}
}

export class UserLogout {
  static readonly type = '[User] Logout';
  constructor() {}
}

export class UserUpdateProfile {
  static readonly type = '[User] UpdateProfile';
  constructor(readonly payload: UserUpdateProfileProp) {}
}

export class UserOnboardingUpdate {
  static readonly type = '[User] OnboardingUpdate';
  constructor(readonly payload: UserOnboardingUpdateProp) {}
}
