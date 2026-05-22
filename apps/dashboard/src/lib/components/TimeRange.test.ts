import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import TimeRange from './TimeRange.svelte';

describe('<TimeRange>', () => {
  it('renders 6 preset chips + a Custom one', () => {
    const { getAllByRole } = render(TimeRange, {});
    expect(getAllByRole('radio')).toHaveLength(7);
  });

  it('clicking a preset marks it active and fires onchange', async () => {
    const onchange = vi.fn();
    const { getByText } = render(TimeRange, { props: { onchange } });
    await fireEvent.click(getByText('24 h'));
    expect(getByText('24 h')).toHaveAttribute('aria-checked', 'true');
    expect(onchange).toHaveBeenCalledOnce();
    const [range, preset] = onchange.mock.calls[0];
    expect(preset).toBe('24h');
    expect(range.to - range.from).toBe(1440 * 60); // 24h in seconds
  });

  it('Custom… opens the from/to editor', async () => {
    const { getByText, container } = render(TimeRange, {});
    expect(container.querySelector('.custom')).toBeNull();
    await fireEvent.click(getByText('Custom…'));
    expect(container.querySelector('.custom')).toBeInTheDocument();
  });

  it('Custom apply ignores invalid date strings', async () => {
    const onchange = vi.fn();
    const { getByText } = render(TimeRange, { props: { onchange } });
    await fireEvent.click(getByText('Custom…'));
    await fireEvent.click(getByText('Apply'));
    // Both inputs empty → invalid → no callback.
    expect(onchange).not.toHaveBeenCalled();
  });

  it('honours an initial preset prop', () => {
    const { getByText } = render(TimeRange, { props: { preset: '7d' } });
    expect(getByText('7 d')).toHaveAttribute('aria-checked', 'true');
  });
});
