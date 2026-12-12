import { Component } from '@angular/core';

@Component({
  selector: 'app-paper',
  imports: [],
  templateUrl: './paper.component.html',
  host: {
    class:
      'flex \
      flex-col \
      divide-y \
      divide-gray-200 \
      rounded-3xl \
      bg-white \
      px-6 \
      py-4 \
      shadow-sm \
      *:py-4 \
      [&>*:first-child]:pt-0 \
      [&>*:last-child]:pb-0',
  },
})
export class PaperComponent {}
