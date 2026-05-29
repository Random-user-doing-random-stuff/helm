import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/svelte';
import Spinner from './Spinner.svelte';

describe('<Spinner>', () => {
  it('uses the given label for screen readers', () => {
    const { getByLabelText } = render(Spinner, { props: { label: 'Saving…' } });
    expect(getByLabelText('Saving…')).toBeInTheDocument();
  });

  it('has role=status', () => {
    const { getByRole } = render(Spinner, {});
    expect(getByRole('status')).toBeInTheDocument();
  });

  it.each([
    ['sm', '14px'],
    ['md', '18px'],
    ['lg', '24px'],
  ] as const)('size=%s renders the matching pixel dimensions', (size, px) => {
    const { container } = render(Spinner, { props: { size } });
    const el = container.querySelector('.spinner') as HTMLElement;
    expect(el.style.getPropertyValue('--px')).toBe(px);
  });
});
