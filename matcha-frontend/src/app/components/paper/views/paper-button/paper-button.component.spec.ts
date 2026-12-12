import { ComponentFixture, TestBed } from '@angular/core/testing';
import { PaperButtonComponent } from './paper-button.component';

describe('PaperComponent', () => {
  let component: PaperButtonComponent;
  let fixture: ComponentFixture<PaperButtonComponent>;

  beforeEach(async () => {
    await TestBed.configureTestingModule({
      imports: [PaperButtonComponent],
    }).compileComponents();

    fixture = TestBed.createComponent(PaperButtonComponent);
    component = fixture.componentInstance;
    await fixture.whenStable();
  });

  it('should create', () => {
    expect(component).toBeTruthy();
  });
});
