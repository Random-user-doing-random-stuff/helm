<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { focusTrap } from '$lib/actions/focusTrap';
  import Icon from './Icon.svelte';
  import Kbd from './Kbd.svelte';
  import StatusDot from './StatusDot.svelte';
  import { fleet } from '$lib/stores/fleet.svelte';
  import {
    Search,
    LayoutGrid,
    Siren,
    ScrollText,
    Compass,
    Settings2,
    Server,
  } from '@lucide/svelte';

  /**
   * ⌘K palette. Opens via the global keybind (wired in +layout.svelte)
   * or via the search-launcher button in the TopBar. Two result groups:
   *
   *   [A] ACTIONS — navigate to any of the top-level views
   *   [N] NODES   — fuzzy-match the cached fleet list (hostname + ip)
   *
   * Selecting an action `goto()`s the route and closes; selecting a node
   * routes to `/devices/[id]`. Escape closes; ↑↓ navigates the highlight,
   * Enter activates.
   */
  let { open = $bindable(false) }: { open?: boolean } = $props();

  let q = $state('');
  let highlighted = $state(0);
  let inputEl = $state<HTMLInputElement | undefined>(undefined);

  const ACTIONS = [
    { id: 'fleet', href: '/', icon: LayoutGrid, label: 'Go to fleet' },
    { id: 'alerts', href: '/alerts', icon: Siren, label: 'Go to alerts' },
    { id: 'audit', href: '/audit', icon: ScrollText, label: 'Go to audit' },
    { id: 'system', href: '/dev/gallery', icon: Compass, label: 'Go to design system' },
    { id: 'settings', href: '/settings', icon: Settings2, label: 'Go to settings' },
  ];

  // Re-filter as the query changes. Cap nodes at 6 so the palette stays
  // navigable without a scroll on small viewports.
  const actions = $derived.by(() => {
    if (!q) return ACTIONS;
    const s = q.toLowerCase();
    return ACTIONS.filter((a) => a.label.toLowerCase().includes(s));
  });
  const nodes = $derived.by(() => {
    const all = fleet.cells;
    if (!q) return all.slice(0, 6);
    const s = q.toLowerCase();
    return all.filter((n) => n.hostname.toLowerCase().includes(s) || n.id.includes(s)).slice(0, 6);
  });
  const totalRows = $derived(actions.length + nodes.length);

  // Reset state on open + auto-focus the input.
  $effect(() => {
    if (open) {
      q = '';
      highlighted = 0;
      // Focus is best-effort; the input might not be mounted on the
      // initial tick.
      queueMicrotask(() => inputEl?.focus());
    }
  });

  function close() {
    open = false;
  }

  function pickRow(i: number) {
    if (i < actions.length) {
      const a = actions[i];
      goto(a.href);
    } else {
      const n = nodes[i - actions.length];
      if (n) goto(`/devices/${n.id}`);
    }
    close();
  }

  function onKey(e: KeyboardEvent) {
    if (!open) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      close();
      return;
    }
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      highlighted = Math.min(totalRows - 1, highlighted + 1);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      highlighted = Math.max(0, highlighted - 1);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      pickRow(highlighted);
    }
  }

  onMount(() => {
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });

  // Status mapping for the node row trailing indicator.
  function dotStatus(s: string): 'online' | 'degraded' | 'critical' | 'unknown' {
    return s === 'ok'
      ? 'online'
      : s === 'warn'
        ? 'degraded'
        : s === 'crit'
          ? 'critical'
          : 'unknown';
  }
</script>

