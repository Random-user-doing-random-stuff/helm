<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { helm, type Alert } from '$lib/api/client';
  import Divider from '$lib/components/Divider.svelte';
  import Badge from '$lib/components/Badge.svelte';
  import Skeleton from '$lib/components/Skeleton.svelte';
  import Button from '$lib/components/Button.svelte';
  import Icon from '$lib/components/Icon.svelte';
  import SevTile from '$lib/components/SevTile.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import SearchInput from '$lib/components/SearchInput.svelte';
  import { Bell, Check, CheckCheck, BellOff, Settings2, ArrowRight, Server } from '@lucide/svelte';

  let alerts = $state<Alert[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);

  // Severity filter — a Set so the toggle pills are independent. By default
  // we show every sev; clicking a tile removes that sev from the visible set.
  let visibleSevs = $state<Set<'critical' | 'error' | 'warn' | 'info'>>(
    new Set(['critical', 'error', 'warn', 'info']),
  );

  type Tab = 'active' | 'resolved' | 'all';
  let tab = $state<Tab>('active');

  let query = $state('');

  onMount(async () => {
    try {
      alerts = await helm.listAlerts();
    } catch (e) {
      error = (e as Error).message;
    } finally {
      loading = false;
    }
  });

  // Normalise the server's severity (`info | warn | error | critical`) onto
  // the three-tier cartography palette. `error` collapses into `critical`
  // for the headline cells; the row still shows the original verb.
  type CartSev = 'crit' | 'warn' | 'info';
  function cartoSev(s: Alert['severity']): CartSev {
    if (s === 'critical' || s === 'error') return 'crit';
    if (s === 'warn') return 'warn';
    return 'info';
  }

  const counts = $derived.by(() => {
    const c = { crit: 0, warn: 0, info: 0 };
    for (const a of alerts) {
      if (tab === 'active' && a.state !== 'firing') continue;
      if (tab === 'resolved' && a.state !== 'resolved') continue;
      c[cartoSev(a.severity)]++;
    }
    return c;
  });

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return alerts.filter((a) => {
      if (tab === 'active' && a.state !== 'firing') return false;
      if (tab === 'resolved' && a.state !== 'resolved') return false;
      const sev = cartoSev(a.severity);
      const sevKey = sev === 'crit' ? 'critical' : sev === 'warn' ? 'warn' : 'info';
      if (!visibleSevs.has(sevKey as never)) {
        // The Set is typed against the server's enum; we keep `critical` and
        // `error` separate there. Map both onto the crit pill toggle.
        if (sev === 'crit' && !(visibleSevs.has('critical') || visibleSevs.has('error')))
          return false;
        if (sev !== 'crit') return false;
      }
      if (q && !a.title.toLowerCase().includes(q) && !a.device_id.toLowerCase().includes(q))
        return false;
      return true;
    });
  });

  function toggleSev(s: 'crit' | 'warn' | 'info') {
    // Transient copy for computing the next selection, then assigned back to
    // the $state set as a whole — no need for SvelteSet's deep reactivity.
    // eslint-disable-next-line svelte/prefer-svelte-reactivity
    const next = new Set(visibleSevs);
    if (s === 'crit') {
      // The crit pill toggles BOTH `critical` and `error` together.
      const any = next.has('critical') || next.has('error');
      if (any) {
        next.delete('critical');
        next.delete('error');
      } else {
        next.add('critical');
        next.add('error');
      }
    } else if (s === 'warn') {
      if (next.has('warn')) next.delete('warn');
      else next.add('warn');
    } else {
      if (next.has('info')) next.delete('info');
      else next.add('info');
    }
    visibleSevs = next;
  }

  function inspect(a: Alert) {
    goto(`/devices/${a.device_id}`);
  }

  // Verb-style 3-letter code for the left column. Stable per id so the
  // visual ordering doesn't shuffle on re-render.
  function alertCode(a: Alert): string {
    return a.id.slice(0, 4).toUpperCase();
  }

  function timeAgo(iso: string): string {
    const ms = Date.now() - Date.parse(iso);
    if (Number.isNaN(ms) || ms < 0) return '—';
    const s = Math.floor(ms / 1000);
    if (s < 60) return `${s}s ago`;
    const m = Math.floor(s / 60);
    if (m < 60) return `${m}m ago`;
    const h = Math.floor(m / 60);
    if (h < 24) return `${h}h ago`;
    return `${Math.floor(h / 24)}d ago`;
  }

  function sevLabel(s: CartSev): string {
    return s === 'crit' ? 'CRIT' : s === 'warn' ? 'WARN' : 'INFO';
  }
  function sevColor(s: CartSev): string {
    return s === 'crit' ? 'var(--crit)' : s === 'warn' ? 'var(--warn)' : 'var(--info)';
  }
