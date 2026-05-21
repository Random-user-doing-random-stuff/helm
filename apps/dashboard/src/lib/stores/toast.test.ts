import { beforeEach, describe, expect, it, vi } from 'vitest';
import { toast } from './toast.svelte';

describe('toast store', () => {
  beforeEach(() => {
    // Drain any leftovers between tests.
    for (const t of [...toast.items]) toast.dismiss(t.id);
    vi.useRealTimers();
  });

  it('pushes an item and returns the id', () => {
    const id = toast.info('Hello');
    expect(toast.items).toHaveLength(1);
    expect(toast.items[0]).toMatchObject({ id, kind: 'info', title: 'Hello' });
  });

  it('dismiss removes the matching item', () => {
    const a = toast.success('A');
    const b = toast.success('B');
    toast.dismiss(a);
    expect(toast.items.map((t) => t.id)).toEqual([b]);
  });

  it('auto-dismisses non-critical toasts after their duration', () => {
    vi.useFakeTimers();
    toast.info('vanish', 'will be gone in 5s');
    expect(toast.items).toHaveLength(1);
    vi.advanceTimersByTime(5000);
    expect(toast.items).toHaveLength(0);
  });

  it('errors and criticals stay until dismissed', () => {
    vi.useFakeTimers();
    toast.error('boom');
    toast.critical('panic');
    vi.advanceTimersByTime(60_000);
    expect(toast.items).toHaveLength(2);
  });

  it('respects a custom duration', () => {
    vi.useFakeTimers();
    toast.push({ kind: 'info', title: 'soon', duration: 1000 });
    vi.advanceTimersByTime(999);
    expect(toast.items).toHaveLength(1);
    vi.advanceTimersByTime(2);
    expect(toast.items).toHaveLength(0);
  });
});
