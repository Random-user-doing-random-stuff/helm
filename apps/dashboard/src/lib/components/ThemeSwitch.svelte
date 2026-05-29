<script lang="ts">
  import { theme, type Theme } from '$lib/stores/theme.svelte';
  import Icon from './Icon.svelte';
  import { Sun, Moon, Monitor } from '@lucide/svelte';

  const options: { value: Theme; label: string; icon: typeof Sun }[] = [
    { value: 'light', label: 'Light', icon: Sun },
    { value: 'dark', label: 'Dark', icon: Moon },
    { value: 'system', label: 'System', icon: Monitor },
  ];
</script>

<div role="radiogroup" aria-label="Theme" class="seg">
  {#each options as o (o.value)}
    <button
      type="button"
      role="radio"
      aria-checked={theme.current === o.value}
      class="opt"
      data-active={theme.current === o.value}
      onclick={() => theme.set(o.value)}
      title={o.label}
    >
      <Icon icon={o.icon} size="sm" label={o.label} />
      <span>{o.label}</span>
    </button>
  {/each}
</div>

<style>
  .seg {
    display: inline-flex;
    background: var(--color-bg-subtle);
    border-radius: var(--radius-md);
    padding: 2px;
    gap: 2px;
  }
  .opt {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-1) var(--space-3);
    border-radius: var(--radius-sm);
    font-size: var(--text-xs);
    color: var(--color-text-secondary);
    transition:
      background var(--duration-fast),
      color var(--duration-fast);
  }
  .opt:hover {
    color: var(--color-text-primary);
  }
  .opt[data-active='true'] {
    background: var(--color-bg-surface);
    color: var(--color-text-primary);
    box-shadow: var(--shadow-xs);
  }
</style>