</script>

<!-- ── [02.A] Severity tiles (toggle filters) ─────────────────────── -->
<Divider stamp="[02.A]" label="ACTIVE ALERTS · STREAM LIVE" />
<div class="sev-row stagger">
  <SevTile
    label="CRITICAL"
    count={counts.crit}
    tone="crit"
    index="01"
    on={visibleSevs.has('critical') || visibleSevs.has('error')}
    onclick={() => toggleSev('crit')}
  />
  <SevTile
    label="WARNING"
    count={counts.warn}
    tone="warn"
    index="02"
    on={visibleSevs.has('warn')}
    onclick={() => toggleSev('warn')}
  />
  <SevTile
    label="INFO"
    count={counts.info}
    tone="info"
    index="03"
    on={visibleSevs.has('info')}
    onclick={() => toggleSev('info')}
  />
</div>

<!-- ── Toolbar ─────────────────────────────────────────────────── -->
<div class="toolbar">
  <Segmented
    bind:value={tab as string}
    ariaLabel="Alert state filter"
    options={[
      { value: 'active', label: 'ACTIVE' },
      { value: 'resolved', label: 'RESOLVED' },
      { value: 'all', label: 'ALL' },
    ]}
  />

  <SearchInput bind:value={query} placeholder="filter title / device" />

  <span class="grow"></span>

  <Button variant="stamp" size="sm">
    <Icon icon={BellOff} size="sm" />&nbsp;Mute 1h
  </Button>
  <Button variant="secondary" size="sm">
    <Icon icon={CheckCheck} size="sm" />&nbsp;Ack all
  </Button>
  <a class="link-rules" href="/settings/alerts">
    <Icon icon={Settings2} size="sm" />&nbsp;Rules
  </a>
</div>

