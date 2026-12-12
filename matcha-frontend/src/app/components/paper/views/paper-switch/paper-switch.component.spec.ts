import { ComponentFixture, TestBed } from '@angular/core/testing';
import { PaperSwitchComponent } from './paper-switch.component';

describe('PaperSwitchComponent', () => {
  let component: PaperSwitchComponent;
  let fixture: ComponentFixture<PaperSwitchComponent>;

  beforeEach(async () => {
    await TestBed.configureTestingModule({
      imports: [PaperSwitchComponent],
    }).compileComponents();

    fixture = TestBed.createComponent(PaperSwitchComponent);
    component = fixture.componentInstance;
    await fixture.whenStable();
  });

  it('should create', () => {
    expect(component).toBeTruthy();
  });
});
