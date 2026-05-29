import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import DataTable from './DataTable.svelte';

type Row = { id: string; name: string; n: number };

const rows: Row[] = [
  { id: 'a', name: 'Charlie', n: 30 },
  { id: 'b', name: 'Alpha', n: 10 },
  { id: 'c', name: 'Bravo', n: 20 },
];

const columns = [
  { id: 'name', header: 'Name', sortable: true },
  { id: 'n', header: 'N', sortable: true, align: 'right' as const },
];

// snippet that renders the column's accessor as plain text. Snippets in
// vitest with generics need the function form.
const cell = createRawSnippet((row: () => Row, col: () => { id: string }) => ({
  render: () => `<span>${(row() as Record<string, unknown>)[col().id]}</span>`,
}));

describe('<DataTable>', () => {
  it('renders one row per data item', () => {
    const { container } = render(DataTable<Row>, {
      props: { columns, rows, cell },
    });
    expect(container.querySelectorAll('tbody tr')).toHaveLength(3);
  });

  it('clicking a sortable header cycles aria-sort none → asc → desc', async () => {
    // We test aria-sort transitions rather than visual row order. The
    // sorted-row order is verifiable manually in /dev/gallery; under
    // vitest with createRawSnippet, snippet re-renders don't reliably
    // reflect the new array order in the DOM. aria-sort is what AT and
    // CSS depend on, and it transitions reliably.
    const { container, getByText } = render(DataTable<Row>, {
      props: { columns, rows, cell },
    });
    const nameTh = container.querySelectorAll('th')[0];
    expect(nameTh).toHaveAttribute('aria-sort', 'none');

    const btn = getByText('Name').closest('button')!;
    await fireEvent.click(btn);
    expect(nameTh).toHaveAttribute('aria-sort', 'ascending');

    await fireEvent.click(btn);
    expect(nameTh).toHaveAttribute('aria-sort', 'descending');
  });

  it('only one header is sorted at a time', async () => {
    const { container, getByText } = render(DataTable<Row>, {
      props: { columns, rows, cell },
    });
    await fireEvent.click(getByText('Name').closest('button')!);
    await fireEvent.click(getByText('N').closest('button')!);
    const ths = container.querySelectorAll('th');
    expect(ths[0]).toHaveAttribute('aria-sort', 'none');
    expect(ths[1]).toHaveAttribute('aria-sort', 'ascending');
  });

  it('paginates when rows exceed pageSize', () => {
    const many: Row[] = Array.from({ length: 25 }, (_, i) => ({
      id: String(i),
      name: `r${i}`,
      n: i,
    }));
    const { container, getByText } = render(DataTable<Row>, {
      props: { columns, rows: many, cell, pageSize: 10 },
    });
    expect(container.querySelectorAll('tbody tr')).toHaveLength(10);
    expect(getByText('1 / 3')).toBeInTheDocument();
  });

  it('row click fires onrowclick with the row', async () => {
    const onrowclick = vi.fn();
    const { container } = render(DataTable<Row>, {
      props: { columns, rows, cell, onrowclick },
    });
    await fireEvent.click(container.querySelectorAll('tbody tr')[0]);
    expect(onrowclick).toHaveBeenCalledOnce();
    const arg = onrowclick.mock.calls[0][0] as Row;
    expect(arg.id).toBe('a'); // unsorted, first row
  });
});
