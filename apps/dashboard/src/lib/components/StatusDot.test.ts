import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/svelte';
import StatusDot from './StatusDot.svelte';

describe('<StatusDot>', () => {
  it('exposes its status via aria-label', () => {
    const { getByLabelText } = render(StatusDot, { props: { status: 'online' } });
    expect(getByLabelText('Online')).toBeInTheDocument();
  });

  it('passes data-status to the dot for status-driven styling', () => {
    const { container } = render(StatusDot, { props: { status: 'critical' } });
    const dot = container.querySelector('.dot');
    expect(dot).toHaveAttribute('data-status', 'critical');
  });

  it('renders the human label when label=true', () => {
    const { getByText } = render(StatusDot, { props: { status: 'degraded', label: true } });
    expect(getByText('Degraded')).toBeInTheDocument();
  });

  it('pulses critical by default and skips pulse for online', () => {
    const { container, rerender } = render(StatusDot, { props: { status: 'critical' } });
    expect(container.querySelector('.dot')).toHaveClass('pulse');
    rerender({ status: 'online' });
    expect(container.querySelector('.dot')).not.toHaveClass('pulse');
  });
});
