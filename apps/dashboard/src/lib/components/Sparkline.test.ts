import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/svelte';
import Sparkline from './Sparkline.svelte';

describe('<Sparkline>', () => {
  it('renders an svg path with one M command and (n-1) L commands', () => {
    const { container } = render(Sparkline, { props: { data: [1, 2, 3, 4] } });
    const d = container.querySelector('path')?.getAttribute('d') ?? '';
    expect(d.match(/M/g)).toHaveLength(1);
    expect(d.match(/L/g)).toHaveLength(3);
  });

  it('sizes the svg viewBox by width/height props', () => {
    // Cartography sparkline is responsive — it sets viewBox + a CSS
    // height, not raw width/height attributes, so we assert on the
    // viewBox which is the contract callers depend on.
    const { container } = render(Sparkline, {
      props: { data: [1, 2, 3], width: 80, height: 16 },
    });
    const svg = container.querySelector('svg')!;
    expect(svg.getAttribute('viewBox')).toBe('0 0 80 16');
  });

  it('renders no path when data has fewer than two points', () => {
    const { container } = render(Sparkline, { props: { data: [] } });
    expect(container.querySelector('path')).toBeNull();
  });

  it('flat input renders a flat line (no NaNs)', () => {
    const { container } = render(Sparkline, { props: { data: [5, 5, 5] } });
    const d = container.querySelector('path')?.getAttribute('d') ?? '';
    expect(d).not.toContain('NaN');
    expect(d.length).toBeGreaterThan(0);
  });

  it('legacy `values` prop still works', () => {
    // Existing callers across older pages pass `values=`; the
    // cartography rewrite keeps the alias so they don't break.
    const { container } = render(Sparkline, { props: { values: [1, 2, 3] } });
    const d = container.querySelector('path')?.getAttribute('d') ?? '';
    expect(d).toMatch(/^M/);
  });

  it('draws a trailing dot at the last data point', () => {
    const { container } = render(Sparkline, { props: { data: [1, 2, 3] } });
    expect(container.querySelector('circle')).toBeInTheDocument();
  });
});
