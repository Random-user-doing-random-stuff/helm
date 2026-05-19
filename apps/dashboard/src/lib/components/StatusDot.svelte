<script lang="ts">
  type Status = 'online' | 'degraded' | 'critical' | 'offline' | 'unknown';
  type Size = 'sm' | 'md' | 'lg';

  let {
    status,
    size = 'md',
    pulse,
    label = false
  }: {
    status: Status;
    size?: Size;
    pulse?: boolean;
    label?: boolean;
  } = $props();

  const labels: Record<Status, string> = {
    online: 'Online',
    degraded: 'Degraded',
    critical: 'Critical',
    offline: 'Offline',
    unknown: 'Unknown'
  };

  const shouldPulse = $derived(pulse ?? status === 'critical');
</script>

<span class="wrap">
  <span
    class="dot"
    data-status={status}
    data-size={size}
    class:pulse={shouldPulse}
    role="status"
    aria-label={labels[status]}
  ></span>
  {#if label}
    <span class="label">{labels[status]}</span>
  {/if}
</span>

<style>
  .wrap {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
  .dot {
    display: inline-block;
    border-radius: var(--radius-full);
    flex-shrink: 0;
  }
  .dot[data-size='sm'] {
    width: 8px;
    height: 8px;
  }
  .dot[data-size='md'] {
    width: 10px;
    height: 10px;
  }
  .dot[data-size='lg'] {
    width: 14px;
    height: 14px;
  }
  .dot[data-status='online'] {
    background: var(--color-status-online);
  }
  .dot[data-status='degraded'] {
    background: var(--color-status-degraded);
  }
  .dot[data-status='critical'] {
    background: var(--color-status-critical);
  }
  .dot[data-status='offline'] {
    background: var(--color-status-offline);
  }
  .dot[data-status='unknown'] {
    background: var(--color-status-unknown);
  }
  .pulse {
    animation: pulse 1.6s var(--ease-in-out) infinite;
  }
  .label {
    font-size: var(--text-sm);
    color: var(--color-text-secondary);
  }
  @keyframes pulse {
    0%,
    100% {
      box-shadow: 0 0 0 0 currentColor;
      opacity: 1;
    }
    50% {
      box-shadow: 0 0 0 6px transparent;
      opacity: 0.7;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .pulse {
      animation: none;
      opacity: 0.85;
    }
  }
</style>