<!-- ── List ──────────────────────────────────────────────────────── -->
{#if loading}
  <div class="frame">
    {#each Array(5) as _, i (i)}
      <div class="row-skel">
        <Skeleton width="56px" />
        <Skeleton width="60%" />
        <Skeleton width="80px" />
        <Skeleton width="80px" />
      </div>
    {/each}
  </div>
{:else if error}
  <div class="error-banner">
    <span class="stamp" style="color: var(--crit);">[ERR]</span>
    <span>{error}</span>
  </div>
{:else if filtered.length === 0}
  <div class="empty">
    <Icon icon={Bell} size="lg" />
    <span class="lbl">NO ALERTS MATCH</span>
    <span class="num sub"
      >{alerts.length === 0 ? 'history is empty' : 'try widening the severity filter'}</span
    >
  </div>
{:else}
  <ul class="frame" aria-label="Alerts">
    {#each filtered as a, i (a.id)}
      {@const sev = cartoSev(a.severity)}
      {@const isLast = i === filtered.length - 1}
      <li
        class="row"
        data-last={isLast}
        aria-label={`${sevLabel(sev)} · ${a.title} · ${timeAgo(a.fired_at)}`}
      >
        {#if sev === 'crit'}
          <span class="row-bar" aria-hidden="true" style:background={sevColor(sev)}></span>
        {/if}
        <!-- Sev column: vertical code stamp. -->
        <div class="sev-col">
          <span class="lbl sev-lbl" style:color={sevColor(sev)}>{sevLabel(sev)}</span>
          <span class="num sev-code">{alertCode(a)}</span>
        </div>

        <!-- Title + device. -->
        <div class="body">
          <div class="title-row">
            <span class="title">{a.title}</span>
            <Badge tone="neu" icon={Server} mono>{a.device_id.slice(0, 8)}</Badge>
            {#if a.state !== 'firing'}
              <Badge tone={a.state === 'resolved' ? 'success' : 'neutral'} mono>{a.state}</Badge>
            {/if}
          </div>
          <div class="meta num">
            {#if a.trigger_value != null}
              value <span style="color: var(--fg);">{a.trigger_value.toFixed(1)}</span>
              <span class="sep">·</span>
            {/if}
            <span>tenant.alerts</span>
          </div>
        </div>

        <!-- Ago + source. -->
        <div class="ago">
          <div class="num ago-time">{timeAgo(a.fired_at)}</div>
          <div class="num ago-src">alert-engine</div>
        </div>

        <div class="actions">
          <Button variant="stamp" size="sm" onclick={() => inspect(a)}>
            Inspect&nbsp;<Icon icon={ArrowRight} size="xs" />
          </Button>
          {#if a.state === 'firing'}
            <Button variant="ghost" size="sm">
              <Icon icon={Check} size="sm" />&nbsp;Ack
            </Button>
          {/if}
        </div>
      </li>
    {/each}
  </ul>
{/if}

<style>
  /* ── Sev tiles ─────────────────────────────────────────────── */
  .sev-row {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    margin: var(--s-5) 0 var(--s-7);
    border: 1px solid var(--line);
  }

  /* ── Toolbar ───────────────────────────────────────────────── */
  .toolbar {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    margin: var(--s-5) 0;
    flex-wrap: wrap;
  }
  .grow {
    flex: 1;
  }

  /* .seg + .search styles now live in <Segmented> + <SearchInput>. */

  .link-rules {
    display: inline-flex;
    align-items: center;
    height: 32px;
    padding: 0 var(--s-5);
    color: var(--fg-2);
    border: 1px solid var(--accent);
    background: transparent;
    border-radius: var(--r-1);
    font-family: var(--f-sans);
    font-size: 12px;
    font-weight: var(--weight-medium);
    text-decoration: none;
    transition:
      background var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out);
  }
  .link-rules:hover {
    background: var(--accent);
    color: var(--accent-fg);
    text-decoration: none;
  }

  /* ── Frame / row ───────────────────────────────────────────── */
  .frame {
    border: 1px solid var(--line);
    /* Resets so a real <ul> looks like the previous div-frame. */
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .row {
    display: grid;
    grid-template-columns: auto 1fr auto auto;
    gap: var(--s-6);
    padding: var(--s-5) var(--s-6);
    border-bottom: 1px solid var(--line);
    align-items: center;
    position: relative;
    transition: background var(--d-fast) var(--ease-out);
  }
  .row:hover {
    background: var(--bg-1);
  }
  .row[data-last='true'] {
    border-bottom: none;
  }
  .row-bar {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 2px;
  }
  .row-skel {
    display: grid;
    grid-template-columns: auto 1fr auto auto;
    gap: var(--s-6);
    padding: var(--s-5) var(--s-6);
    border-bottom: 1px solid var(--line);
    align-items: center;
  }
  .row-skel:last-child {
    border-bottom: none;
  }

  .sev-col {
    width: 56px;
    padding: var(--s-3) 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    border-right: 1px solid var(--line);
    margin-right: 4px;
  }
  .sev-lbl {
    font-size: 9px;
  }
  .sev-code {
    font-size: 10px;
    color: var(--fg-3);
  }

  .body {
    min-width: 0;
  }
  .title-row {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    flex-wrap: wrap;
    margin-bottom: 3px;
  }
  .title {
    font-size: var(--t-base);
    color: var(--fg);
    font-weight: var(--weight-medium);
  }
  .meta {
    display: flex;
    gap: var(--s-5);
    font-size: var(--t-sm);
    color: var(--fg-2);
  }
  .meta .sep {
    color: var(--fg-4);
  }

  .ago {
    text-align: right;
  }
  .ago-time {
    font-size: var(--t-sm);
    color: var(--fg-1);
  }
  .ago-src {
    font-size: 10px;
    color: var(--fg-3);
  }

  .actions {
    display: flex;
    gap: 6px;
  }

  /* ── Empty / error ─────────────────────────────────────────── */
  .empty {
    padding: var(--s-9);
    border: 1px dashed var(--line-2);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    color: var(--fg-3);
  }
  .empty .sub {
    font-size: 12px;
    color: var(--fg-2);
  }

  .error-banner {
    padding: var(--s-6);
    border: 1px solid var(--crit);
    color: var(--fg);
    display: flex;
    align-items: center;
    gap: var(--s-5);
  }
</style>
