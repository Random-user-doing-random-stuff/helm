<script lang="ts">
  /** Tiny inline SVG sparkline. No deps. */
  let {
    values,
    width = 100,
    height = 24,
    stroke
  }: {
    values: number[];
    width?: number;
    height?: number;
    stroke?: string;
  } = $props();

  const path = $derived.by(() => {
    if (values.length === 0) return '';
    const min = Math.min(...values);
    const max = Math.max(...values);
    const range = max - min || 1;
    const step = width / Math.max(1, values.length - 1);
    return values
      .map((v, i) => {
        const x = i * step;
        const y = height - ((v - min) / range) * height;
        return `${i === 0 ? 'M' : 'L'}${x.toFixed(1)},${y.toFixed(1)}`;
      })
      .join(' ');
  });
</script>

<svg viewBox="0 0 {width} {height}" {width} {height} class="spark" aria-hidden="true">
  <path d={path} fill="none" stroke={stroke ?? 'var(--color-brand-600)'} stroke-width="1.5" />
</svg>

<style>
  .spark { display: inline-block; vertical-align: middle; }
</style>
