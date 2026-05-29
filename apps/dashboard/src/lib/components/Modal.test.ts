import { describe, expect, it } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import Modal from './Modal.svelte';

const snip = (t: string) => createRawSnippet(() => ({ render: () => t }));

describe('<Modal>', () => {
  it('is not in the DOM when open=false', () => {
    const { queryByRole } = render(Modal, {
      props: { open: false, title: 'X', body: snip('hi') },
    });
    expect(queryByRole('dialog')).toBeNull();
  });

  it('renders dialog with aria-modal when open', () => {
    const { getByRole } = render(Modal, {
      props: { open: true, title: 'X', body: snip('hi') },
    });
    const dlg = getByRole('dialog');
    expect(dlg).toHaveAttribute('aria-modal', 'true');
  });

  it('renders body and optional footer', () => {
    const { getByText } = render(Modal, {
      props: {
        open: true,
        title: 'X',
        body: snip('body content'),
        footer: snip('footer content'),
      },
    });
    expect(getByText('body content')).toBeInTheDocument();
    expect(getByText('footer content')).toBeInTheDocument();
  });

  it('Escape key closes the modal', async () => {
    const { queryByRole } = render(Modal, {
      props: { open: true, title: 'X', body: snip('hi') },
    }) as unknown as {
      component: { open: boolean };
      queryByRole: typeof render extends () => infer R
        ? R extends { queryByRole: infer F }
          ? F
          : never
        : never;
    };
    // Simulate ESC at window level.
    await fireEvent.keyDown(window, { key: 'Escape' });
    // After ESC the dialog should be gone from the DOM.
    expect((queryByRole as unknown as (r: string) => HTMLElement | null)('dialog')).toBeNull();
  });

  it('backdrop click closes when closeOnBackdrop=true (default)', async () => {
    const { container, queryByRole } = render(Modal, {
      props: { open: true, title: 'X', body: snip('hi') },
    });
    const backdrop = container.querySelector('.backdrop') as HTMLElement;
    await fireEvent.click(backdrop);
    expect(queryByRole('dialog')).toBeNull();
  });

  it('backdrop click does NOT close when closeOnBackdrop=false', async () => {
    const { container, getByRole } = render(Modal, {
      props: {
        open: true,
        title: 'X',
        body: snip('hi'),
        closeOnBackdrop: false,
      },
    });
    const backdrop = container.querySelector('.backdrop') as HTMLElement;
    await fireEvent.click(backdrop);
    expect(getByRole('dialog')).toBeInTheDocument();
  });
});
