<script lang="ts">
  import Sparkline from './Sparkline.svelte';

  /**
   * Index-numbered KPI cell — used in the Fleet vitals band and the
   * Alerts severity tiles. Big numeric value, small label, optional
   * sub-line, optional trailing sparkline. Tone drives both the value
   * colour and the sparkline stroke.
   *
   * The bracket index ([01], [02], …) lives in the top-right corner —
   * a cartographic "cell coordinate" stamp.
   */
  type Tone = 'ok' | 'warn' | 'crit';

  let {
    label,
    value,
    max,
    tone,
    sub,
    spark,
    index,
  }: {
    label: string;
    value: number | string;
    max?: number;
    tone?: Tone;
    sub?: string;
    spark?: number[];
    index?: string;
  } = $props();

  const valColor = $derived(
    tone === 'ok'
      ? 'var(--ok)'
      : tone === 'warn'
        ? 'var(--warn)'
        : tone === 'crit'
          ? 'var(--crit)'
          : 'var(--fg)',
  );
</script>

<div class="cell">
  {#if index}<span class="stamp idx">[{index}]</span>{/if}
  <span class="lbl">{label}</span>
  <div class="value" style:color={valColor}>
    {value}
    {#if max != null}<span class="value-max">/{max}</span>{/if}
  </div>
  {#if sub}<div class="sub mono">{sub}</div>{/if}
  {#if spark && spark.length > 1}
    <div class="spark">
      <Sparkline data={spark} {tone} height={28} gridded={false} />
    </div>
  {/if}
</div>

<style>
  .cell {
    position: relative;
    padding: var(--s-6) var(--s-6);
    border-right: 1px solid var(--line);
    background: var(--bg);
    overflow: hidden;
  }
  .cell:last-child {
    border-right: none;
  }
  .idx {
    position: absolute;
    top: var(--s-4);
    right: var(--s-5);
    color: var(--fg-4);
  }
  .lbl {
    font-family: var(--f-mono);
    font-size: var(--t-2xs);
    font-weight: var(--weight-medium);
    text-transform: uppercase;
    letter-spacing: var(--tr-wider);
    color: var(--fg-3);
  }
  .value {
    /* Hero numerals: the cartography type spec reserves the display face
       (Space Grotesk) for these, not mono. Tabular figures keep live values
       from jittering as they tick. */
    font-family: var(--f-display);
    font-feature-settings: 'tnum';
    font-variant-numeric: tabular-nums;
    font-size: var(--t-3xl);
    font-weight: var(--weight-semibold);
    line-height: 1;
    letter-spacing: var(--tr-tight);
    margin-top: var(--s-4);
    display: flex;
    align-items: baseline;
    gap: var(--s-3);
  }
  .value-max {
    font-size: var(--t-base);
    color: var(--fg-3);
  }
  .sub {
    margin-top: var(--s-3);
    font-size: var(--t-xs);
    color: var(--fg-3);
    letter-spacing: var(--tr-wide);
    text-transform: uppercase;
  }
  .spark {
    height: 28px;
    margin: var(--s-5) calc(-1 * var(--s-1)) 0;
  }
</style>
