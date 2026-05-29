import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import Button from './Button.svelte';

const label = (text: string) => createRawSnippet(() => ({ render: () => text }));

describe('<Button>', () => {
  it('renders its children', () => {
    const { getByText } = render(Button, {
      props: { children: label('Save') },
    });
    expect(getByText('Save')).toBeInTheDocument();
  });

  it('exposes variant and size via data attributes', () => {
    const { getByRole } = render(Button, {
      props: { variant: 'destructive', size: 'lg', children: label('Delete') },
    });
    const btn = getByRole('button');
    expect(btn).toHaveAttribute('data-variant', 'destructive');
    expect(btn).toHaveAttribute('data-size', 'lg');
  });

  it('fires onclick when clicked', async () => {
    const onclick = vi.fn();
    const { getByRole } = render(Button, {
      props: { onclick, children: label('Go') },
    });
    await fireEvent.click(getByRole('button'));
    expect(onclick).toHaveBeenCalledOnce();
  });

  it('is marked disabled when prop is set', () => {
    // The browser prevents click events on disabled buttons; jsdom's
    // fireEvent.click dispatches programmatically and bypasses that check,
    // so we assert the contract (disabled attribute set) rather than the
    // browser-level behavior.
    const { getByRole } = render(Button, {
      props: { disabled: true, children: label('Nope') },
    });
    expect(getByRole('button')).toBeDisabled();
  });

  it('marks aria-busy when loading and disables interaction', () => {
    const { getByRole } = render(Button, {
      props: { loading: true, children: label('Saving') },
    });
    const btn = getByRole('button');
    expect(btn).toHaveAttribute('aria-busy', 'true');
    expect(btn).toBeDisabled();
  });
});
