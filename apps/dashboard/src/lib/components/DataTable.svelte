<script lang="ts" generics="T">
  // Sortable + paginated data table. Deliberately NOT virtualized — for
  // datasets over ~1k rows the right move is server-side pagination, not
  // client-side virtualization. The pagination knob here is for client-
  // side display of already-fetched data (e.g. fleet < 1k devices).

  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';
  import { ChevronUp, ChevronDown, ChevronsUpDown } from '@lucide/svelte';

  // Not `export`: Svelte 5 disallows export modifiers in an instance script
  // (esp. with generics), and nothing outside this component imports the type.
  type Column<Row> = {
    id: string;
    header: string;
    sortable?: boolean;
    /** Accessor for sorting. Defaults to `row[id]`. */
    accessor?: (row: Row) => string | number | null | undefined;
    /** Right-align (useful for numeric columns). */
    align?: 'left' | 'right';
    width?: string;
  };

  let {
    columns,
    rows,
    rowKey = (r: T, i: number) => String(i),
    pageSize = 50,
    cell,
    onrowclick,
  }: {
    columns: Column<T>[];
    rows: T[];
    rowKey?: (row: T, index: number) => string;
    pageSize?: number;
    cell: Snippet<[T, Column<T>]>;
    onrowclick?: (row: T) => void;
  } = $props();

  let sortId = $state<string | null>(null);
  let sortDir = $state<'asc' | 'desc'>('asc');
  let page = $state(0);

  function defaultAccessor(row: T, col: Column<T>): unknown {
    if (col.accessor) return col.accessor(row);
    return (row as Record<string, unknown>)[col.id];
  }

  const sorted = $derived.by(() => {
    if (!sortId) return rows;
    const col = columns.find((c) => c.id === sortId);
    if (!col) return rows;
    const arr = [...rows];
    arr.sort((a, b) => {
      const av = defaultAccessor(a, col);
      const bv = defaultAccessor(b, col);
      if (av == null && bv == null) return 0;
      if (av == null) return 1;
      if (bv == null) return -1;
      const cmp = av < bv ? -1 : av > bv ? 1 : 0;
      return sortDir === 'asc' ? cmp : -cmp;
    });
    return arr;
  });

  const totalPages = $derived(Math.max(1, Math.ceil(sorted.length / pageSize)));
  const pageRows = $derived(sorted.slice(page * pageSize, (page + 1) * pageSize));

  $effect(() => {
    if (page >= totalPages) page = Math.max(0, totalPages - 1);
  });

  function toggleSort(id: string) {
    if (sortId === id) {
      sortDir = sortDir === 'asc' ? 'desc' : 'asc';
    } else {
      sortId = id;
      sortDir = 'asc';
    }
  }
</script>

<div class="wrap">
  <table>
    <thead>
      <tr>
        {#each columns as col (col.id)}
          <th
            data-align={col.align ?? 'left'}
            aria-sort={sortId === col.id
              ? sortDir === 'asc'
                ? 'ascending'
                : 'descending'
              : 'none'}
            style:width={col.width}
          >
            {#if col.sortable !== false}
              <button type="button" class="sort" onclick={() => toggleSort(col.id)}>
                {col.header}
                {#if sortId === col.id}
                  <Icon icon={sortDir === 'asc' ? ChevronUp : ChevronDown} size="xs" />
                {:else}
                  <Icon icon={ChevronsUpDown} size="xs" />
                {/if}
              </button>
            {:else}
              {col.header}
            {/if}
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each pageRows as row, i (rowKey(row, i))}
        <tr
          data-clickable={!!onrowclick}
          onclick={() => onrowclick?.(row)}
          tabindex={onrowclick ? 0 : undefined}
        >
          {#each columns as col (col.id)}
            <td data-align={col.align ?? 'left'}>
              {@render cell(row, col)}
            </td>
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>

  {#if totalPages > 1}
    <nav class="pager" aria-label="Pagination">
      <span class="info">
        {page * pageSize + 1}–{Math.min(sorted.length, (page + 1) * pageSize)}
        of {sorted.length}
      </span>
      <div class="controls">
        <button type="button" disabled={page === 0} onclick={() => (page = 0)}>«</button>
        <button type="button" disabled={page === 0} onclick={() => page--}>‹</button>
        <span class="page mono">{page + 1} / {totalPages}</span>
        <button type="button" disabled={page >= totalPages - 1} onclick={() => page++}>›</button>
        <button
          type="button"
          disabled={page >= totalPages - 1}
          onclick={() => (page = totalPages - 1)}>»</button
        >
      </div>
    </nav>
  {/if}
</div>

<style>
  .wrap {
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-lg);
    overflow: hidden;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
  }
  th,
  td {
    text-align: left;
    padding: var(--row-padding-y) var(--row-padding-x);
    border-bottom: var(--border-width) solid var(--color-border-default);
  }
  th[data-align='right'],
  td[data-align='right'] {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  th {
    background: var(--color-bg-subtle);
    font-weight: var(--weight-semibold);
    color: var(--color-text-secondary);
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    position: sticky;
    top: 0;
    z-index: var(--z-sticky);
  }
  .sort {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    font: inherit;
    color: inherit;
    text-transform: inherit;
    letter-spacing: inherit;
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: 0;
  }
  .sort:hover {
    color: var(--color-text-primary);
  }

  tr:last-child td {
    border-bottom: none;
  }
  tbody tr[data-clickable='true'] {
    cursor: pointer;
    transition: background var(--duration-fast);
  }
  tbody tr[data-clickable='true']:hover td {
    background: var(--color-bg-subtle);
  }
  tbody tr:focus-visible {
    outline: 2px solid var(--color-brand-600);
    outline-offset: -2px;
  }

  .pager {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: var(--space-2) var(--space-3);
    background: var(--color-bg-subtle);
    border-top: var(--border-width) solid var(--color-border-default);
    font-size: var(--text-xs);
    color: var(--color-text-secondary);
  }
  .controls {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .controls button {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    color: var(--color-text-secondary);
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-sm);
    font: inherit;
  }
  .controls button:hover:not(:disabled) {
    background: var(--color-bg-muted);
    color: var(--color-text-primary);
  }
  .controls button:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
  .page {
    color: var(--color-text-primary);
    padding: 0 var(--space-2);
  }
</style>
