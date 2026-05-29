<script lang="ts">
  let { keys }: { keys: string[] } = $props();
</script>

<span class="kbd">
  {#each keys as k, i (i)}
    <kbd>{k}</kbd>{#if i < keys.length - 1}<span class="plus" aria-hidden="true">+</span>{/if}
  {/each}
</span>

<style>
  .kbd {
    display: inline-flex;
    align-items: center;
    gap: 2px;
  }
  kbd {
    display: inline-block;
    min-width: 18px;
    height: 18px;
    line-height: 16px;
    padding: 0 4px;
    border: var(--border-width) solid var(--color-border-default);
    border-bottom-width: 2px;
    border-radius: var(--radius-sm);
    background: var(--color-bg-subtle);
    color: var(--color-text-secondary);
    font-family: var(--font-mono);
    font-size: var(--text-2xs);
    text-align: center;
  }
  .plus {
    color: var(--color-text-tertiary);
    font-size: var(--text-2xs);
  }
</style>
