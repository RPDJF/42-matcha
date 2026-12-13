import { Directive } from '@angular/core';
import { AbstractFormDirective } from './AbstractFormDirective';

@Directive({
  selector: '[appFormPrimary]',
})
export class appFormPrimary extends AbstractFormDirective {
  override readonly classes: string[] = [
    'bg-rose-pink-purple',
    'dark:bg-linear-to-br',
    'dark:from-frappe-surface-1',
    'dark:via-frappe-surface-0',
    'dark:to-frappe-surface-2',
    'flex',
    'flex-col',
    'gap-4',
    'rounded-3xl',
    'bg-linear-to-br',
    'p-6',
    'shadow-lg',
  ];
}
