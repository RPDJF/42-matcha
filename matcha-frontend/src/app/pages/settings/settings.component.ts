import { Component, computed, effect, inject, signal } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { FormControl, FormGroup, Validators } from '@angular/forms';
import { Router } from '@angular/router';
import { Store } from '@ngxs/store';
import { finalize, map } from 'rxjs';
import { LayoutHeaderComponent } from '../../components/layout/layout-header/layout-header.component';
import { PaperComponent } from '../../components/paper/paper.component';
import { PaperButtonComponent } from '../../components/paper/views/paper-button/paper-button.component';
import { MapCoordinates } from '../../components/wrappers/leaflet-map/leaflet-map.component';
import { RESEARCH_FILTERS_LIMITS } from '../../core/consts/researchFiltersLimits.consts';
import { I18nPipe } from '../../core/pipes/i18n/i18n.pipe';
import { UserOnboardingUpdate } from '../../core/stores/user/user.actions';
import { BaseUser, UserOnboardingUpdateProp } from '../../core/stores/user/user.state.types';

@Component({
  selector: 'app-settings',
  imports: [LayoutHeaderComponent, I18nPipe, PaperComponent, PaperButtonComponent],
  templateUrl: './settings.component.html',
  host: {
    class: 'h-full',
  },
})
export class SettingsComponent {
  readonly #store = inject(Store);
  readonly #router = inject(Router);

  readonly researchFiltersLimits = RESEARCH_FILTERS_LIMITS;
  readonly maxInterests = 6;
  readonly maxPictures = 6;
  readonly location = signal<MapCoordinates>({ lat: 46.5332, lng: 6.5912 });
  readonly isLoading = signal(false);

  readonly formGroup = new FormGroup({
    pictures: new FormControl<File[]>(
      [],
      [Validators.required, Validators.minLength(2), Validators.maxLength(this.maxPictures)],
    ),
    basicInformation: new FormGroup({
      firstName: new FormControl<string>('', [
        Validators.required,
        Validators.pattern(/^[a-zA-ZÀ-ÿœŒæÆ]+(?:[ '-][a-zA-ZÀ-ÿœŒæÆ]+)*$/),
        Validators.maxLength(50),
      ]),
      lastName: new FormControl<string>('', [
        Validators.required,
        Validators.pattern(/^[a-zA-ZÀ-ÿœŒæÆ]+(?:[ '-][a-zA-ZÀ-ÿœŒæÆ]+)*$/),
        Validators.maxLength(50),
      ]),
      gender: new FormControl<BaseUser['gender'] | undefined>(undefined, [Validators.required]),
      biography: new FormControl<string>('', [
        Validators.required,
        Validators.maxLength(500),
        Validators.minLength(20),
      ]),
    }),
    interests: new FormControl<string[]>(
      [],
      [Validators.required, Validators.minLength(3), Validators.maxLength(this.maxInterests)],
    ),
    preferences: new FormGroup({
      minAge: new FormControl<number>(18, [
        Validators.required,
        Validators.min(this.researchFiltersLimits.MIN_AGE),
        Validators.max(this.researchFiltersLimits.MAX_AGE),
      ]),
      maxAge: new FormControl<number>(21, [
        Validators.required,
        Validators.min(this.researchFiltersLimits.MIN_AGE),
        Validators.max(this.researchFiltersLimits.MAX_AGE),
      ]),
      location: new FormControl<string>('', [Validators.required]),
      distance: new FormControl<number>(5, [
        Validators.required,
        Validators.min(this.researchFiltersLimits.MIN_DISTANCE),
        Validators.max(this.researchFiltersLimits.MAX_DISTANCE),
      ]),
      sexuality: new FormControl<BaseUser['sexuality']>('heterosexual', [Validators.required]),
    }),
  });

  constructor() {
    effect(() => {
      const location = this.location();
      this.formGroup.controls.preferences.controls.location.setValue(
        `${location.lat},${location.lng}`,
      );
    });
  }

  readonly pictureFiles = toSignal(
    this.formGroup.controls.pictures.valueChanges.pipe(map((v) => v ?? [])),
    {
      initialValue: this.formGroup.controls.pictures.value ?? [],
    },
  );
  readonly pictureSrcs = computed(() =>
    this.pictureFiles().map((file) => URL.createObjectURL(file)),
  );

  onPictureChange(file: File): void {
    this.formGroup.controls.pictures.setValue([
      ...(this.formGroup.controls.pictures.value ?? []),
      file,
    ]);
  }

  onPicturesClear(idx: number): void {
    this.formGroup.controls.pictures.setValue(
      this.formGroup.controls.pictures.value?.filter((_, i) => i !== idx) ?? [],
    );
  }

  onCancel() {
    this.#router.navigate(['']);
  }

  get onboardingPayload(): UserOnboardingUpdateProp {
    const basicInformationsValues = this.formGroup.controls.basicInformation.value;
    const interests = this.formGroup.controls.interests.value!;
    const preferences = this.formGroup.controls.preferences.value!;

    return {
      basicInformation: {
        biography: basicInformationsValues.biography!,
        firstName: basicInformationsValues.firstName!,
        lastName: basicInformationsValues.lastName!,
        gender: basicInformationsValues.gender!,
      },
      interests,
      preferences: {
        distance: preferences.distance!,
        location: preferences.location!,
        maxAge: preferences.maxAge!,
        minAge: preferences.minAge!,
        sexuality: preferences.sexuality!,
      },
    };
  }

  onComplete() {
    if (this.isLoading()) return;
    if (!this.formGroup.valid) return;

    return this.#store
      .dispatch(new UserOnboardingUpdate(this.onboardingPayload))
      .pipe(finalize(() => this.isLoading.set(false)))
      .subscribe(() => this.#router.navigate(['discover']));
  }
}
