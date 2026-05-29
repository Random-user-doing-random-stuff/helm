<script lang="ts">
  import Sparkline from './Sparkline.svelte';
  import MetricBar from './MetricBar.svelte';

  /**
   * Hero-sized metric cell used on the device-detail Overview tab. Big
   * mono-tabular value with unit, sparkline of the historical window,
   * −Nm / now caption underneath. When there's no history (under two
   * samples), falls back to a single MetricBar so the cell never looks
   * empty.
   */
  type Tone = 'ok' | 'warn' | 'crit';

  let {
    label,
    value,
    unit,
    tone,
    hist,
    windowLabel,
  }: {
    label: string;
    value: number | null;
    unit: string;
    tone: Tone;
    hist: number[];
    windowLabel: string;
  } = $props();

  const color = $derived(
    tone === 'ok' ? 'var(--ok)' : tone === 'warn' ? 'var(--warn)' : 'var(--crit)',
  );
</script>

<div class="bigm">
  <div class="bigm-head">
    <span class="lbl">{label}</span>
    <span class="bigm-value mono" style:color={value == null ? 'var(--fg-3)' : color}>
      {value == null ? '—' : Math.round(value)}{#if value != null}<span class="bigm-unit"
          >{unit}</span
        >{/if}
    </span>
  </div>
  <div class="bigm-spark">
    {#if hist.length > 1}
      <Sparkline data={hist} {tone} height={40} />
    {:else}
      <MetricBar value={value == null ? null : Math.round(value)} {tone} ticked={false} />
    {/if}
  </div>
  <div class="bigm-foot num">
    <span>−{windowLabel}</span>
    <span>now</span>
  </div>
</div>

<style>
  .bigm {
    padding: var(--s-5) var(--s-6);
    border-right: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .bigm:last-child {
    border-right: none;
  }
  .bigm-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }
  .bigm-value {
    font-size: var(--t-2xl);
    font-feature-settings: 'tnum';
    font-variant-numeric: tabular-nums;
    line-height: 1;
  }
  .bigm-unit {
    font-size: 12px;
    color: var(--fg-3);
    margin-left: 2px;
  }
  .bigm-spark {
    height: 40px;
  }
  .bigm-foot {
    display: flex;
    justify-content: space-between;
    font-size: 9px;
    color: var(--fg-4);
    text-transform: uppercase;
    letter-spacing: var(--tr-wide);
  }
  .lbl {
    font-family: var(--f-mono);
    font-size: var(--t-2xs);
    font-weight: var(--weight-medium);
    text-transform: uppercase;
    letter-spacing: var(--tr-wider);
    color: var(--fg-2);
  }
</style>
