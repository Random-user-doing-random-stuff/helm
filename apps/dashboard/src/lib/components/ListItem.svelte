<script lang="ts">
  import type { Snippet } from 'svelte';

  /**
   * Row inside <List>. Three states:
   *   - default  — flat row
   *   - selected — accent-tinted bg + 2px accent bar on the left edge
   *   - muted    — opacity-dimmed (deactivated user, archived script)
   *
   * Optionally interactive: pass `onclick` and the row becomes a
   * focusable button with hover lift. Skipping `onclick` renders an
   * inert div (used for static informational rows).
   */
  type State = 'default' | 'selected' | 'muted';

  let {
    state = 'default',
    onclick,
    children
  }: {
    state?: State;
    onclick?: (e: MouseEvent) => void;
    children: Snippet;
  } = $props();

  const interactive = $derived(!!onclick);
</script>

{#if interactive}
  <button
    type="button"
    class="row"
    data-state={state}
    data-interactive="true"
    onclick={onclick}
  >
    {@render children()}
  </button>
{:else}
  <div class="row" data-state={state} role="listitem">
    {@render children()}
  </div>
{/if}

<style>
  .row {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: var(--s-4) var(--s-6);
    text-align: left;
    background: transparent;
    border: none;
    border-top: 1px solid var(--line);
    color: inherit;
    font: inherit;
    transition: background var(--d-fast) var(--ease-out);
  }
  /* Top-of-stack row shouldn't have a top divider — the wrapping
     <List>'s own border already draws that hairline. */
  .row:first-child { border-top: none; }

  .row[data-interactive='true'] {
    cursor: pointer;
  }
  .row[data-interactive='true']:hover { background: var(--bg-1); }
  .row[data-interactive='true']:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  .row[data-state='selected'] {
    background: var(--accent-soft);
  }
  .row[data-state='selected']::before {
    content: '';
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 2px;
    background: var(--accent);
  }

  .row[data-state='muted'] { opacity: 0.45; }
</style>
