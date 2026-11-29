import { BaseUser } from '../../stores/user/user.state.types';
import { AuthServiceRegisterProp } from '../authService/auth.service.types';

export type UserUpdateProfileProp = Partial<AuthServiceRegisterProp>;

export interface UserOnboardingResponse {
  isOnboarded: boolean;
  missingSteps?: (keyof UserOnboardingPostPayload)[];
}

export interface UserOnboardingPostPayload {
  pictures?: string[];
  basicInformation?: {
    firstName: string;
    lastName: string;
    gender: BaseUser['gender'];
    biography: string;
  };
  interests?: string[];
  preferences?: {
    minAge: number;
    maxAge: number;
    location: string;
    distance: number;
    sexuality: BaseUser['sexuality'];
  };
}
