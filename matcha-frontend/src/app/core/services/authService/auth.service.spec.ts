import { TestBed } from '@angular/core/testing';
import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { provideStore } from '@ngxs/store';
import { environment } from '../../../../../environments/environment';
import { UserState } from '../../stores/user/user.state';
import { AuthService } from './auth.service';

describe('AuthService', () => {
  let service: AuthService;
  let httpTestingController: HttpTestingController;

  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [provideStore([UserState]), provideHttpClient(), provideHttpClientTesting()],
    });
    service = TestBed.inject(AuthService);
    httpTestingController = TestBed.inject(HttpTestingController);
  });

  afterEach(() => {
    httpTestingController.verify();
  });

  it('should be created', () => {
    expect(service).toBeTruthy();
  });

  it('posts login credentials to the backend auth route', () => {
    const payload = {
      emailAddress: 'dev@matcha.io',
      password: 'Sup3r$ecretPass!',
    };

    service.postAuthLogin(payload).subscribe();

    const request = httpTestingController.expectOne(`${environment.CORE_ENDPOINT}/v1/auth/login`);
    expect(request.request.method).toBe('POST');
    expect(request.request.body).toEqual(payload);
    request.flush({});
  });

  it('posts the validation code and receives the backend token envelope', () => {
    service.postAuthValidate({ code: '123456' }).subscribe((response) => {
      expect(response).toEqual({ origin: 'validate', data: 'signed.jwt.token' });
    });

    const request = httpTestingController.expectOne(
      `${environment.CORE_ENDPOINT}/v1/auth/validate`,
    );
    expect(request.request.method).toBe('POST');
    expect(request.request.body).toEqual({ otpCode: '123456' });
    request.flush({ origin: 'validate', data: 'signed.jwt.token' });
  });
});
