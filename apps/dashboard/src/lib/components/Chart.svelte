<script lang="ts">
  /**
   * Time-series chart wrapper around uPlot. Renders a single series with
   * a crosshair on hover + a floating tooltip showing the value under
   * the cursor.
   */
  import { onMount, onDestroy, untrack } from 'svelte';
  import uPlot from 'uplot';
  import 'uplot/dist/uPlot.min.css';

  type Unit = 'pct' | 'temp' | 'bytes' | 'count' | 'rate';

  let {
    timestamps,
    values,
    label = 'value',
    unit = 'pct' as Unit,
    height = 160,
    stroke,
  }: {
    timestamps: number[]; // unix seconds
    values: (number | null)[];
    label?: string;
    unit?: Unit;
    height?: number;
    stroke?: string;
  } = $props();

  let container: HTMLDivElement;
  let tooltipEl: HTMLDivElement;
  let plot: uPlot | null = null;

  function fmt(v: number | null): string {
    if (v == null || Number.isNaN(v)) return '—';
    switch (unit) {
      case 'pct':
        return `${v.toFixed(1)}%`;
      case 'temp':
        return `${v.toFixed(0)}°C`;
      case 'bytes': {
        const units = ['B', 'KB', 'MB', 'GB', 'TB'];
        let i = 0;
        let n = v;
        while (n >= 1024 && i < units.length - 1) {
          n /= 1024;
          i++;
        }
        return `${n.toFixed(1)} ${units[i]}`;
      }
      case 'count':
        return v.toFixed(0);
      case 'rate':
        return `${v.toFixed(1)}/s`;
    }
  }

  function fmtTime(unixSec: number): string {
    const d = new Date(unixSec * 1000);
    // Compact local time + seconds; date if older than today.
    const today = new Date();
    const sameDay =
      d.getFullYear() === today.getFullYear() &&
      d.getMonth() === today.getMonth() &&
      d.getDate() === today.getDate();
    const time = d.toLocaleTimeString(undefined, {
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
    });
    return sameDay ? time : `${d.toLocaleDateString()} ${time}`;
  }

  function cssVar(name: string, fallback: string): string {
    if (!container) return fallback;
    return getComputedStyle(container).getPropertyValue(name).trim() || fallback;
  }

  function build() {
    if (!container) return;
    plot?.destroy();

    // Fallbacks here only matter if a CSS var fails to resolve (e.g. the
    // component renders before the stylesheet is in. Keep them aligned with
    // the current token defaults so the chart never looks "off-brand"
    // momentarily.
    const strokeColor = stroke ?? cssVar('--color-brand-600', '#3b48e0');
    const axisColor = cssVar('--color-text-tertiary', '#6e7280');
    const gridColor = cssVar('--color-border-default', '#e4e4e9');

    const opts: uPlot.Options = {
      width: container.clientWidth,
      height,
      scales: {
        x: { time: true },
        y: { auto: true },
      },
      axes: [
        { stroke: axisColor, grid: { show: false } },
        {
          stroke: axisColor,
          values: (_u, splits) => splits.map((v: number) => fmt(v)),
          grid: { stroke: gridColor, width: 1 },
        },
      ],
      series: [
        { label: 'time' },
        {
          label,
          stroke: strokeColor,
          width: 1.5,
          fill: `${strokeColor}22`,
          points: { show: false }, // we draw our own via cursor
        },
      ],
      cursor: {
        // Vertical crosshair on hover; native uPlot point marker.
        x: true,
        y: false,
        drag: { x: true, y: false },
        points: { show: true, size: 6, stroke: strokeColor, fill: strokeColor },
      },
      legend: { show: false },
      hooks: {
        setCursor: [
          (u) => {
            if (!tooltipEl) return;
            const idx = u.cursor.idx;
            if (idx == null || idx < 0 || idx >= timestamps.length) {
              tooltipEl.style.display = 'none';
              return;
            }
            const ts = timestamps[idx];
            const val = values[idx];
            tooltipEl.style.display = 'block';
            // uplot owns this overlay node; Svelte renders nothing into it, so
            // writing innerHTML here can't desync the Svelte-managed DOM.
            // eslint-disable-next-line svelte/no-dom-manipulating
            tooltipEl.innerHTML =
              `<span class="t">${fmtTime(ts)}</span>` +
              `<span class="v">${fmt(val as number | null)}</span>`;

            // Position next to the cursor, clamped within the container.
            const cw = container.clientWidth;
            const tw = tooltipEl.offsetWidth || 120;
            const left = Math.min(cw - tw - 8, Math.max(8, (u.cursor.left ?? 0) + 12));
            const top = Math.max(4, (u.cursor.top ?? 0) - 36);
            tooltipEl.style.transform = `translate(${left}px, ${top}px)`;
          },
        ],
      },
    };

    plot = new uPlot(opts, [timestamps, values as number[]], container);
  }

  $effect(() => {
    untrack(() => build());
    // Touch every input so the effect re-runs when any changes; build() is
    // untracked above so it can freely read/write plot state without looping.
    // One sequence expression (not six statements) so prettier keeps it on a
    // single line and the disable below covers all of it.
    // eslint-disable-next-line @typescript-eslint/no-unused-expressions
    (timestamps, values, label, unit, height, stroke);
  });

  onMount(() => {
    build();
    const ro = new ResizeObserver(() => {
      if (plot && container) plot.setSize({ width: container.clientWidth, height });
    });
    ro.observe(container);
    return () => ro.disconnect();
  });

  onDestroy(() => plot?.destroy());
</script>

<div bind:this={container} class="chart">
  <div bind:this={tooltipEl} class="tooltip" aria-hidden="true"></div>
</div>

<style>
  .chart {
    width: 100%;
    position: relative;
  }
  :global(.uplot) {
    font-family: var(--font-sans);
    font-size: var(--text-2xs);
  }
  /* Cursor crosshair line — pick up dark/light from tokens. */
  :global(.u-cursor-x) {
    border-left-color: var(--color-border-strong) !important;
  }

  .tooltip {
    position: absolute;
    top: 0;
    left: 0;
    pointer-events: none;
    display: none; /* toggled to 'block' by the cursor hook */
    background: var(--color-text-primary);
    color: var(--color-text-inverse);
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-sm);
    box-shadow: var(--shadow-md);
    font-size: var(--text-xs);
    line-height: 1.3;
    white-space: nowrap;
    z-index: var(--z-popover);
  }
  .tooltip :global(.t) {
    color: var(--color-text-inverse);
    opacity: 0.7;
    font-family: var(--font-mono);
    font-size: var(--text-2xs);
    display: block;
  }
  .tooltip :global(.v) {
    color: var(--color-text-inverse);
    font-weight: var(--weight-semibold);
    font-variant-numeric: tabular-nums;
    display: block;
  }
</style>
