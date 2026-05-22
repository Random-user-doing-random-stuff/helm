import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import FilterBar from './FilterBar.svelte';

describe('<FilterBar>', () => {
  it('renders search input with the given placeholder', () => {
    const { getByPlaceholderText } = render(FilterBar, {
      props: { placeholder: 'Search…' }
    });
    expect(getByPlaceholderText('Search…')).toBeInTheDocument();
  });

  it('binding writes to query when typing', async () => {
    const { container } = render(FilterBar, { props: { query: '' } });
    const input = container.querySelector('input[type=search]') as HTMLInputElement;
    await fireEvent.input(input, { target: { value: 'pi' } });
    expect(input.value).toBe('pi');
  });

  it('renders a select per provided filter', () => {
    const { container } = render(FilterBar, {
      props: {
        selects: [
          {
            id: 'status',
            label: 'Status',
            value: '',
            options: [
              { value: 'online', label: 'Online' },
              { value: 'offline', label: 'Offline' }
            ]
          }
        ]
      }
    });
    expect(container.querySelectorAll('select')).toHaveLength(1);
  });

  it('Clear button appears only when there are active filters', async () => {
    const { container, queryByText, rerender } = render(FilterBar, { props: { query: '' } });
    expect(queryByText('Clear')).toBeNull();
    rerender({ query: 'something' });
    expect(container.querySelector('input[type=search]')).toBeInTheDocument();
    expect(queryByText('Clear')).toBeInTheDocument();
  });

  it('changing a select calls onselect with id and new value', async () => {
    const onselect = vi.fn();
    const { container } = render(FilterBar, {
      props: {
        selects: [
          {
            id: 'status',
            label: 'Status',
            value: '',
            options: [
              { value: 'online', label: 'Online' },
              { value: 'offline', label: 'Offline' }
            ]
          }
        ],
        onselect
      }
    });
    const sel = container.querySelector('select') as HTMLSelectElement;
    await fireEvent.change(sel, { target: { value: 'online' } });
    expect(onselect).toHaveBeenCalledWith('status', 'online');
  });
});
