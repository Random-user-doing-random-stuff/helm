import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/svelte';
import Skeleton from './Skeleton.svelte';

describe('<Skeleton>', () => {
  it('is decorative (aria-hidden) by default', () => {
    const { container } = render(Skeleton, {});
    const el = container.querySelector('.sk') as HTMLElement;
    expect(el.getAttribute('aria-hidden')).toBe('true');
    expect(el.getAttribute('role')).toBeNull();
  });

  it('exposes role=progressbar when not decorative', () => {
    const { getByRole } = render(Skeleton, { props: { decorative: false } });
    expect(getByRole('progressbar')).toBeInTheDocument();
  });

  it('text variant defaults height to 1em', () => {
    const { container } = render(Skeleton, { props: { variant: 'text' } });
    const el = container.querySelector('.sk') as HTMLElement;
    expect(el.style.height).toBe('1em');
    expect(el.dataset.variant).toBe('text');
  });

  it('block variant uses caller height', () => {
    const { container } = render(Skeleton, {
      props: { variant: 'block', height: '120px' },
    });
    const el = container.querySelector('.sk') as HTMLElement;
    expect(el.style.height).toBe('120px');
  });

  it('circle variant forces height = width and rounded=full', () => {
    const { container } = render(Skeleton, {
      props: { variant: 'circle', width: '32px' },
    });
    const el = container.querySelector('.sk') as HTMLElement;
    expect(el.style.height).toBe('32px');
    expect(el.style.width).toBe('32px');
    expect(el.dataset.rounded).toBe('full');
  });
});
