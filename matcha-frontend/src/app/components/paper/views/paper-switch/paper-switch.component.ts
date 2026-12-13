import { afterNextRender, Component, effect, input, output, signal } from '@angular/core';
import { IconComponent } from '../../../icon/icon.component';
import { IconType } from '../../../icon/icon.generated.types';

@Component({
  selector: 'app-paper-switch',
  imports: [IconComponent],
  templateUrl: './paper-switch.component.html',
})
export class PaperSwitchComponent {
  readonly title = input.required<string>();
  readonly subtitle = input<string>();

  readonly isChecked = input<boolean>();
  readonly isCheckedSignal = signal<boolean | undefined>(undefined);
  readonly isCheckedValueChange = output<CustomEvent<boolean>>();

  readonly isRendered = signal(false);

  readonly iconName = input<IconType>();
  readonly iconTheme = input<'purple' | 'red' | 'blue' | 'green'>('purple');

  constructor() {
    effect(() => {
      this.isCheckedSignal.set(this.isChecked());
    });

    afterNextRender(() => requestAnimationFrame(() => this.isRendered.set(true)));
  }

  onSwitchChange(event: Event) {
    event.preventDefault();
  }

  onSwitchToggle(event: Event) {
    event.preventDefault();
    const isChecked = this.isCheckedSignal();

    const switchToggleEvent = new CustomEvent('app-paper-switch-toggle-event', {
      cancelable: true,
      detail: !isChecked,
    });

    this.isCheckedValueChange.emit(switchToggleEvent);

    if (switchToggleEvent.defaultPrevented) return;
    this.isCheckedSignal.set(!isChecked);
  }
}
