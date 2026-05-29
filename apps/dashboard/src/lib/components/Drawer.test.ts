import { describe, expect, it } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import Drawer from './Drawer.svelte';

const snip = (t: string) => createRawSnippet(() => ({ render: () => t }));

describe('<Drawer>', () => {
  it('not in DOM when closed', () => {
    const { queryByRole } = render(Drawer, {
      props: { open: false, body: snip('x') },
    });
    expect(queryByRole('dialog')).toBeNull();
  });

  it('side prop sets data-side on drawer and backdrop', () => {
    const { container } = render(Drawer, {
      props: { open: true, side: 'bottom', body: snip('x') },
    });
    expect(container.querySelector('.drawer')).toHaveAttribute('data-side', 'bottom');
    expect(container.querySelector('.backdrop')).toHaveAttribute('data-side', 'bottom');
  });

  it('Escape closes the drawer', async () => {
    const { queryByRole } = render(Drawer, {
      props: { open: true, title: 'X', body: snip('x') },
    });
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(queryByRole('dialog')).toBeNull();
  });

  it('clicking the backdrop closes the drawer', async () => {
    const { container, queryByRole } = render(Drawer, {
      props: { open: true, body: snip('x') },
    });
    await fireEvent.click(container.querySelector('.backdrop') as HTMLElement);
    expect(queryByRole('dialog')).toBeNull();
  });
});
