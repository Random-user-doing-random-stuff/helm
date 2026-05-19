<script lang="ts">
  type Kind = 'cpu' | 'mem' | 'disk' | 'temp';

  let {
    value,
    kind,
    thresholds,
    showValue = true
  }: {
    value: number;
    kind: Kind;
    thresholds?: { warn: number; crit: number };
    showValue?: boolean;
  } = $props();

  const defaults: Record<Kind, { warn: number; crit: number; max: number; unit: string }> = {
    cpu: { warn: 70, crit: 90, max: 100, unit: '%' },
    mem: { warn: 75, crit: 92, max: 100, unit: '%' },
    disk: { warn: 80, crit: 95, max: 100, unit: '%' },
    temp: { warn: 65, crit: 80, max: 100, unit: '°C' }
  };

  const t = $derived(thresholds ?? defaults[kind]);
  const max = $derived(defaults[kind].max);
  const pct = $derived(Math.min(100, Math.max(0, (value / max) * 100)));
  const state = $derived(
    value >= t.crit ? 'crit' : value >= t.warn ? 'warn' : 'ok'
  );
  const display = $derived(
    `${value.toFixed(kind === 'temp' ? 0 : 1)}${defaults[kind].unit}`
  );
</script>

<div class="gauge" data-state={state}>
  <div class="bar">
    <div class="fill" style:width="{pct}%"></div>
  </div>
  {#if showValue}
    <span class="value mono">{display}</span>
  {/if}
</div>

<style>
  .gauge {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 120px;
  }
  .bar {
    flex: 1;
    height: 6px;
    background: var(--color-bg-muted);
    border-radius: var(--radius-full);
    overflow: hidden;
  }
  .fill {
    height: 100%;
    border-radius: inherit;
    transition: width var(--duration-tick) linear;
  }
  .gauge[data-state='ok'] .fill {
    background: var(--color-metric-ok);
  }
  .gauge[data-state='warn'] .fill {
    background: var(--color-metric-warn);
  }
  .gauge[data-state='crit'] .fill {
    background: var(--color-metric-crit);
  }
  .value {
    font-size: var(--text-xs);
    color: var(--color-text-secondary);
    min-width: 56px;
    text-align: right;
  }
</style>
