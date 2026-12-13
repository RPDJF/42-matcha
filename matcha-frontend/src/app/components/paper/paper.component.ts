import { Component, input } from '@angular/core';

@Component({
  selector: 'app-paper',
  imports: [],
  templateUrl: './paper.component.html',
})
export class PaperComponent {
  readonly title = input<string>();
}
