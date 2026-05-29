import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { Cpu } from '@lucide/svelte';
import IconButton from './IconButton.svelte';

describe('<IconButton>', () => {
  it('uses the label as aria-label and title', () => {
    const { getByRole } = render(IconButton, {
      props: { icon: Cpu, label: 'Reboot device' },
    });
    const btn = getByRole('button');
    expect(btn).toHaveAttribute('aria-label', 'Reboot device');
    expect(btn).toHaveAttribute('title', 'Reboot device');
  });

  it('exposes variant and size as data attributes', () => {
    const { getByRole } = render(IconButton, {
      props: { icon: Cpu, label: 'x', variant: 'danger', size: 'lg' },
    });
    const btn = getByRole('button');
    expect(btn).toHaveAttribute('data-variant', 'danger');
    expect(btn).toHaveAttribute('data-size', 'lg');
  });

  it('is marked disabled when prop is set', () => {
    // See Button.test.ts: jsdom bypasses the browser's no-click-on-disabled
    // behavior. We assert the contract — the disabled attribute is set —
    // and trust the browser.
    const { getByRole } = render(IconButton, {
      props: { icon: Cpu, label: 'x', disabled: true },
    });
    expect(getByRole('button')).toBeDisabled();
  });

  it('fires onclick when enabled', async () => {
    const onclick = vi.fn();
    const { getByRole } = render(IconButton, {
      props: { icon: Cpu, label: 'x', onclick },
    });
    await fireEvent.click(getByRole('button'));
    expect(onclick).toHaveBeenCalledOnce();
  });
});
