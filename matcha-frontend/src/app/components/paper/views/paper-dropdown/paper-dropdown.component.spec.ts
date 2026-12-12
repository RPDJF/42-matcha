import { ComponentFixture, TestBed } from '@angular/core/testing';
import { PaperDropdownComponent } from './paper-dropdown.component';

describe('PaperDropdownComponent', () => {
  let component: PaperDropdownComponent;
  let fixture: ComponentFixture<PaperDropdownComponent>;

  beforeEach(async () => {
    await TestBed.configureTestingModule({
      imports: [PaperDropdownComponent],
    }).compileComponents();

    fixture = TestBed.createComponent(PaperDropdownComponent);
    component = fixture.componentInstance;
    fixture.componentRef.setInput('id', 'language');
    fixture.componentRef.setInput('title', 'Language');
    fixture.componentRef.setInput('options', [
      { value: 'en', label: 'English' },
      { value: 'fr', label: 'French' },
    ]);
    fixture.componentRef.setInput('value', 'en');
    fixture.detectChanges();
  });

  it('should emit a cancelable value change event', () => {
    const select: HTMLSelectElement = fixture.nativeElement.querySelector('select');
    let emittedEvent: CustomEvent<string> | undefined;
    component.valueChange.subscribe((event) => {
      emittedEvent = event;
    });

    select.value = 'fr';
    select.dispatchEvent(new Event('change'));

    expect(emittedEvent?.detail).toBe('fr');
    expect(emittedEvent?.cancelable).toBe(true);
    expect(select.value).toBe('fr');
  });

  it('should restore the current value when the change is prevented', () => {
    const select: HTMLSelectElement = fixture.nativeElement.querySelector('select');
    component.valueChange.subscribe((event) => event.preventDefault());

    select.value = 'fr';
    select.dispatchEvent(new Event('change'));

    expect(select.value).toBe('en');
  });
});
