import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import Select from './Select.svelte';

const opts = [
  { value: 'a', label: 'Alpha' },
  { value: 'b', label: 'Bravo' },
  { value: 'c', label: 'Charlie' },
];

describe('<Select>', () => {
  it('shows the selected option label in the control', () => {
    const { getByRole } = render(Select, {
      props: { options: opts, value: 'b' },
    });
    expect(getByRole('combobox')).toHaveTextContent('Bravo');
  });

  it('shows placeholder when value is empty', () => {
    const { getByRole } = render(Select, {
      props: { options: opts, value: '', placeholder: 'Choose…' },
    });
    expect(getByRole('combobox')).toHaveTextContent('Choose…');
  });

  it('clicking the control opens the dropdown', async () => {
    const { getByRole, queryByRole } = render(Select, {
      props: { options: opts },
    });
    expect(queryByRole('listbox')).toBeNull();
    await fireEvent.click(getByRole('combobox'));
    expect(getByRole('listbox')).toBeInTheDocument();
  });

  it('renders one option per item with aria-selected on the current value', async () => {
    const { getByRole, getAllByRole } = render(Select, {
      props: { options: opts, value: 'b' },
    });
    await fireEvent.click(getByRole('combobox'));
    const options = getAllByRole('option');
    expect(options).toHaveLength(3);
    expect(options[1]).toHaveAttribute('aria-selected', 'true');
    expect(options[0]).toHaveAttribute('aria-selected', 'false');
  });

  it('clicking an option selects it and fires onchange with the value', async () => {
    const onchange = vi.fn();
    const { getByRole, getByText } = render(Select, {
      props: { options: opts, onchange },
    });
    await fireEvent.click(getByRole('combobox'));
    await fireEvent.click(getByText('Charlie'));
    expect(onchange).toHaveBeenCalledWith('c');
  });

  it('Escape closes the dropdown', async () => {
    const { getByRole, queryByRole } = render(Select, {
      props: { options: opts },
    });
    const control = getByRole('combobox');
    await fireEvent.click(control);
    expect(queryByRole('listbox')).toBeInTheDocument();
    await fireEvent.keyDown(control, { key: 'Escape' });
    expect(queryByRole('listbox')).toBeNull();
  });

  it('ArrowDown + Enter selects the next option', async () => {
    const onchange = vi.fn();
    const { getByRole } = render(Select, {
      props: { options: opts, value: 'a', onchange },
    });
    const control = getByRole('combobox');
    await fireEvent.click(control); // opens, highlight = 0 ('a')
    await fireEvent.keyDown(control, { key: 'ArrowDown' }); // highlight = 1
    await fireEvent.keyDown(control, { key: 'Enter' }); // pick 'b'
    expect(onchange).toHaveBeenCalledWith('b');
  });

  it('aria-expanded reflects open state', async () => {
    const { getByRole } = render(Select, { props: { options: opts } });
    const control = getByRole('combobox');
    expect(control).toHaveAttribute('aria-expanded', 'false');
    await fireEvent.click(control);
    expect(control).toHaveAttribute('aria-expanded', 'true');
  });

  it('disabled prevents opening', async () => {
    const { getByRole, queryByRole } = render(Select, {
      props: { options: opts, disabled: true },
    });
    await fireEvent.click(getByRole('combobox'));
    expect(queryByRole('listbox')).toBeNull();
  });
});
