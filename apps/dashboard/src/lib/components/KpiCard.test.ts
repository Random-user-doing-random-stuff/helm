import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { CircleCheck } from '@lucide/svelte';
import KpiCard from './KpiCard.svelte';

describe('<KpiCard>', () => {
  it('renders the label and value', () => {
    const { getByText } = render(KpiCard, {
      props: { label: 'Online', value: 12 },
    });
    expect(getByText('Online')).toBeInTheDocument();
    expect(getByText('12')).toBeInTheDocument();
  });

  it('exposes tone via data-tone', () => {
    const { container } = render(KpiCard, {
      props: { label: 'x', value: 1, tone: 'success' },
    });
    expect(container.querySelector('.kpi')).toHaveAttribute('data-tone', 'success');
  });

  it('renders as a button when onclick is provided', () => {
    const onclick = vi.fn();
    const { container } = render(KpiCard, {
      props: { label: 'x', value: 1, onclick },
    });
    expect(container.querySelector('button.kpi')).toBeInTheDocument();
    expect(container.querySelector('.kpi')).toHaveAttribute('data-interactive', 'true');
  });

  it('fires onclick when the button is clicked', async () => {
    const onclick = vi.fn();
    const { getByRole } = render(KpiCard, {
      props: { label: 'x', value: 1, onclick },
    });
    await fireEvent.click(getByRole('button'));
    expect(onclick).toHaveBeenCalledOnce();
  });

  it('renders as an anchor when href is provided', () => {
    const { container } = render(KpiCard, {
      props: { label: 'x', value: 1, href: '/devices' },
    });
    const a = container.querySelector('a.kpi');
    expect(a).toBeInTheDocument();
    expect(a).toHaveAttribute('href', '/devices');
  });

  it('renders as a non-interactive div by default', () => {
    const { container } = render(KpiCard, { props: { label: 'x', value: 1 } });
    expect(container.querySelector('div.kpi')).toBeInTheDocument();
    expect(container.querySelector('.kpi')).toHaveAttribute('data-interactive', 'false');
  });

  it('renders icon when provided', () => {
    const { container } = render(KpiCard, {
      props: { label: 'x', value: 1, icon: CircleCheck },
    });
    expect(container.querySelector('.icon')).toBeInTheDocument();
  });
});
