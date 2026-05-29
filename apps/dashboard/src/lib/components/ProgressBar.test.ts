import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/svelte';
import ProgressBar from './ProgressBar.svelte';

describe('<ProgressBar>', () => {
  it('renders the value when showValue=true (default)', () => {
    const { getByText } = render(ProgressBar, { props: { value: 42 } });
    expect(getByText('42%')).toBeInTheDocument();
  });

  it('clamps values outside 0..max', () => {
    const { container, rerender } = render(ProgressBar, {
      props: { value: 150 },
    });
    let fill = container.querySelector('.fill') as HTMLElement;
    expect(fill.style.width).toBe('100%');
    rerender({ value: -20 });
    fill = container.querySelector('.fill') as HTMLElement;
    expect(fill.style.width).toBe('0%');
  });

  it('exposes ARIA progressbar attributes', () => {
    const { getByRole } = render(ProgressBar, {
      props: { value: 30, label: 'Uploading' },
    });
    const bar = getByRole('progressbar');
    expect(bar).toHaveAttribute('aria-valuemin', '0');
    expect(bar).toHaveAttribute('aria-valuemax', '100');
    expect(bar).toHaveAttribute('aria-valuenow', '30');
    expect(bar).toHaveAttribute('aria-label', 'Uploading');
  });

  it('omits aria-valuenow and value text when indeterminate', () => {
    const { getByRole, queryByText } = render(ProgressBar, {
      props: { value: 30, indeterminate: true },
    });
    expect(getByRole('progressbar')).not.toHaveAttribute('aria-valuenow');
    expect(queryByText('30%')).toBeNull();
  });

  it('respects custom max', () => {
    const { getByText } = render(ProgressBar, {
      props: { value: 50, max: 200 },
    });
    expect(getByText('25%')).toBeInTheDocument();
  });

  it('applies tone via data attribute', () => {
    const { container } = render(ProgressBar, {
      props: { value: 50, tone: 'danger' },
    });
    expect(container.querySelector('.bar')).toHaveAttribute('data-tone', 'danger');
  });
});
