import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import FilterBar from './FilterBar.svelte';

describe('<FilterBar>', () => {
  it('renders search input with the given placeholder', () => {
    const { getByPlaceholderText } = render(FilterBar, {
      props: { placeholder: 'Search…' },
    });
    expect(getByPlaceholderText('Search…')).toBeInTheDocument();
  });

  it('binding writes to query when typing', async () => {
    const { container } = render(FilterBar, { props: { query: '' } });
    const input = container.querySelector('input[type=search]') as HTMLInputElement;
    await fireEvent.input(input, { target: { value: 'pi' } });
    expect(input.value).toBe('pi');
  });

  it('renders a Select combobox per provided filter', () => {
    // <Select> is now a custom dropdown (combobox role), not a native <select>.
    const { getAllByRole } = render(FilterBar, {
      props: {
        selects: [
          {
            id: 'status',
            label: 'Status',
            value: '',
            options: [
              { value: 'online', label: 'Online' },
              { value: 'offline', label: 'Offline' },
            ],
          },
        ],
      },
    });
    expect(getAllByRole('combobox')).toHaveLength(1);
  });

  it('Clear button appears only when there are active filters', async () => {
    const { container, queryByText, rerender } = render(FilterBar, {
      props: { query: '' },
    });
    expect(queryByText('Clear')).toBeNull();
    rerender({ query: 'something' });
    expect(container.querySelector('input[type=search]')).toBeInTheDocument();
    expect(queryByText('Clear')).toBeInTheDocument();
  });

  it('picking an option calls onselect with id and new value', async () => {
    const onselect = vi.fn();
    const { getByRole, getByText } = render(FilterBar, {
      props: {
        selects: [
          {
            id: 'status',
            label: 'Status',
            value: '',
            options: [
              { value: 'online', label: 'Online' },
              { value: 'offline', label: 'Offline' },
            ],
          },
        ],
        onselect,
      },
    });
    await fireEvent.click(getByRole('combobox'));
    await fireEvent.click(getByText('Online'));
    expect(onselect).toHaveBeenCalledWith('status', 'online');
  });
});
