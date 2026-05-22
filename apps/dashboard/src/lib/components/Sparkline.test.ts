import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/svelte';
import Sparkline from './Sparkline.svelte';

describe('<Sparkline>', () => {
  it('renders an svg path with one M command and (n-1) L commands', () => {
    const { container } = render(Sparkline, { props: { values: [1, 2, 3, 4] } });
    const d = container.querySelector('path')?.getAttribute('d') ?? '';
    expect(d.match(/M/g)).toHaveLength(1);
    expect(d.match(/L/g)).toHaveLength(3);
  });

  it('respects width and height on the svg', () => {
    const { container } = render(Sparkline, {
      props: { values: [1, 2, 3], width: 80, height: 16 }
    });
    const svg = container.querySelector('svg')!;
    expect(svg.getAttribute('width')).toBe('80');
    expect(svg.getAttribute('height')).toBe('16');
    expect(svg.getAttribute('viewBox')).toBe('0 0 80 16');
  });

  it('handles empty input by drawing nothing', () => {
    const { container } = render(Sparkline, { props: { values: [] } });
    expect(container.querySelector('path')?.getAttribute('d')).toBe('');
  });

  it('flat input renders a flat line (no NaNs)', () => {
    const { container } = render(Sparkline, { props: { values: [5, 5, 5] } });
    const d = container.querySelector('path')?.getAttribute('d') ?? '';
    expect(d).not.toContain('NaN');
  });
});
