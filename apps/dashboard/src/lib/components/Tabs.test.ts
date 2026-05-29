import { describe, expect, it } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import Tabs from './Tabs.svelte';

const panel = createRawSnippet((id: () => string) => ({
  render: () => `<div>panel for ${id()}</div>`,
}));

const tabs = [
  { id: 'a', label: 'Alpha' },
  { id: 'b', label: 'Bravo' },
  { id: 'c', label: 'Charlie' },
];

describe('<Tabs>', () => {
  it('renders all tabs', () => {
    const { getAllByRole } = render(Tabs, { props: { tabs, panel } });
    expect(getAllByRole('tab')).toHaveLength(3);
  });

  it('marks the first tab as selected by default', () => {
    const { getAllByRole } = render(Tabs, { props: { tabs, panel } });
    const [a, b, c] = getAllByRole('tab');
    expect(a).toHaveAttribute('aria-selected', 'true');
    expect(b).toHaveAttribute('aria-selected', 'false');
    expect(c).toHaveAttribute('aria-selected', 'false');
  });

  it('honors an initial active prop', () => {
    const { getAllByRole } = render(Tabs, {
      props: { tabs, active: 'b', panel },
    });
    const [a, b] = getAllByRole('tab');
    expect(a).toHaveAttribute('aria-selected', 'false');
    expect(b).toHaveAttribute('aria-selected', 'true');
  });

  it('clicking a tab activates it', async () => {
    const { getAllByRole } = render(Tabs, { props: { tabs, panel } });
    const [, b] = getAllByRole('tab');
    await fireEvent.click(b);
    expect(b).toHaveAttribute('aria-selected', 'true');
  });

  it('ArrowRight moves selection to the next tab', async () => {
    const { getAllByRole } = render(Tabs, { props: { tabs, panel } });
    const tablist = getAllByRole('tab');
    await fireEvent.keyDown(tablist[0], { key: 'ArrowRight' });
    expect(tablist[1]).toHaveAttribute('aria-selected', 'true');
  });

  it('ArrowLeft from first tab wraps to the last', async () => {
    const { getAllByRole } = render(Tabs, { props: { tabs, panel } });
    const tablist = getAllByRole('tab');
    await fireEvent.keyDown(tablist[0], { key: 'ArrowLeft' });
    expect(tablist[2]).toHaveAttribute('aria-selected', 'true');
  });

  it('renders the panel for the active tab', () => {
    const { getByRole } = render(Tabs, { props: { tabs, active: 'c', panel } });
    expect(getByRole('tabpanel')).toHaveTextContent('panel for c');
  });
});
