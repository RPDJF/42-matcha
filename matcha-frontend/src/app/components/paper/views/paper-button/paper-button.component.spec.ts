import { ComponentFixture, TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { PaperButtonComponent } from './paper-button.component';

describe('PaperButtonComponent', () => {
  let component: PaperButtonComponent;
  let fixture: ComponentFixture<PaperButtonComponent>;

  beforeEach(async () => {
    await TestBed.configureTestingModule({
      imports: [PaperButtonComponent],
      providers: [provideRouter([])],
    }).compileComponents();

    fixture = TestBed.createComponent(PaperButtonComponent);
    component = fixture.componentInstance;
    fixture.componentRef.setInput('title', 'Test title');
    fixture.detectChanges();
    await fixture.whenStable();
  });

  it('should create', () => {
    expect(component).toBeTruthy();
  });
});
