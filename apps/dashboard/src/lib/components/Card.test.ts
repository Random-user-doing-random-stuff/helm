import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import Card from './Card.svelte';

const child = (t: string) => createRawSnippet(() => ({ render: () => t }));

describe('<Card>', () => {
  it('renders its body', () => {
    const { getByText } = render(Card, {
      props: { children: child('body content') },
    });
    expect(getByText('body content')).toBeInTheDocument();
  });

  it('renders title in h3 when provided', () => {
    const { getByRole } = render(Card, {
      props: { title: 'Section', children: child('x') },
    });
    expect(getByRole('heading', { level: 3 })).toHaveTextContent('Section');
  });

  it('omits header element when no title/subtitle/actions', () => {
    const { container } = render(Card, { props: { children: child('x') } });
    expect(container.querySelector('header')).toBeNull();
  });

  it('renders subtitle when provided', () => {
    const { getByText } = render(Card, {
      props: { title: 'T', subtitle: 'sub', children: child('x') },
    });
    expect(getByText('sub')).toBeInTheDocument();
  });

  it.each(['none', 'sm', 'md', 'lg'] as const)(
    'padding=%s passed through as data attribute',
    (p) => {
      const { container } = render(Card, {
        props: { padding: p, children: child('x') },
      });
      expect(container.querySelector('.card')).toHaveAttribute('data-padding', p);
    },
  );
});
