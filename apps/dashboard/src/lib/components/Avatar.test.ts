import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/svelte';
import Avatar from './Avatar.svelte';

describe('<Avatar>', () => {
  it('uses the name as aria-label', () => {
    const { getByLabelText } = render(Avatar, {
      props: { name: 'Sergio Pereira' },
    });
    expect(getByLabelText('Sergio Pereira')).toBeInTheDocument();
  });

  it('derives initials from first and last words', () => {
    const { getByText } = render(Avatar, { props: { name: 'Sergio Pereira' } });
    expect(getByText('SP')).toBeInTheDocument();
  });

  it('takes the first two letters when only one word', () => {
    const { getByText } = render(Avatar, { props: { name: 'admin' } });
    expect(getByText('AD')).toBeInTheDocument();
  });

  it('renders an <img> when src is provided', () => {
    const { container } = render(Avatar, {
      props: { name: 'A', src: 'https://example.com/a.png' },
    });
    expect(container.querySelector('img')).toHaveAttribute('src', 'https://example.com/a.png');
  });

  it('falls back to "?" for empty names', () => {
    const { getByText } = render(Avatar, { props: { name: '   ' } });
    expect(getByText('?')).toBeInTheDocument();
  });

  it('same name produces the same tone (deterministic)', () => {
    const a = render(Avatar, { props: { name: 'Sergio' } }).container;
    const b = render(Avatar, { props: { name: 'Sergio' } }).container;
    expect(a.querySelector('.avatar')!.getAttribute('data-tone')).toBe(
      b.querySelector('.avatar')!.getAttribute('data-tone'),
    );
  });
});
