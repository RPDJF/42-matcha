import { Component, input, output } from '@angular/core';
import { IconComponent } from '../../../icon/icon.component';
import { IconType } from '../../../icon/icon.generated.types';

export interface PaperDropdownOption {
  value: string;
  label: string;
}

@Component({
  selector: 'app-paper-dropdown',
  imports: [IconComponent],
  templateUrl: './paper-dropdown.component.html',
})
export class PaperDropdownComponent {
  readonly id = input.required<string>();
  readonly title = input.required<string>();
  readonly options = input.required<PaperDropdownOption[]>();
  readonly value = input.required<string>();
  readonly valueChange = output<CustomEvent<string>>();

  readonly iconName = input<IconType>();
  readonly iconTheme = input<'purple' | 'red' | 'blue' | 'green'>('purple');

  onValueChange(event: Event): void {
    if (!(event.target instanceof HTMLSelectElement)) return;

    const valueChangeEvent = new CustomEvent('app-paper-dropdown-value-change-event', {
      cancelable: true,
      detail: event.target.value,
    });

    this.valueChange.emit(valueChangeEvent);

    if (valueChangeEvent.defaultPrevented) {
      event.target.value = this.value();
    }
  }
}
