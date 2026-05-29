<script lang="ts">
  // Inline page-level alert. Distinct from <Toast> (transient, top-right
  // queue) and from <Modal> (blocking). Use when the message belongs to
  // a specific part of the page and must stay until acknowledged or fixed.

  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';
  import { Info, AlertTriangle, CircleAlert, CircleCheck, X } from '@lucide/svelte';

  type Kind = 'info' | 'success' | 'warn' | 'error';

  let {
    kind = 'info',
    title,
    dismissible = false,
    ondismiss,
    children,
    actions,
  }: {
    kind?: Kind;
    title?: string;
    dismissible?: boolean;
    ondismiss?: () => void;
    children?: Snippet;
    actions?: Snippet;
  } = $props();

  const icon = $derived(
    { info: Info, success: CircleCheck, warn: AlertTriangle, error: CircleAlert }[kind],
  );

  const role = $derived(kind === 'error' ? 'alert' : 'status');
</script>

<aside class="banner" data-kind={kind} {role}>
  <span class="icon"><Icon {icon} size="md" /></span>
  <div class="body">
    {#if title}<strong>{title}</strong>{/if}
    {#if children}<div class="text">{@render children()}</div>{/if}
  </div>
  {#if actions}<div class="actions">{@render actions()}</div>{/if}
  {#if dismissible}
    <button class="dismiss" type="button" aria-label="Dismiss" onclick={() => ondismiss?.()}>
      <Icon icon={X} size="sm" />
    </button>
  {/if}
</aside>

<style>
  /* Cartography banner: tone fill, hairline border in the matching tone,
     no rounded corners. The left edge isn't a thick coloured bar — that
     reads as "alert UI" rather than "designed system". Tone comes through
     the icon + tinted bg + thin border + heading colour. */
  .banner {
    display: flex;
    align-items: flex-start;
    gap: var(--s-5);
    padding: var(--s-5) var(--s-6);
    border-radius: var(--r-1);
    border: 1px solid transparent;
  }
  .banner[data-kind='info'] {
    background: var(--info-soft);
    border-color: rgba(106, 184, 255, 0.3);
  }
  .banner[data-kind='success'] {
    background: var(--ok-soft);
    border-color: rgba(108, 227, 168, 0.3);
  }
  .banner[data-kind='warn'] {
    background: var(--warn-soft);
    border-color: rgba(242, 178, 63, 0.3);
  }
  .banner[data-kind='error'] {
    background: var(--crit-soft);
    border-color: rgba(255, 89, 69, 0.3);
  }

  .icon {
    flex-shrink: 0;
    margin-top: 2px;
  }
  .banner[data-kind='info'] .icon {
    color: var(--info);
  }
  .banner[data-kind='success'] .icon {
    color: var(--ok);
  }
  .banner[data-kind='warn'] .icon {
    color: var(--warn);
  }
  .banner[data-kind='error'] .icon {
    color: var(--crit);
  }

  .body {
    flex: 1;
    min-width: 0;
  }
  strong {
    display: block;
    font-size: var(--t-base);
    font-weight: var(--weight-medium);
    color: var(--fg);
  }
  .text {
    margin-top: var(--s-2);
    font-size: var(--t-sm);
    color: var(--fg-1);
    line-height: 1.5;
  }

  .actions {
    display: flex;
    gap: var(--s-3);
    align-items: center;
    flex-shrink: 0;
  }

  .dismiss {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    color: var(--fg-3);
    padding: var(--s-2);
    border-radius: var(--r-1);
    flex-shrink: 0;
    transition:
      background var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out);
  }
  .dismiss:hover {
    background: var(--bg-2);
    color: var(--fg);
  }
</style>
