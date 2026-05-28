<script lang="ts">
  import '$lib/../app.css';
  import { onMount, onDestroy } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/stores';
  import { auth } from '$lib/stores/auth.svelte';
  import { live } from '$lib/stores/live.svelte';
  import { theme } from '$lib/stores/theme.svelte';
  import { accent } from '$lib/stores/accent.svelte';
  import { tenant } from '$lib/stores/tenant.svelte';
  import ToastContainer from '$lib/components/ToastContainer.svelte';
  import Icon from '$lib/components/Icon.svelte';
  import HelmGlyph from '$lib/components/HelmGlyph.svelte';
  import { LayoutGrid, Siren, ScrollText, Compass, Settings2 } from '@lucide/svelte';

  let { children } = $props();

  let clockId: ReturnType<typeof setInterval> | null = null;
  let nowUtc = $state(utcStamp());

  onMount(() => {
    void theme.current;
    void accent.current;
    if (auth.isAuthenticated) {
      live.start();
      tenant.refresh();
    }
    clockId = setInterval(() => (nowUtc = utcStamp()), 1000);
  });
  onDestroy(() => {
    live.stop();
    if (clockId) clearInterval(clockId);
  });

  // ─────────────────────────────────────────────────────────────────
  // Global auth gate. Two halves: a $effect that fires `goto(/login)`
  // and a template gate that suppresses the chrome until we know we're
  // authenticated. The template gate prevents the brief flash of the
  // protected shell before the redirect fires.
  // Also refreshes the tenant when the token appears.
  // ─────────────────────────────────────────────────────────────────
  $effect(() => {
    const path = $page.url.pathname;
    if (path.startsWith('/login')) return;
    if (auth.isAuthenticated) {
      // Side-effect: ensure live stream + tenant are loaded post-login.
      live.start();
      if (!tenant.current && !tenant.loading) tenant.refresh();
      return;
    }
    const next = encodeURIComponent(path + $page.url.search);
    goto(`/login?next=${next}`, { replaceState: true });
  });

  // When the token is cleared (sign-out), clear the tenant so the next
  // login refetches fresh.
  $effect(() => {
    if (!auth.isAuthenticated) tenant.clear();
  });

  // ─────────────────────────────────────────────────────────────────
  // Nav — index-numbered like a chart legend.
  // ─────────────────────────────────────────────────────────────────
  const nav = [
    { id: 'fleet',    href: '/',            n: '01', label: 'Fleet',    icon: LayoutGrid,
      match: (p: string) => p === '/' || p.startsWith('/devices') },
    { id: 'alerts',   href: '/alerts',      n: '02', label: 'Alerts',   icon: Siren,
      match: (p: string) => p.startsWith('/alerts') },
    { id: 'audit',    href: '/audit',       n: '03', label: 'Audit',    icon: ScrollText,
      match: (p: string) => p.startsWith('/audit') },
    { id: 'system',   href: '/dev/gallery', n: '04', label: 'System',   icon: Compass,
      match: (p: string) => p.startsWith('/dev/gallery') },
    { id: 'settings', href: '/settings',    n: '05', label: 'Settings', icon: Settings2,
      match: (p: string) => p.startsWith('/settings') }
  ];

  const isLogin = $derived($page.url.pathname.startsWith('/login'));

  // ─────────────────────────────────────────────────────────────────
  // TopBar metadata derived from current path + tenant slug. The
  // breadcrumb uses the real tenant slug when loaded, falling back to
  // '—' (em dash) while it loads — never a hardcoded fake value.
  // ─────────────────────────────────────────────────────────────────
  type RouteMeta = { stamp: string; title: string; tail: string[] };

  function metaFor(path: string): RouteMeta {
    if (path === '/' || path === '') return { stamp: '01 FLEET', title: 'Fleet', tail: ['fleet'] };
    if (path.startsWith('/devices')) return { stamp: '01 FLEET', title: 'Device', tail: ['fleet', 'device'] };
    if (path.startsWith('/alerts')) return { stamp: '02 ALERTS', title: 'Alerts', tail: ['alerts'] };
    if (path.startsWith('/audit')) return { stamp: '03 AUDIT', title: 'Audit log', tail: ['audit'] };
    if (path.startsWith('/dev/gallery')) return { stamp: '04 SYSTEM', title: 'Design system', tail: ['system'] };
    if (path.startsWith('/settings/alerts')) return { stamp: '05 SETTINGS', title: 'Alert rules', tail: ['settings', 'alerts'] };
    if (path.startsWith('/settings/security')) return { stamp: '05 SETTINGS', title: 'Security', tail: ['settings', 'security'] };
    if (path.startsWith('/settings/users')) return { stamp: '05 SETTINGS', title: 'Users', tail: ['settings', 'users'] };
    if (path.startsWith('/settings/scripts')) return { stamp: '05 SETTINGS', title: 'Scripts', tail: ['settings', 'scripts'] };
    if (path.startsWith('/settings/tenants')) return { stamp: '05 SETTINGS', title: 'Tenant', tail: ['settings', 'tenants'] };
    if (path.startsWith('/settings')) return { stamp: '05 SETTINGS', title: 'Settings', tail: ['settings'] };
    return { stamp: 'HELM', title: 'Helm', tail: [] };
  }

  const meta = $derived(metaFor($page.url.pathname));
  const tenantSlug = $derived(tenant.current?.slug ?? '—');
  const crumbs = $derived([tenantSlug, ...meta.tail]);

  // ─────────────────────────────────────────────────────────────────
  // UTC clock for the chart-paper time stamp in the TopBar.
  // ─────────────────────────────────────────────────────────────────
  function utcStamp() {
    const d = new Date();
    const pad = (n: number) => String(n).padStart(2, '0');
    return `${d.getUTCFullYear()}-${pad(d.getUTCMonth() + 1)}-${pad(d.getUTCDate())} ${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())}:${pad(d.getUTCSeconds())}Z`;
  }

  // ─────────────────────────────────────────────────────────────────
  // MissionStrip — pixel cells, one per live device. When no live data
  // has arrived yet we render an empty strip (just the label + counts
  // at 0) rather than fake cells. Real state only.
  // ─────────────────────────────────────────────────────────────────
  type CellStatus = 'ok' | 'warn' | 'crit' | 'unk';

  const missionCells = $derived.by<{ id: string; status: CellStatus }[]>(() => {
    const ids = Object.keys(live.statuses);
    return ids.map((id) => {
      const s = live.statuses[id] ?? 'offline';
      const status: CellStatus =
        s === 'online' ? 'ok' :
        s === 'degraded' ? 'warn' :
        s === 'critical' || s === 'offline' ? 'crit' :
        'unk';
      return { id, status };
    });
  });

  const cellCounts = $derived.by(() => {
    const c = { ok: 0, warn: 0, crit: 0, unk: 0 };
    for (const x of missionCells) c[x.status]++;
    return c;
  });

  // ─────────────────────────────────────────────────────────────────
  // StatusBar real data. `lat` = seconds since the last live event;
  // shows `—` until the first event arrives. `host` = real
  // window.location.host. `region` is derived from the tenant slug as
  // the only honest signal we have today (no region in the schema yet).
  // ─────────────────────────────────────────────────────────────────
  let secondsSinceEvent = $state<number | null>(null);
  $effect(() => {
    // Re-compute whenever lastEventAt OR nowUtc tick changes.
    void nowUtc;
    if (!live.lastEventAt) {
      secondsSinceEvent = null;
      return;
    }
    secondsSinceEvent = Math.floor((Date.now() - live.lastEventAt) / 1000);
  });

  const host = $derived(typeof window !== 'undefined' ? window.location.host : '—');

  function navigate(href: string) {
    goto(href);
  }
