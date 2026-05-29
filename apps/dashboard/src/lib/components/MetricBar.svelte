<script lang="ts">
  /**
   * Cartography metric bar — 4 px horizontal threshold bar with optional
   * tick marks at 25 / 50 / 75 %. The colour tracks `tone`, which the
   * caller derives from the value vs its thresholds. `value=null` renders
   * an empty bar with an em-dash readout (used when a node is unreachable).
   *
   * Sits between <MetricGauge> (the circular readout) and <ProgressBar>
   * (rollouts) — this one is for *threshold* metrics like CPU %.
   */
  type Tone = 'ok' | 'warn' | 'crit';

  let {
    value,
    max = 100,
    tone,
    label,
    unit = '%',
    showValue = true,
    ticked = true,
  }: {
    value: number | null;
    max?: number;
    tone?: Tone;
    label?: string;
    unit?: string;
    showValue?: boolean;
    ticked?: boolean;
  } = $props();

  const empty = $derived(value == null);
  const pct = $derived(value == null ? 0 : Math.min(100, Math.max(0, (value / max) * 100)));
  const color = $derived(
    tone === 'ok'
      ? 'var(--ok)'
      : tone === 'warn'
        ? 'var(--warn)'
        : tone === 'crit'
          ? 'var(--crit)'
          : 'var(--fg-3)',
  );
</script>

<div class="wrap">
  {#if label}
    <div class="row">
      <span class="lbl">{label}</span>
      {#if showValue}
        <span class="num val" data-empty={empty}>
          {empty ? '—' : `${value}${unit}`}
        </span>
      {/if}
    </div>
  {/if}
  <div class="bar">
    {#if ticked}
      <span class="tick" style:left="25%"></span>
      <span class="tick" style:left="50%"></span>
      <span class="tick" style:left="75%"></span>
    {/if}
    <div class="fill" style:width="{pct}%" style:background={color}></div>
  </div>
</div>

<style>
  .wrap {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
  }
  .row {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }
  .val {
    font-size: var(--t-sm);
    color: var(--fg);
  }
  .val[data-empty='true'] {
    color: var(--fg-3);
  }
  .bar {
    position: relative;
    height: 4px;
    background: var(--bg-3);
    border-radius: 0;
    overflow: hidden;
  }
  .tick {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 1px;
    background: var(--bg);
  }
  .fill {
    height: 100%;
    transition: width 400ms var(--ease-out);
  }
</style>
