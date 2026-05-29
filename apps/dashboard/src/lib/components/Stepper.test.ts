import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/svelte';
import Stepper from './Stepper.svelte';

const steps = [
  { id: 'a', label: 'Account' },
  { id: 'b', label: 'Verify' },
  { id: 'c', label: 'Done' },
];

describe('<Stepper>', () => {
  it('renders one step per item', () => {
    const { container } = render(Stepper, { props: { steps, current: 'a' } });
    expect(container.querySelectorAll('.step')).toHaveLength(3);
  });

  it('marks earlier steps as complete, current as active, later as pending', () => {
    const { container } = render(Stepper, { props: { steps, current: 'b' } });
    const items = container.querySelectorAll('.step');
    expect(items[0]).toHaveAttribute('data-state', 'complete');
    expect(items[1]).toHaveAttribute('data-state', 'active');
    expect(items[2]).toHaveAttribute('data-state', 'pending');
  });

  it('applies aria-current="step" only to the active step', () => {
    const { container } = render(Stepper, { props: { steps, current: 'b' } });
    const active = container.querySelectorAll('[aria-current="step"]');
    expect(active).toHaveLength(1);
  });

  it('all-complete state has the last step still active (not pending past end)', () => {
    const { container } = render(Stepper, { props: { steps, current: 'c' } });
    const items = container.querySelectorAll('.step');
    expect(items[0]).toHaveAttribute('data-state', 'complete');
    expect(items[1]).toHaveAttribute('data-state', 'complete');
    expect(items[2]).toHaveAttribute('data-state', 'active');
  });

  it('renders connectors between steps but not after the last', () => {
    const { container } = render(Stepper, { props: { steps, current: 'a' } });
    expect(container.querySelectorAll('.connector')).toHaveLength(2);
  });
});
