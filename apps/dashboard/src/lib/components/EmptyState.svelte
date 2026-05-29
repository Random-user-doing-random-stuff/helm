<script lang="ts">
  import type { Component, Snippet } from 'svelte';
  import Icon from './Icon.svelte';

  let {
    icon,
    title,
    description,
    actions,
  }: {
    icon?: Component<{ size?: number; color?: string; strokeWidth?: number }>;
    title: string;
    description?: string;
    actions?: Snippet;
  } = $props();
</script>

<div class="empty">
  {#if icon}
    <div class="icon"><Icon {icon} size="xl" /></div>
  {/if}
  <h3>{title}</h3>
  {#if description}<p>{description}</p>{/if}
  {#if actions}<div class="actions">{@render actions()}</div>{/if}
</div>

<style>
  .empty {
    text-align: center;
    padding: var(--space-12) var(--space-6);
    color: var(--color-text-secondary);
  }
  .icon {
    color: var(--color-text-tertiary);
    margin-bottom: var(--space-3);
    display: flex;
    justify-content: center;
  }
  h3 {
    margin: 0 0 var(--space-2);
    font-size: var(--text-md);
    font-weight: var(--weight-semibold);
    color: var(--color-text-primary);
  }
  p {
    margin: 0 0 var(--space-4);
    font-size: var(--text-sm);
    max-width: 360px;
    margin-left: auto;
    margin-right: auto;
  }
  .actions {
    display: flex;
    gap: var(--space-2);
    justify-content: center;
  }
</style>
