import { Component, input } from '@angular/core';
import { RouterLink, UrlTree } from '@angular/router';
import { IconComponent } from '../../../icon/icon.component';
import { IconType } from '../../../icon/icon.generated.types';

@Component({
  selector: 'app-paper-button',
  imports: [IconComponent, RouterLink],
  templateUrl: './paper-button.component.html',
})
export class PaperButtonComponent {
  readonly title = input.required<string>();
  readonly subtitle = input<string>();

  readonly iconName = input<IconType>();
  readonly iconTheme = input<'purple' | 'red' | 'blue' | 'green'>('purple');
  readonly routerLink = input<UrlTree | string>();
}
