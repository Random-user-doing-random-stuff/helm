import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import Badge from './Badge.svelte';

const child = (t: string) => createRawSnippet(() => ({ render: () => t }));

describe('<Badge>', () => {
  it('renders its children', () => {
    const { getByText } = render(Badge, { props: { children: child('prod') } });
    expect(getByText('prod')).toBeInTheDocument();
  });

  it('normalises legacy tone names onto the cartography vocabulary', () => {
    const cases: [string, string][] = [
      ['success', 'ok'],
      ['danger', 'crit'],
      ['neutral', 'neu'],
      ['brand', 'accent'],
    ];
    for (const [legacy, canonical] of cases) {
      const { container } = render(Badge, {
        // eslint-disable-next-line @typescript-eslint/no-explicit-any
        props: { tone: legacy as any, children: child('x') },
      });
      expect(container.querySelector('.badge')).toHaveAttribute('data-tone', canonical);
    }
  });

  it('accepts the cartography tones directly', () => {
    for (const tone of ['ok', 'warn', 'crit', 'info', 'neu', 'accent'] as const) {
      const { container } = render(Badge, {
        props: { tone, children: child('x') },
      });
      expect(container.querySelector('.badge')).toHaveAttribute('data-tone', tone);
    }
  });

  it('exposes size + mono via data attributes', () => {
    const { container } = render(Badge, {
      props: { size: 'sm', mono: false, children: child('x') },
    });
    const el = container.querySelector('.badge')!;
    expect(el).toHaveAttribute('data-size', 'sm');
    expect(el).toHaveAttribute('data-mono', 'false');
  });

  it('defaults to neu / md / mono=true', () => {
    const { container } = render(Badge, { props: { children: child('x') } });
    const el = container.querySelector('.badge')!;
    expect(el).toHaveAttribute('data-tone', 'neu');
    expect(el).toHaveAttribute('data-size', 'md');
    expect(el).toHaveAttribute('data-mono', 'true');
  });

  it('renders a leading dot when dot=true', () => {
    const { container } = render(Badge, {
      props: { dot: true, children: child('x') },
    });
    expect(container.querySelector('.badge .dot')).toBeInTheDocument();
  });
});
