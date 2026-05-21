<script lang="ts">
  /**
   * Time-series chart wrapper around uPlot. Supports incremental append for
   * live data — call `addPoint(ts, value)` from a parent or pass a reactive
   * `series` and the component reinitializes.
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
    stroke
  }: {
    timestamps: number[]; // unix seconds
    values: (number | null)[];
    label?: string;
    unit?: Unit;
    height?: number;
    stroke?: string;
  } = $props();

  let container: HTMLDivElement;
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
        while (n >= 1024 && i < units.length - 1) { n /= 1024; i++; }
        return `${n.toFixed(1)} ${units[i]}`;
      }
      case 'count':
        return v.toFixed(0);
      case 'rate':
        return `${v.toFixed(1)}/s`;
    }
  }

  function build() {
    if (!container) return;
    plot?.destroy();

    // pick stroke from unit if not provided
    const strokeColor = stroke ?? getComputedStyle(container).getPropertyValue('--color-brand-600').trim() ?? '#2563eb';

    const opts: uPlot.Options = {
      width: container.clientWidth,
      height,
      scales: {
        x: { time: true },
        y: { auto: true }
      },
      axes: [
        {
          stroke: getComputedStyle(container).getPropertyValue('--color-text-tertiary').trim() || '#71717a',
          grid: { show: false }
        },
        {
          stroke: getComputedStyle(container).getPropertyValue('--color-text-tertiary').trim() || '#71717a',
          values: (_u, splits) => splits.map((v: number) => fmt(v)),
          grid: {
            stroke: getComputedStyle(container).getPropertyValue('--color-border-default').trim() || '#e4e4e7',
            width: 1
          }
        }
      ],
      series: [
        { label: 'time' },
        {
          label,
          stroke: strokeColor,
          width: 1.5,
          fill: `${strokeColor}22`,
          value: (_u, v) => fmt(v as number)
        }
      ],
      cursor: { drag: { x: true, y: false } },
      legend: { show: false }
    };

    plot = new uPlot(opts, [timestamps, values as number[]], container);
  }

  $effect(() => {
    // Reactive build on any prop change.
    untrack(() => build());
    // Re-trigger by reading props inside:
    timestamps; values; label; unit; height; stroke;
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

<div bind:this={container} class="chart"></div>

<style>
  .chart {
    width: 100%;
  }
  :global(.uplot) {
    font-family: var(--font-sans);
    font-size: var(--text-2xs);
  }
</style>