{#if open}
  <div class="backdrop" onclick={close} role="presentation">
    <div
      class="panel"
      role="dialog"
      aria-modal="true"
      aria-label="Command palette"
      tabindex="-1"
      use:focusTrap
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.stopPropagation()}
    >
      <div class="search">
        <Icon icon={Search} size="sm" />
        <input
          bind:this={inputEl}
          bind:value={q}
          placeholder="Search nodes, IPs, actions…"
          autocomplete="off"
          spellcheck="false"
        />
        <Kbd keys={['ESC']} />
      </div>

      <div class="results">
        {#if actions.length > 0}
          <div class="group">
            <div class="stamp group-head">[A] ACTIONS</div>
            {#each actions as a, i (a.id)}
              <button
                type="button"
                class="row"
                data-highlighted={highlighted === i}
                onmouseenter={() => (highlighted = i)}
                onclick={() => pickRow(i)}
              >
                <Icon icon={a.icon} size="sm" />
                <span class="row-label">{a.label}</span>
              </button>
            {/each}
          </div>
        {/if}
        {#if nodes.length > 0}
          <div class="group">
            <div class="stamp group-head">[N] NODES</div>
            {#each nodes as n, i (n.id)}
              {@const idx = actions.length + i}
              <button
                type="button"
                class="row"
                data-highlighted={highlighted === idx}
                onmouseenter={() => (highlighted = idx)}
                onclick={() => pickRow(idx)}
              >
                <Icon icon={Server} size="sm" />
                <span class="row-label mono">{n.hostname}</span>
                <span class="row-meta num">{n.id.slice(0, 8)}</span>
                <StatusDot status={dotStatus(n.status)} size="sm" />
              </button>
            {/each}
          </div>
        {/if}
        {#if totalRows === 0}
          <div class="empty">
            <span class="lbl">NO RESULTS</span>
            <span class="num sub">"{q}"</span>
          </div>
        {/if}
      </div>

      <footer class="foot">
        <span class="footer-item"><Kbd keys={['↑↓']} /> nav</span>
        <span class="footer-item"><Kbd keys={['⏎']} /> open</span>
        <span class="footer-grow"></span>
        <span>helm.local</span>
      </footer>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.65);
    display: grid;
    place-items: start center;
    padding-top: 12vh;
    z-index: var(--z-modal);
    animation: helm-fade-in 120ms var(--ease-out);
  }
  .panel {
    width: 600px;
    max-width: 92vw;
    background: var(--bg-1);
    border: 1px solid var(--line-3);
    border-radius: var(--r-1);
    box-shadow: var(--shadow-modal);
    overflow: hidden;
    animation: helm-slide-up 160ms var(--ease-out);
  }

  /* Search header */
  .search {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    padding: var(--s-5) var(--s-6);
    border-bottom: 1px solid var(--line);
    color: var(--fg-3);
  }
  .search input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: var(--fg);
    font-family: var(--f-sans);
    font-size: 15px;
    min-width: 0;
  }
  .search input::placeholder {
    color: var(--fg-3);
  }

  /* Results */
  .results {
    max-height: 380px;
    overflow: auto;
    padding: var(--s-3);
  }
  .group + .group {
    margin-top: var(--s-3);
  }
  .group-head {
    padding: var(--s-3) var(--s-4) var(--s-2);
  }
  .row {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    width: 100%;
    padding: var(--s-4) var(--s-4);
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--r-1);
    cursor: pointer;
    text-align: left;
    color: var(--fg);
    font-family: var(--f-sans);
    font-size: var(--t-base);
    transition:
      background var(--d-fast) var(--ease-out),
      border-color var(--d-fast) var(--ease-out);
  }
  .row[data-highlighted='true'] {
    background: var(--bg-2);
    border-color: var(--line-2);
  }
  .row-label {
    flex: 1;
    display: flex;
    align-items: center;
    min-width: 0;
  }
  .row-meta {
    font-size: 11px;
    color: var(--fg-3);
  }

  .empty {
    padding: var(--s-9) var(--s-6);
    text-align: center;
    color: var(--fg-3);
    display: flex;
    flex-direction: column;
    gap: var(--s-3);
  }
  .empty .sub {
    font-size: 12px;
    color: var(--fg-2);
  }

  /* Footer */
  .foot {
    padding: var(--s-4) var(--s-6);
    border-top: 1px solid var(--line);
    display: flex;
    align-items: center;
    gap: var(--s-5);
    font-family: var(--f-mono);
    font-size: 10px;
    color: var(--fg-3);
    letter-spacing: var(--tr-wide);
    text-transform: uppercase;
  }
  .footer-item {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .footer-grow {
    flex: 1;
  }
</style>
