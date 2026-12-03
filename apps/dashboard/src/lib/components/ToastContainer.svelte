<script lang="ts">
  import { toast } from '#lib/stores/toast.svelte';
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
  /* Cartography toast — hairline panel, sharp corners, tone-tinted bg.
     The whole panel takes the tone (no thick left bar): tone-bg +
     matching hairline border + tone-coloured icon glyph. */
  .region {
    position: fixed;
    top: calc(var(--mission-h) + var(--s-5));
    right: var(--s-5);
    display: flex;
    flex-direction: column;
    gap: var(--s-3);
    z-index: var(--z-toast);
    pointer-events: none;
    max-width: 360px;
  }
  .toast {
    display: flex;
    align-items: flex-start;
    gap: var(--s-4);
    padding: var(--s-4) var(--s-5);
    background: var(--bg-1);
    border: 1px solid var(--line-3);
    border-radius: var(--r-1);
    box-shadow: var(--shadow-pop);
    pointer-events: auto;
    animation: helm-slide-up var(--d-base) var(--ease-out);
  }

  .toast[data-kind='info'] {
    background: var(--info-soft);
    border-color: rgba(106, 184, 255, 0.4);
  }
  .toast[data-kind='success'] {
    background: var(--ok-soft);
    border-color: rgba(108, 227, 168, 0.4);
  }
  .toast[data-kind='warn'] {
    background: var(--warn-soft);
    border-color: rgba(242, 178, 63, 0.4);
  }
  .toast[data-kind='error'],
  .toast[data-kind='critical'] {
    background: var(--crit-soft);
    border-color: rgba(255, 89, 69, 0.4);
  }

  .text {
    flex: 1;
    min-width: 0;
  }
  strong {
    display: block;
    color: var(--fg);
    font-family: var(--f-sans);
    font-size: var(--t-base);
    font-weight: var(--weight-medium);
  }
  p {
    margin: var(--s-2) 0 0;
    color: var(--fg-1);
    font-size: var(--t-sm);
    line-height: 1.4;
  }
  .close {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    color: var(--fg-3);
    padding: 0 var(--s-2);
    font-family: var(--f-mono);
    font-size: 13px;
    line-height: 1;
    border-radius: var(--r-1);
    transition: color var(--d-fast) var(--ease-out);
  }
  .close:hover {
    color: var(--fg);
  }

  @media (prefers-reduced-motion: reduce) {
    .toast {
      animation: none;
    }
  }
</style>
