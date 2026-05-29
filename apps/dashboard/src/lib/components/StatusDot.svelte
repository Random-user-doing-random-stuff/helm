<script lang="ts">
  type Status = 'online' | 'degraded' | 'critical' | 'offline' | 'unknown';
  type Size = 'sm' | 'md' | 'lg';

  let {
    status,
    size = 'md',
    pulse,
    label = false,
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
    unknown: 'Unknown',
  };

  const shouldPulse = $derived(pulse ?? status === 'critical');
</script>

<span class="wrap">
  <span class="dot" data-status={status} data-size={size} role="status" aria-label={labels[status]}>
    {#if shouldPulse}<span class="halo" aria-hidden="true"></span>{/if}
  </span>
  {#if label}
    <span class="label">{labels[status]}</span>
  {/if}
</span>

<style>
  /* Cartography status dot.
     - `online` / `degraded` / `critical` / `offline` render as a small
       coloured disc.
     - `unknown` renders as a rotated square ("diamond") — distinct from
       the discs so it reads as "we don't know" rather than "another
       known state".
     - `critical` always shows the helm-pulse halo (unless the caller
       overrides with `pulse={false}`). The halo is a child element
       absolutely positioned, so it can scale without disturbing
       inline-block layout. */

  .wrap {
    display: inline-flex;
    align-items: center;
    gap: var(--s-4);
  }
  .dot {
    position: relative;
    display: inline-block;
    flex-shrink: 0;
    vertical-align: middle;
    border-radius: 50%;
  }
  .dot[data-size='sm'] {
    width: 7px;
    height: 7px;
  }
  .dot[data-size='md'] {
    width: 9px;
    height: 9px;
  }
  .dot[data-size='lg'] {
    width: 12px;
    height: 12px;
  }

  .dot[data-status='online'] {
    background: var(--ok);
  }
  .dot[data-status='degraded'] {
    background: var(--warn);
  }
  .dot[data-status='critical'] {
    background: var(--crit);
  }
  .dot[data-status='offline'] {
    background: var(--neu);
  }

  /* Unknown = diamond. We square the corners and rotate 45deg. */
  .dot[data-status='unknown'] {
    background: var(--info);
    border-radius: 0;
    transform: rotate(45deg);
  }

  .halo {
    position: absolute;
    inset: -4px;
    border-radius: 50%;
    background: currentColor;
    color: var(--crit);
    opacity: 0.25;
    animation: helm-pulse 1.8s var(--ease-out) infinite;
  }
  .label {
    font-size: var(--t-sm);
    color: var(--fg-1);
  }
  @media (prefers-reduced-motion: reduce) {
    .halo {
      animation: none;
      opacity: 0.4;
    }
  }
</style>
