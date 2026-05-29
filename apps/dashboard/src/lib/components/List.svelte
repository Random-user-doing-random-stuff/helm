<script lang="ts">
  import type { Snippet } from 'svelte';

  /**
   * Container for repeating <ListItem> children of the same kind. A
   * hairline frame around the lot; rows divide each other via the
   * item's `border-top` (the last row therefore has no trailing line).
   *
   * Use for things like:
   *   - the alert-rule list
   *   - the user / scripts listing
   *   - any repeating navigational rows
   * NOT a substitute for Card; if you're rendering one heterogeneous
   * block (a chart, a panel, a form), use Card.
   */
  let {
    children,
  }: {
    children: Snippet;
  } = $props();
</script>

<div class="list" role="list">
  {@render children()}
</div>

<style>
  .list {
    border: 1px solid var(--line);
    display: flex;
    flex-direction: column;
  }
</style>
