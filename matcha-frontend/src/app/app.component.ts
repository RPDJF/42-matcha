import { AfterViewInit, Component, ElementRef, inject, viewChild } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { ActivatedRoute, RouterOutlet } from '@angular/router';
import { Store } from '@ngxs/store';
import { map, mergeMap, of } from 'rxjs';
import { SidemenuComponent } from './components/sidemenu/sidemenu.component';
import { UserState } from './core/stores/user/user.state';

@Component({
  selector: 'app-root',
  imports: [RouterOutlet, SidemenuComponent],
  templateUrl: './app.component.html',
})
export class AppComponent implements AfterViewInit {
  readonly #store = inject(Store);
  readonly #elementRef = inject(ElementRef);
  readonly #activatedRoute = inject(ActivatedRoute);

  readonly sidemenuComponentRef = viewChild(SidemenuComponent);

  readonly userIsProfileComplete = toSignal(
    this.#store.select(UserState.isProfileComplete).pipe(
      mergeMap((isProfileComplete) => {
        if (isProfileComplete) return of(isProfileComplete);

        return this.#activatedRoute.queryParamMap.pipe(
          map((paramMap) => paramMap.get('debug') === 'true'),
        );
      }),
    ),
    { initialValue: false },
  );

  #touchStartY: number = 0;

  get nativeElement(): HTMLElement {
    return this.#elementRef.nativeElement;
  }

  ngAfterViewInit() {
    // swipe menu up on gesture
    const sidemenuComponentRef = this.sidemenuComponentRef();
    if (sidemenuComponentRef) {
      this.nativeElement.addEventListener('touchstart', (e) => {
        this.#touchStartY = e.touches[0].clientY;
      });

      this.nativeElement.addEventListener('touchend', (e) => {
        const endY = e.changedTouches[0].clientY;
        const diffY = this.#touchStartY - endY;

        if (diffY > 50) {
          sidemenuComponentRef.focusMenu();
        }
      });
      sidemenuComponentRef.focusMenu('instant');
    }
  }
}
