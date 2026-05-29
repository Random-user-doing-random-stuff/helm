<script lang="ts">
  // Determinate progress bar. Distinct from <MetricGauge> in intent — that
  // is for sustained measurements (CPU %, disk fill); this is for tasks
  // with a known finish (update rollout, file upload, batch operation).

  type Tone = 'brand' | 'success' | 'warn' | 'danger';

  let {
    value,
    max = 100,
    label,
    tone = 'brand',
    showValue = true,
    indeterminate = false,
  }: {
    value: number;
    max?: number;
    label?: string;
    tone?: Tone;
    showValue?: boolean;
    indeterminate?: boolean;
  } = $props();

  const pct = $derived(Math.max(0, Math.min(100, max <= 0 ? 0 : (value / max) * 100)));
  const displayValue = $derived(`${Math.round(pct)}%`);
</script>

<div class="wrap">
  {#if label || showValue}
    <div class="row">
      {#if label}<span class="label">{label}</span>{/if}
      {#if showValue && !indeterminate}<span class="value mono">{displayValue}</span>{/if}
    </div>
  {/if}
  <div
    class="bar"
    data-tone={tone}
    data-indeterminate={indeterminate}
    role="progressbar"
    aria-valuemin="0"
    aria-valuemax={max}
    aria-valuenow={indeterminate ? undefined : value}
    aria-label={label}
  >
    <div class="fill" style:width={indeterminate ? '40%' : `${pct}%`}></div>
  </div>
</div>

<style>
  .wrap {
    display: block;
  }
  .row {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin-bottom: var(--space-1);
  }
  .label {
    font-size: var(--text-sm);
    color: var(--color-text-secondary);
  }
  .value {
    font-size: var(--text-xs);
    color: var(--color-text-tertiary);
    font-variant-numeric: tabular-nums;
  }
  .bar {
    height: 6px;
    background: var(--color-bg-muted);
    border-radius: var(--radius-full);
    overflow: hidden;
    position: relative;
  }
  .fill {
    height: 100%;
    border-radius: inherit;
    transition: width var(--duration-base) var(--ease-out);
  }
  .bar[data-tone='brand'] .fill {
    background: var(--color-brand-600);
  }
  .bar[data-tone='success'] .fill {
    background: var(--color-status-online);
  }
  .bar[data-tone='warn'] .fill {
    background: var(--color-status-degraded);
  }
  .bar[data-tone='danger'] .fill {
    background: var(--color-status-critical);
  }

  .bar[data-indeterminate='true'] .fill {
    animation: slide 1.5s var(--ease-in-out) infinite;
  }
  @keyframes slide {
    0% {
      transform: translateX(-100%);
    }
    100% {
      transform: translateX(250%);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .bar[data-indeterminate='true'] .fill {
      animation: none;
      opacity: 0.6;
    }
  }
</style>
