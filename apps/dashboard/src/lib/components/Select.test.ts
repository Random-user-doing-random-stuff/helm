import { describe, expect, it } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import Select from './Select.svelte';

const opts = [
  { value: 'a', label: 'Alpha' },
  { value: 'b', label: 'Bravo' }
];

describe('<Select>', () => {
  it('renders all options', () => {
    const { container } = render(Select, { props: { options: opts } });
    const options = container.querySelectorAll('option');
    expect(options).toHaveLength(2);
    expect(options[0].textContent).toBe('Alpha');
    expect(options[1].textContent).toBe('Bravo');
  });

  it('prepends placeholder option when provided', () => {
    const { container } = render(Select, {
      props: { options: opts, placeholder: 'Choose…' }
    });
    expect(container.querySelectorAll('option')).toHaveLength(3);
    expect(container.querySelector('option')!.textContent).toBe('Choose…');
  });

  it('value updates the underlying select element', async () => {
    const { container } = render(Select, { props: { value: 'a', options: opts } });
    const sel = container.querySelector('select') as HTMLSelectElement;
    expect(sel.value).toBe('a');
    await fireEvent.change(sel, { target: { value: 'b' } });
    expect(sel.value).toBe('b');
  });

  it('disables select when disabled=true', () => {
    const { container } = render(Select, {
      props: { options: opts, disabled: true }
    });
    expect(container.querySelector('select')).toBeDisabled();
    expect(container.querySelector('.wrap')).toHaveAttribute('data-disabled', 'true');
  });
});
