<script lang="ts">
  import type { Snippet } from 'svelte';

  /**
   * Cartography panel. Hairline border, no shadow, sharp corners. Used
   * for genuinely-distinct content blocks that live alongside content of
   * a *different* kind. For repeating rows of the same kind, reach for
   * `<List>` / `<ListItem>` instead.
   *
   * `padding`: how much breathing room inside the body.
   * `variant`:
   *   - `default`  — hairline frame only
   *   - `elevated` — slightly raised (used for hero panels that need to
   *                  feel separate from the page bg). Adds a soft shadow
   *                  + bumps to the larger radius.
   *   - `bordered` — alias of default, kept for backward compatibility
   *                  with pages that were written against the previous
   *                  Card API.
   */
  type Padding = 'none' | 'sm' | 'md' | 'lg';
  type Variant = 'default' | 'elevated' | 'bordered';

  let {
    padding = 'md',
    variant = 'default',
    title,
    subtitle,
    actions,
    children,
  }: {
    padding?: Padding;
    variant?: Variant;
    title?: string;
    subtitle?: string;
    actions?: Snippet;
    children: Snippet;
  } = $props();
</script>

<section class="card" data-padding={padding} data-variant={variant}>
  {#if title || subtitle || actions}
    <header>
      <div class="head-text">
        {#if title}<h3>{title}</h3>{/if}
        {#if subtitle}<p class="sub">{subtitle}</p>{/if}
      </div>
      {#if actions}<div class="actions">{@render actions()}</div>{/if}
    </header>
  {/if}
  <div class="body">{@render children()}</div>
</section>

<style>
  .card {
    background: var(--bg);
    border-radius: var(--r-1);
    overflow: hidden;
  }
  .card[data-variant='default'],
  .card[data-variant='bordered'] {
    border: 1px solid var(--line);
  }
  .card[data-variant='elevated'] {
    border: 1px solid var(--line-2);
    background: var(--bg-1);
    box-shadow: var(--shadow-pop);
  }
  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-5);
    padding: var(--s-5) var(--s-6) 0;
    border-bottom: 1px solid var(--line);
    margin-bottom: var(--s-5);
    padding-bottom: var(--s-5);
  }
  h3 {
    margin: 0;
    font-family: var(--f-sans);
    font-size: var(--t-md);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tr-tight);
    color: var(--fg);
  }
  .sub {
    margin: var(--s-2) 0 0;
    font-family: var(--f-mono);
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: var(--tr-wide);
    color: var(--fg-3);
  }
  .actions {
    display: flex;
    gap: var(--s-3);
    flex-shrink: 0;
  }

  .card[data-padding='none'] .body {
    padding: 0;
  }
  .card[data-padding='sm'] .body {
    padding: var(--s-5);
  }
  .card[data-padding='md'] .body {
    padding: var(--s-6);
  }
  .card[data-padding='lg'] .body {
    padding: var(--s-7);
  }
</style>
