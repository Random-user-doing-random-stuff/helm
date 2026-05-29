<script lang="ts">
  /**
   * Cartography sparkline. Hairline stroke, no fill, optional minimal
   * grid (a dashed mid-line + two side rules to feel like a chart),
   * a single trailing dot at the rightmost point.
   *
   * Two API shapes supported:
   *   - `data` (new) — preferred by cartography callers
   *   - `values` (legacy) — kept so older pages keep rendering
   *
   * Tone drives the stroke colour; `stroke` overrides explicitly.
   */
  type Tone = 'ok' | 'warn' | 'crit' | 'info' | 'accent';

  let {
    data,
    values,
    width = 200,
    height = 32,
    stroke,
    tone = 'ok',
    gridded = true,
  }: {
    data?: number[];
    values?: number[];
    width?: number;
    height?: number;
    stroke?: string;
    tone?: Tone;
    gridded?: boolean;
  } = $props();

  const series = $derived(data ?? values ?? []);

  const toneColor = $derived(
    stroke ??
      (tone === 'ok'
        ? 'var(--ok)'
        : tone === 'warn'
          ? 'var(--warn)'
          : tone === 'crit'
            ? 'var(--crit)'
            : tone === 'info'
              ? 'var(--info)'
              : tone === 'accent'
                ? 'var(--accent)'
                : 'var(--fg-2)'),
  );

  const computed = $derived.by(() => {
    if (series.length < 2) return { path: '', last: null as null | [number, number] };
    const min = Math.min(...series);
    const max = Math.max(...series);
    const range = Math.max(1, max - min);
    const w = width,
      h = height;
    const points: [number, number][] = series.map((v, i) => {
      const x = (i / (series.length - 1)) * w;
      const y = h - ((v - min) / range) * (h - 4) - 2;
      return [x, y];
    });
    const path = points
      .map(([x, y], i) => `${i === 0 ? 'M' : 'L'}${x.toFixed(1)},${y.toFixed(1)}`)
      .join(' ');
    return { path, last: points[points.length - 1] };
  });
</script>

<svg
  viewBox="0 0 {width} {height}"
  preserveAspectRatio="none"
  style:width="100%"
  style:height="{height}px"
  style:display="block"
  style:color={toneColor}
  style:overflow="visible"
  aria-hidden="true"
>
  {#if gridded}
    <line
      x1="0"
      y1={height / 2}
      x2={width}
      y2={height / 2}
      stroke="var(--line)"
      stroke-width="0.5"
      stroke-dasharray="2 2"
    />
    <line x1="0" y1="0" x2="0" y2={height} stroke="var(--line)" stroke-width="0.5" />
    <line x1={width} y1="0" x2={width} y2={height} stroke="var(--line)" stroke-width="0.5" />
  {/if}

  {#if computed.path}
    <path
      d={computed.path}
      fill="none"
      stroke="currentColor"
      stroke-width="1.25"
      stroke-linecap="square"
      stroke-linejoin="miter"
    />
  {/if}
  {#if computed.last}
    <circle cx={computed.last[0]} cy={computed.last[1]} r="2" fill="currentColor" />
  {/if}
</svg>
