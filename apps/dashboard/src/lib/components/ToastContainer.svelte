<script lang="ts">
  import { toast } from '$lib/stores/toast.svelte';
</script>

<div class="region" role="region" aria-label="Notifications" aria-live="polite">
  {#each toast.items as t (t.id)}
    <article
      class="toast"
      data-kind={t.kind}
      role={t.kind === 'error' || t.kind === 'critical' ? 'alert' : 'status'}
    >
      <div class="text">
        <strong>{t.title}</strong>
        {#if t.description}<p>{t.description}</p>{/if}
      </div>
      <button class="close" type="button" aria-label="Dismiss" onclick={() => toast.dismiss(t.id)}>
        ✕
      </button>
    </article>
  {/each}
</div>

<style>
  .region {
    position: fixed;
    top: var(--space-4);
    right: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    z-index: var(--z-toast);
    pointer-events: none;
    max-width: 360px;
  }
  .toast {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-3) var(--space-3) var(--space-4);
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-left-width: 3px;
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-md);
    pointer-events: auto;
    animation: slide-in var(--duration-base) var(--ease-out);
  }
  @keyframes slide-in { from { transform: translateX(10px); opacity: 0 } to { transform: none; opacity: 1 } }

  .toast[data-kind='info']     { border-left-color: var(--color-brand-600); }
  .toast[data-kind='success']  { border-left-color: var(--color-status-online); }
  .toast[data-kind='warn']     { border-left-color: var(--color-status-degraded); }
  .toast[data-kind='error'],
  .toast[data-kind='critical'] { border-left-color: var(--color-status-critical); }
  .toast[data-kind='critical'] {
    border-left-width: 4px;
    background: var(--color-status-critical-bg);
  }

  .text { flex: 1; min-width: 0; }
  strong {
    display: block;
    color: var(--color-text-primary);
    font-size: var(--text-sm);
    font-weight: var(--weight-semibold);
  }
  p {
    margin: var(--space-1) 0 0;
    color: var(--color-text-secondary);
    font-size: var(--text-xs);
  }
  .close {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    color: var(--color-text-tertiary);
    padding: 0 var(--space-1);
    font-size: var(--text-sm);
  }
  .close:hover { color: var(--color-text-primary); }

  @media (prefers-reduced-motion: reduce) {
    .toast { animation: none; }
  }
</style>
