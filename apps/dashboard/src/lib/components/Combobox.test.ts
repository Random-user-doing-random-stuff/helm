import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import Combobox from './Combobox.svelte';

const opts = [
  { value: 'a', label: 'Alpha' },
  { value: 'b', label: 'Bravo' },
  { value: 'c', label: 'Charlie' },
];

describe('<Combobox>', () => {
  it('shows the selected option label in the input', () => {
    const { container } = render(Combobox, {
      props: { options: opts, value: 'b' },
    });
    expect((container.querySelector('input') as HTMLInputElement).value).toBe('Bravo');
  });

  it('opens dropdown on focus', async () => {
    const { container } = render(Combobox, { props: { options: opts } });
    await fireEvent.focus(container.querySelector('input')!);
    expect(container.querySelectorAll('.option')).toHaveLength(3);
  });

  it('typing filters the visible options', async () => {
    const { container } = render(Combobox, { props: { options: opts } });
    const input = container.querySelector('input') as HTMLInputElement;
    await fireEvent.focus(input);
    await fireEvent.input(input, { target: { value: 'br' } });
    const visible = container.querySelectorAll('.option');
    expect(visible).toHaveLength(1);
    expect(visible[0]).toHaveTextContent('Bravo');
  });

  it('clicking an option selects it and fires onchange', async () => {
    const onchange = vi.fn();
    const { container, getByText } = render(Combobox, {
      props: { options: opts, onchange },
    });
    await fireEvent.focus(container.querySelector('input')!);
    await fireEvent.click(getByText('Charlie'));
    expect(onchange).toHaveBeenCalledWith('c');
  });

  it('clear button resets the value', async () => {
    const onchange = vi.fn();
    const { getByLabelText } = render(Combobox, {
      props: { options: opts, value: 'a', onchange },
    });
    await fireEvent.click(getByLabelText('Clear'));
    expect(onchange).toHaveBeenCalledWith('');
  });

  it('shows "No matches" when query has no results', async () => {
    const { container, findByText } = render(Combobox, {
      props: { options: opts },
    });
    const input = container.querySelector('input') as HTMLInputElement;
    await fireEvent.focus(input);
    await fireEvent.input(input, { target: { value: 'zzz' } });
    expect(await findByText('No matches')).toBeInTheDocument();
  });

  it('ArrowDown + Enter selects the highlighted option', async () => {
    const onchange = vi.fn();
    const { container } = render(Combobox, {
      props: { options: opts, onchange },
    });
    const input = container.querySelector('input') as HTMLInputElement;
    await fireEvent.focus(input);
    await fireEvent.keyDown(input, { key: 'ArrowDown' });
    await fireEvent.keyDown(input, { key: 'Enter' });
    // ArrowDown advances from 0 to 1 → Bravo
    expect(onchange).toHaveBeenCalledWith('b');
  });
});
