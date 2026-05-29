<script lang="ts">
  /**
   * Severity tile for the Alerts screen — index-numbered KPI cell that
   * doubles as a filter toggle. Same visual rhythm as <Vital>, but the
   * value colour reflects the "filtered" state instead of always tracking
   * the metric's tone.
   *
   * Click toggles the tile; the parent owns the visible-set state.
   */
  type Tone = 'crit' | 'warn' | 'info';

  let {
    label,
    count,
    tone,
    index,
    on,
    onclick,
  }: {
    label: string;
    count: number;
    tone: Tone;
    index: string;
    on: boolean;
    onclick: () => void;
  } = $props();

  const color = $derived(
    tone === 'crit' ? 'var(--crit)' : tone === 'warn' ? 'var(--warn)' : 'var(--info)',
  );
</script>

<button class="tile" data-on={on} {onclick} type="button">
  <span class="stamp tile-idx">[{index}]</span>
  <div class="tile-head">
    <span class="tile-swatch" style:background={color} style:opacity={on ? 1 : 0.3}></span>
    <span class="lbl" style:color={on ? 'var(--fg-1)' : 'var(--fg-2)'}>{label}</span>
  </div>
  <div class="tile-value mono" style:color={on ? color : 'var(--fg-2)'}>{count}</div>
  <span class="num tile-sub">{on ? 'shown' : 'filtered'}</span>
</button>

<style>
  .tile {
    position: relative;
    padding: var(--s-6) var(--s-6);
    background: transparent;
    border: none;
    border-right: 1px solid var(--line);
    cursor: pointer;
    text-align: left;
    display: flex;
    flex-direction: column;
    gap: 10px;
    transition: background var(--d-fast) var(--ease-out);
  }
  .tile:last-child {
    border-right: none;
  }
  .tile[data-on='true'] {
    background: var(--bg-1);
  }
  .tile-idx {
    position: absolute;
    top: var(--s-4);
    right: var(--s-5);
    color: var(--fg-4);
  }
  .tile-head {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .tile-swatch {
    display: inline-block;
    width: 8px;
    height: 8px;
  }
  .tile-value {
    font-size: var(--t-3xl);
    font-weight: var(--weight-medium);
    font-variant-numeric: tabular-nums;
    line-height: 1;
  }
  .tile-sub {
    font-size: 11px;
    color: var(--fg-3);
  }
</style>