</script>

{#if isLogin}
  <main class="bare">
    {@render children()}
  </main>
{:else if auth.isAuthenticated}
  <div class="app">
    <!-- ── Rail ─────────────────────────────────────────────────── -->
    <aside class="rail" aria-label="Primary navigation">
      <div class="rail-mark">
        <HelmGlyph size={26} />
      </div>

      <nav class="rail-nav">
        {#each nav as item (item.id)}
          {@const current = item.match($page.url.pathname)}
          <a
            class="rail-item"
            href={item.href}
            aria-current={current ? 'page' : undefined}
            title={item.label}
          >
            {#if current}<span class="rail-active-bar" aria-hidden="true"></span>{/if}
            <Icon icon={item.icon} size="sm" />
            <span class="rail-n">{item.n}</span>
          </a>
        {/each}
      </nav>

      <div class="rail-footer">
        <!-- Dashboard build version — sourced via Vite `define` so the
             vertical version stamp in the rail footer doesn't drift from
             package.json at deploy time. -->
        <span class="rail-version stamp">v{__APP_VERSION__}</span>
      </div>
    </aside>

    <!-- ── Right column: mission strip + topbar + screen + status -->
    <div class="col">
      <!-- ── MissionStrip ───────────────────────────────────────── -->
      <div class="mission" aria-label="Fleet status strip">
        <span class="stamp" style="color: var(--fg-3);">FLEET</span>
        <div class="mission-cells">
          {#if missionCells.length === 0}
            <span class="mission-empty stamp">awaiting telemetry…</span>
          {:else}
            {#each missionCells as c (c.id)}
              <button
                class="mc"
                data-status={c.status}
                title="{c.id.slice(0, 8)} · {c.status}"
                aria-label={`device ${c.id.slice(0, 8)} ${c.status}`}
                onclick={() => navigate(`/devices/${c.id}`)}
              ></button>
            {/each}
          {/if}
        </div>
        <div class="mission-counts num">
          <span><span class="cdot" style="background: var(--ok);"></span> {cellCounts.ok} OK</span>
          <span><span class="cdot" style="background: var(--warn);"></span> {cellCounts.warn} DEG</span>
          <span><span class="cdot" style="background: var(--crit);"></span> {cellCounts.crit} CRIT</span>
          <span style="color: var(--fg-3);">N=<span style="color: var(--fg);">{missionCells.length}</span></span>
        </div>
      </div>

      <!-- ── TopBar ─────────────────────────────────────────────── -->
      <header class="topbar">
        <div class="topbar-text">
          <div class="topbar-crumbs">
            <span class="stamp">[{meta.stamp}]</span>
            {#each crumbs as c, i (i)}
              <span class="stamp" style="color: var(--fg-2);">{c}</span>
              {#if i < crumbs.length - 1}
                <span class="stamp" style="color: var(--fg-4);">/</span>
              {/if}
            {/each}
            <span class="stamp" style="color: var(--fg-4);">·</span>
            <span class="stamp" style="color: var(--fg-2);">{nowUtc}</span>
          </div>
          <h1 class="h-1 topbar-title">{meta.title}</h1>
        </div>
      </header>

      <!-- ── Page content ───────────────────────────────────────── -->
      <main class="page">
        {@render children()}
      </main>

      <!-- ── StatusBar (terminal footer) ─────────────────────────── -->
      <footer class="statusbar">
        <span>
          <span class="cdot" style="background: {live.connected ? 'var(--ok)' : 'var(--crit)'};"></span>
          CONN:{live.connected ? 'OPEN' : 'DOWN'}
        </span>
        <span class="sep">/</span>
        <span>TNT:{tenantSlug.toUpperCase()}</span>
        {#if tenant.current}
          <span class="sep">/</span>
          <span>PLAN:{tenant.current.plan.toUpperCase()}</span>
          <span class="sep">/</span>
          <span>NODES:<span style="color: var(--fg-1);">{cellCounts.ok}/{missionCells.length}</span></span>
        {/if}
        <span class="grow"></span>
        <span>
          LAT {secondsSinceEvent == null
            ? '—'
            : secondsSinceEvent < 1
              ? '<1S'
              : secondsSinceEvent < 60
                ? `${secondsSinceEvent}S`
                : '>1M'}
        </span>
        <span class="sep">/</span>
        <span>{host.toUpperCase()}</span>
      </footer>
    </div>
  </div>
{/if}

<ToastContainer />

<style>
  .app {
    min-height: 100vh;
    display: grid;
    grid-template-columns: var(--rail-w) 1fr;
    position: relative;
    z-index: 1;
  }
  @media (max-width: 768px) {
    .app { grid-template-columns: 1fr; }
    .rail { display: none; }
  }
  .col {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  /* ── Rail ───────────────────────────────────────────────────── */
  .rail {
    position: sticky;
    top: 0;
    height: 100vh;
    background: var(--bg);
    border-right: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    z-index: 5;
  }
  .rail-mark {
    height: 56px;
    display: grid;
    place-items: center;
    border-bottom: 1px solid var(--line);
    color: var(--fg);
  }
  .rail-nav {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: var(--s-5) var(--s-3);
  }
  .rail-item {
    position: relative;
    width: 44px;
    height: 50px;
    margin: 0 auto;
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--r-1);
    color: var(--fg-2);
    cursor: pointer;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    text-decoration: none;
    transition:
      background var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out),
      border-color var(--d-fast) var(--ease-out);
  }
  .rail-item:hover {
    background: var(--bg-1);
    color: var(--fg);
    text-decoration: none;
  }
  .rail-item[aria-current='page'] {
    background: var(--bg-2);
    border-color: var(--line-2);
    color: var(--fg);
  }
  .rail-active-bar {
    position: absolute;
    left: -7px;
    top: 6px;
    bottom: 6px;
    width: 2px;
    background: var(--accent);
  }
  .rail-item[aria-current='page'] :global(svg) {
    color: var(--accent);
  }
  .rail-n {
    font-family: var(--f-mono);
    font-size: 9px;
    font-weight: 500;
    letter-spacing: var(--tr-wide);
    text-transform: uppercase;
  }
  .rail-footer {
    padding: var(--s-5) 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    border-top: 1px solid var(--line);
  }
  .rail-version {
    writing-mode: vertical-rl;
    transform: rotate(180deg);
    font-size: 9px;
  }

  /* ── MissionStrip ─────────────────────────────────────────── */
  .mission {
    height: var(--mission-h);
    border-bottom: 1px solid var(--line);
    background: var(--bg);
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 14px;
    position: sticky;
    top: 0;
    z-index: 4;
  }
  .mission-cells {
    display: flex;
    flex: 1;
    gap: 2px;
    height: 12px;
    align-items: center;
    min-width: 0;
  }
  .mission-empty {
    color: var(--fg-4);
    font-size: 9px;
  }
  .mc {
    flex: 1;
    min-width: 4px;
    max-width: 14px;
    height: 10px;
    border: none;
    padding: 0;
    cursor: pointer;
    transition: transform var(--d-fast) var(--ease-out);
  }
  .mc:hover { transform: scaleY(1.4); }
  .mc[data-status='ok']   { background: var(--ok); }
  .mc[data-status='warn'] { background: var(--warn); animation: helm-blink 3s var(--ease-in-out) infinite; }
  .mc[data-status='crit'] { background: var(--crit); animation: helm-blink 1.4s var(--ease-in-out) infinite; }
  .mc[data-status='unk']  { background: var(--neu); opacity: 0.5; }

  .mission-counts {
    display: flex;
    gap: 12px;
    font-size: 10px;
    color: var(--fg-2);
  }
  .cdot {
    display: inline-block;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    margin-right: 4px;
    vertical-align: middle;
  }

  /* ── TopBar ───────────────────────────────────────────────── */
  .topbar {
    padding: 20px 28px 16px;
    border-bottom: 1px solid var(--line);
    background: var(--bg);
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 18px;
  }
  .topbar-text { min-width: 0; }
  .topbar-crumbs {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 6px;
    flex-wrap: wrap;
  }
  .topbar-title {
    font-size: var(--t-3xl);
    letter-spacing: -0.025em;
  }

  /* ── Page wrapper ─────────────────────────────────────────── */
  .page {
    flex: 1;
    min-width: 0;
    padding: var(--s-7) var(--s-8);
  }

  /* ── StatusBar ────────────────────────────────────────────── */
  .statusbar {
    height: var(--statusbar-h);
    border-top: 1px solid var(--line);
    background: var(--bg);
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 0 14px;
    font-family: var(--f-mono);
    font-size: 10px;
    color: var(--fg-3);
    letter-spacing: var(--tr-wide);
    text-transform: uppercase;
  }
  .statusbar .sep { color: var(--fg-4); }
  .statusbar .grow { flex: 1; }

  main.bare { padding: 0; }
</style>
