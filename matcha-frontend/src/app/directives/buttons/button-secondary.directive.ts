import { Directive } from '@angular/core';
import { AbstractButtonDirective } from './AbstractButtonDirective';

@Directive({
  selector: '[appButtonSecondary]',
})
export class ButtonSecondaryDirective extends AbstractButtonDirective {
  override readonly classes: string[] = [
    'block',
    'cursor-pointer',
    'rounded-2xl',
    'bg-rose-pink-purple',
    'dark:bg-linear-to-br',
    'dark:from-frappe-surface-1',
    'dark:via-frappe-surface-0',
    'dark:to-frappe-surface-2',
    'py-3',
    'px-5',
    'text-black',
    'dark:text-frappe-text',
    'shadow-lg',
  ];

  override readonly disabledClasses: string[] = [
    'block',
    'cursor-not-allowed',
    'rounded-2xl',
    'bg-rose-pink-purple',
    'dark:bg-linear-to-br',
    'dark:from-frappe-surface-1',
    'dark:via-frappe-surface-0',
    'dark:to-frappe-surface-2',
    'py-3',
    'px-5',
    'text-black',
    'dark:text-frappe-text',
    'shadow-lg',
    'opacity-70',
  ];

  override readonly loadingClasses: string[] = [
    'block',
    'cursor-not-allowed',
    'rounded-2xl',
    'bg-rose-pink-purple',
    'dark:bg-linear-to-br',
    'dark:from-frappe-surface-1',
    'dark:via-frappe-surface-0',
    'dark:to-frappe-surface-2',
    'py-3',
    'px-5',
    'text-black',
    'dark:text-frappe-text',
    'shadow-lg',
    'opacity-70',
    'flex',
    'justify-center',
    'items-center',
    'gap-4',
  ];
}
