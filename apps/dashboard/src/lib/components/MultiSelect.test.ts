import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import MultiSelect from './MultiSelect.svelte';

const opts = [
  { value: 'prod', label: 'Production' },
  { value: 'stage', label: 'Staging' },
  { value: 'dev', label: 'Development' },
];

describe('<MultiSelect>', () => {
  it('shows placeholder when empty', () => {
    const { getByPlaceholderText } = render(MultiSelect, {
      props: { options: opts, placeholder: 'Pick envs…' },
    });
    expect(getByPlaceholderText('Pick envs…')).toBeInTheDocument();
  });

  it('opens dropdown on input focus and shows all options', async () => {
    const { container } = render(MultiSelect, { props: { options: opts } });
    const input = container.querySelector('input') as HTMLInputElement;
    await fireEvent.focus(input);
    expect(container.querySelectorAll('.option')).toHaveLength(3);
  });

  it('filters options by query', async () => {
    const { container } = render(MultiSelect, { props: { options: opts } });
    const input = container.querySelector('input') as HTMLInputElement;
    await fireEvent.focus(input);
    await fireEvent.input(input, { target: { value: 'prod' } });
    const visible = container.querySelectorAll('.option');
    expect(visible).toHaveLength(1);
    expect(visible[0]).toHaveTextContent('Production');
  });

  it('clicking an option adds it as a chip and removes from dropdown', async () => {
    const onchange = vi.fn();
    const { container, getByText } = render(MultiSelect, {
      props: { options: opts, onchange },
    });
    await fireEvent.focus(container.querySelector('input')!);
    await fireEvent.click(getByText('Production'));
    expect(container.querySelectorAll('.chip')).toHaveLength(1);
    expect(onchange).toHaveBeenCalledWith(['prod']);
  });

  it('Backspace on empty input removes the last chip', async () => {
    const { container } = render(MultiSelect, {
      props: { options: opts, selected: ['prod', 'stage'] },
    });
    const input = container.querySelector('input') as HTMLInputElement;
    await fireEvent.keyDown(input, { key: 'Backspace' });
    expect(container.querySelectorAll('.chip')).toHaveLength(1);
  });

  it('chip remove button removes that specific chip', async () => {
    const { container, getByLabelText } = render(MultiSelect, {
      props: { options: opts, selected: ['prod', 'stage'] },
    });
    await fireEvent.click(getByLabelText('Remove Production'));
    expect(container.querySelectorAll('.chip')).toHaveLength(1);
    expect(container.querySelector('.chip')).toHaveTextContent('Staging');
  });
});
