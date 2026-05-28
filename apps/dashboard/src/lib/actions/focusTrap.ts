/**
 * `use:focusTrap` — keep keyboard focus inside the action's node for the
 * duration of its lifetime.
 *
 *   - On mount, captures `document.activeElement` so we can restore it
 *     after the trap unmounts (modal close, drawer close, palette close).
 *   - Moves initial focus into the trapped region: prefers the element
 *     with `data-autofocus`, falls back to the first focusable element,
 *     falls back to the node itself.
 *   - On Tab / Shift+Tab, loops focus so the user can't escape the
 *     region by tabbing past either end.
 *
 * The trap intentionally does NOT swallow other keys (Esc, Enter, etc.)
 * — the consumer is expected to handle those.
 *
 * Usage: `<div use:focusTrap>...</div>`
 */
export function focusTrap(node: HTMLElement) {
  // ── 1. Remember what had focus, restore on teardown ─────────────
  const previouslyFocused = (typeof document !== 'undefined'
    ? document.activeElement
    : null) as HTMLElement | null;

  // ── 2. Move focus into the trapped region ───────────────────────
  // The order: data-autofocus wins, otherwise the first tabbable, then
  // the node itself (which the consumer should have given tabindex="-1"
  // so it can take focus programmatically).
  function focusables(): HTMLElement[] {
    const selector =
      'a[href], button:not(:disabled), textarea:not(:disabled), input:not(:disabled), select:not(:disabled), [tabindex]:not([tabindex="-1"])';
    return Array.from(node.querySelectorAll<HTMLElement>(selector)).filter(
      (el) => el.offsetParent !== null || el.getClientRects().length > 0
    );
  }

  const initialTarget =
    node.querySelector<HTMLElement>('[data-autofocus]') ??
    focusables()[0] ??
    node;
  // Defer so the node is in the document and measurable.
  queueMicrotask(() => initialTarget?.focus({ preventScroll: true }));

  // ── 3. Loop Tab / Shift+Tab inside the region ──────────────────
  function onKey(e: KeyboardEvent) {
    if (e.key !== 'Tab') return;
    const tabbable = focusables();
    if (tabbable.length === 0) {
      // Nothing to focus — keep focus on the node itself.
      e.preventDefault();
      node.focus();
      return;
    }
    const first = tabbable[0];
    const last = tabbable[tabbable.length - 1];
    const active = document.activeElement as HTMLElement | null;
    if (e.shiftKey && (active === first || !node.contains(active))) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && (active === last || !node.contains(active))) {
      e.preventDefault();
      first.focus();
    }
  }
  node.addEventListener('keydown', onKey);

  return {
    destroy() {
      node.removeEventListener('keydown', onKey);
      // Restore previously-focused element if it's still in the document.
      if (previouslyFocused && document.contains(previouslyFocused)) {
        previouslyFocused.focus({ preventScroll: true });
      }
    }
  };
}
