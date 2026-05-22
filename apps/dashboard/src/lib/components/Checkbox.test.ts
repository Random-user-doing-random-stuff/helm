import { describe, expect, it } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import Checkbox from './Checkbox.svelte';

describe('<Checkbox>', () => {
  it('renders the label text', () => {
    const { getByText } = render(Checkbox, { props: { label: 'Accept' } });
    expect(getByText('Accept')).toBeInTheDocument();
  });

  it('reflects initial checked', () => {
    const { container } = render(Checkbox, { props: { label: 'L', checked: true } });
    expect(container.querySelector('input[type=checkbox]')).toBeChecked();
  });

  it('toggles on click', async () => {
    const { container } = render(Checkbox, { props: { label: 'L', checked: false } });
    const box = container.querySelector('input[type=checkbox]') as HTMLInputElement;
    await fireEvent.click(box);
    expect(box.checked).toBe(true);
  });

  it('disables when disabled=true', () => {
    const { container } = render(Checkbox, { props: { label: 'L', disabled: true } });
    expect(container.querySelector('input[type=checkbox]')).toBeDisabled();
    expect(container.querySelector('.row')).toHaveAttribute('data-disabled', 'true');
  });
});
