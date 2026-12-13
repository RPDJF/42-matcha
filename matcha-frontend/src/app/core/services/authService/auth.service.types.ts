import { FullUser } from '../../stores/user/user.state.types';

export interface AuthServiceLoginApiPayload {
  emailAddress: string;
  password: string;
}

export type AuthServiceLoginProp = AuthServiceLoginApiPayload;

export interface AuthServiceEnforce2faApiPayload {
  otpCode: string;
}

export interface AuthServiceEnforce2faProp {
  code: string;
}

export interface AuthServiceValidateApiResponse {
  origin: 'validate';
  token: string;
  sub: string;
  data: Partial<FullUser>;
  iss: string;
  iat: number;
  exp: number;
}

export interface AuthServiceRegisterApiPayload {
  emailAddress: string;
  password: string;
  birthDate: number;
}

export type AuthServiceRegisterProp = AuthServiceRegisterApiPayload;

export interface AuthServiceOauth2LoginUrlResponse {
  url: string;
}
