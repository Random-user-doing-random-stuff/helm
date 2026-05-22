<script lang="ts">
  // Layout primitive that pairs a label + control + optional helper/error.
  // Use inside <Form> snippets.

  import type { Snippet } from 'svelte';

  let {
    label,
    hint,
    error,
    required = false,
    children
  }: {
    label: string;
    hint?: string;
    error?: string;
    required?: boolean;
    children: Snippet;
  } = $props();
</script>

<!--
  The <label> wraps the control directly, which is the spec-blessed way to
  implicitly associate them — no `for` / `id` plumbing required from the
  caller. Svelte's a11y lint doesn't see the wrapped control through the
  snippet boundary, so we silence it for this single line.
-->
<!-- svelte-ignore a11y_label_has_associated_control -->
<label class="field">
  <span class="label-text">
    {label}
    {#if required}<span class="req" aria-hidden="true">*</span>{/if}
  </span>
  <div class="control">
    {@render children()}
  </div>
  {#if error}
    <p class="helper error" role="alert">{error}</p>
  {:else if hint}
    <p class="helper">{hint}</p>
  {/if}
</label>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .label-text {
    font-size: var(--text-xs);
    color: var(--color-text-secondary);
    font-weight: var(--weight-medium);
  }
  .req { color: var(--color-status-critical); margin-left: 2px; }
  .control > :global(*) { width: 100%; }
  .helper {
    margin: 0;
    font-size: var(--text-xs);
    color: var(--color-text-tertiary);
  }
  .helper.error { color: var(--color-status-critical); }
</style>
