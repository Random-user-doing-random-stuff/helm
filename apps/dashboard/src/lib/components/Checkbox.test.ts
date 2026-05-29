import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import Checkbox from './Checkbox.svelte';

describe('<Checkbox>', () => {
  it('renders the label text', () => {
    const { getByText } = render(Checkbox, { props: { label: 'Accept' } });
    expect(getByText('Accept')).toBeInTheDocument();
  });

  it('reflects initial checked', () => {
    const { container } = render(Checkbox, {
      props: { label: 'L', checked: true },
    });
    expect(container.querySelector('input[type=checkbox]')).toBeChecked();
  });

  it('toggles on click', async () => {
    const { container } = render(Checkbox, {
      props: { label: 'L', checked: false },
    });
    const box = container.querySelector('input[type=checkbox]') as HTMLInputElement;
    await fireEvent.click(box);
    expect(box.checked).toBe(true);
  });

  it('disables when disabled=true', () => {
    const { container } = render(Checkbox, {
      props: { label: 'L', disabled: true },
    });
    expect(container.querySelector('input[type=checkbox]')).toBeDisabled();
    expect(container.querySelector('.row')).toHaveAttribute('data-disabled', 'true');
  });

  it('hideLabel keeps the text in the DOM (sr-only) but visually collapsed', () => {
    const { getByText, container } = render(Checkbox, {
      props: { label: 'Select row', hideLabel: true },
    });
    const span = getByText('Select row');
    expect(span).toBeInTheDocument();
    expect(span).toHaveClass('sr-only');
    expect(container.querySelector('input[type=checkbox]')).toBeInTheDocument();
  });

  it('indeterminate sets the DOM property (not an attribute)', () => {
    const { container } = render(Checkbox, {
      props: { label: 'L', indeterminate: true },
    });
    const box = container.querySelector('input[type=checkbox]') as HTMLInputElement;
    expect(box.indeterminate).toBe(true);
    expect(box.getAttribute('indeterminate')).toBeNull();
  });

  it('onchange receives the new boolean (not the raw event)', async () => {
    const onchange = vi.fn();
    const { container } = render(Checkbox, {
      props: { label: 'L', checked: false, onchange },
    });
    const box = container.querySelector('input[type=checkbox]') as HTMLInputElement;
    await fireEvent.click(box);
    expect(onchange).toHaveBeenCalledWith(true);
  });
});
