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

  it('exposes tone, size, and variant via data attributes', () => {
    const { container } = render(Badge, {
      props: { tone: 'danger', size: 'sm', variant: 'outline', children: child('crit') }
    });
    const el = container.querySelector('.badge')!;
    expect(el).toHaveAttribute('data-tone', 'danger');
    expect(el).toHaveAttribute('data-size', 'sm');
    expect(el).toHaveAttribute('data-variant', 'outline');
  });

  it('adds the mono class when mono=true', () => {
    const { container } = render(Badge, { props: { mono: true, children: child('hash') } });
    expect(container.querySelector('.badge')).toHaveClass('mono');
  });

  it('defaults to subtle/neutral/md', () => {
    const { container } = render(Badge, { props: { children: child('x') } });
    const el = container.querySelector('.badge')!;
    expect(el).toHaveAttribute('data-tone', 'neutral');
    expect(el).toHaveAttribute('data-size', 'md');
    expect(el).toHaveAttribute('data-variant', 'subtle');
  });
});
