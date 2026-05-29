import { describe, expect, it } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import Input from './Input.svelte';

describe('<Input>', () => {
  it('renders with placeholder and value', () => {
    const { getByPlaceholderText } = render(Input, {
      props: { value: 'hello', placeholder: 'type…' },
    });
    const el = getByPlaceholderText('type…') as HTMLInputElement;
    expect(el).toBeInTheDocument();
    expect(el.value).toBe('hello');
  });

  it('binds value (typing updates DOM value)', async () => {
    const { container } = render(Input, { props: { value: '' } });
    const input = container.querySelector('input') as HTMLInputElement;
    await fireEvent.input(input, { target: { value: 'foo' } });
    expect(input.value).toBe('foo');
  });

  it('sets aria-invalid when invalid=true', () => {
    const { container } = render(Input, { props: { invalid: true } });
    expect(container.querySelector('input')).toHaveAttribute('aria-invalid', 'true');
    expect(container.querySelector('.wrap')).toHaveAttribute('data-invalid', 'true');
  });

  it('disables input when disabled=true', () => {
    const { container } = render(Input, { props: { disabled: true } });
    expect(container.querySelector('input')).toBeDisabled();
    expect(container.querySelector('.wrap')).toHaveAttribute('data-disabled', 'true');
  });

  it('applies the mono class when mono=true', () => {
    const { container } = render(Input, { props: { mono: true } });
    expect(container.querySelector('input')).toHaveClass('mono');
  });

  it('passes type and autocomplete through', () => {
    const { container } = render(Input, {
      props: { type: 'email', autocomplete: 'email' },
    });
    expect(container.querySelector('input')).toHaveAttribute('type', 'email');
    expect(container.querySelector('input')).toHaveAttribute('autocomplete', 'email');
  });
});
