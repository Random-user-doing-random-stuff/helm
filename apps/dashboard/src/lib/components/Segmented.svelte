<script lang="ts">
  /**
   * Cartography segmented control. Mono-uppercase labels, hairline
   * frame, active option carries a `--bg-3` fill. Used across pages for
   * tabs / view-mode toggles / status filters (Fleet "table | grid",
   * Audit "all | actions | auth", etc.).
   *
   * Behaves as a real radiogroup — keyboard arrow keys move selection
   * left/right; Space/Enter activates.
   */
  type Option = { value: string; label: string };
  type Size = 'sm' | 'md';

  let {
    options,
    value = $bindable<string>(''),
    size = 'md',
    ariaLabel,
    onchange,
  }: {
    options: Option[];
    value?: string;
    size?: Size;
    ariaLabel?: string;
    onchange?: (value: string) => void;
  } = $props();

  function pick(v: string) {
    value = v;
    onchange?.(v);
  }

  function onKey(e: KeyboardEvent, idx: number) {
    if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') {
      e.preventDefault();
      const next = options[(idx - 1 + options.length) % options.length];
      pick(next.value);
    } else if (e.key === 'ArrowRight' || e.key === 'ArrowDown') {
      e.preventDefault();
      const next = options[(idx + 1) % options.length];
      pick(next.value);
    }
  }
</script>

<div class="seg" data-size={size} role="radiogroup" aria-label={ariaLabel}>
  {#each options as opt, i (opt.value)}
    {@const active = opt.value === value}
    <button
      type="button"
      role="radio"
      aria-checked={active}
      class="seg-opt"
      data-active={active}
      tabindex={active ? 0 : -1}
      onclick={() => pick(opt.value)}
      onkeydown={(e) => onKey(e, i)}>{opt.label}</button
    >
  {/each}
</div>

<style>
  .seg {
    display: inline-flex;
    border: 1px solid var(--line-2);
    border-radius: var(--r-1);
    padding: 1px;
  }
  .seg-opt {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    font-family: var(--f-mono);
    font-weight: var(--weight-medium);
    text-transform: uppercase;
    letter-spacing: var(--tr-wide);
    color: var(--fg-2);
    border-radius: var(--r-1);
    transition:
      background var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out);
  }
  .seg[data-size='sm'] .seg-opt {
    height: 24px;
    padding: 0 var(--s-4);
    font-size: var(--t-2xs);
  }
  .seg[data-size='md'] .seg-opt {
    height: 26px;
    padding: 0 var(--s-5);
    font-size: var(--t-xs);
  }
  .seg-opt[data-active='true'] {
    background: var(--bg-3);
    color: var(--fg);
  }
  .seg-opt:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
</style>
