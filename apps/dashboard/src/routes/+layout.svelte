<script lang="ts">
  import '#lib/../app.css';
  import { onMount, onDestroy } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/stores';
  import { auth } from '#lib/stores/auth.svelte';
  import { live } from '#lib/stores/live.svelte';
  import { theme } from '#lib/stores/theme.svelte';
  import { accent } from '#lib/stores/accent.svelte';
  import { tenant } from '#lib/stores/tenant.svelte';
  import { fleet } from '#lib/stores/fleet.svelte';
  import ToastContainer from '#lib/components/ToastContainer.svelte';
  import Icon from '#lib/components/Icon.svelte';
  import HelmGlyph from '#lib/components/HelmGlyph.svelte';
  import Kbd from '#lib/components/Kbd.svelte';
  import CommandPalette from '#lib/components/CommandPalette.svelte';
  import Drawer from '#lib/components/Drawer.svelte';
  import {
    LayoutGrid,
    Siren,
    ScrollText,
    Compass,
    Settings2,
    Search,
    Bell,
    User,
    LogOut,
    Menu,
  } from '@lucide/svelte';

  let { children } = $props();

  let clockId: ReturnType<typeof setInterval> | null = null;
  let nowUtc = $state(utcStamp());
  let cmdOpen = $state(false);
  // Mobile nav sheet — the rail is hidden ≤768px, so this exposes the same
  // primary-nav targets through a bottom drawer behind a hamburger.
  let navOpen = $state(false);

  onMount(() => {
    // Touch the theme + accent stores so their constructors run on the
    // client and persist their initial reads back to <html>. The auth
    // gate effect below owns live.start() + tenant.refresh() — keeping
    // it all in one place stops races / double-starts.
    void theme.current;
    void accent.current;
    clockId = setInterval(() => (nowUtc = utcStamp()), 1000);

    // Global ⌘K / Ctrl+K to open the command palette.
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        cmdOpen = !cmdOpen;
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });
  onDestroy(() => {
    live.stop();
    if (clockId) clearInterval(clockId);
  });

  function signOut() {
    auth.setToken(null);
    goto('/login');
  }

  // Map a breadcrumb segment back to a clickable URL. Tenant slug
  // → root /, every other crumb → /<segment> (the only exception is the
  // device-detail page where we drop the "device" tail since there's no
  // /devices index page worth linking to).
  function crumbHref(crumb: string, i: number): string | null {
    if (i === 0) return '/'; // tenant slug → fleet
    if (crumb === 'fleet') return '/';
    if (crumb === 'alerts') return '/alerts';
    if (crumb === 'audit') return '/audit';
    if (crumb === 'system') return '/dev/gallery';
    if (crumb === 'settings') return '/settings';
    // Settings sub-pages — link to themselves.
    if (['security', 'users', 'scripts', 'tenants'].includes(crumb)) {
      return `/settings/${crumb}`;
    }
    if (crumb === 'device') return null; // current-device, not navigable
    return null;
  }

  // ─────────────────────────────────────────────────────────────────
  // Auth gate.
  //
  // Effect 1 — redirect-only. Depends ONLY on path + auth.isAuthenticated.
  // No reads of tenant state, so a failed tenant fetch can't trigger
  // a re-run (which would re-fire the redirect / re-fire refresh and
  // loop). The template also guards on `auth.isAuthenticated` so the
  // chrome doesn't flash before the redirect lands.
  //
  // Effect 2 — token transitions. Fires only when `auth.token` itself
  // changes (login → start live + refresh tenant; logout → stop live +
  // clear tenant). Reading `auth.token` directly (not via the
  // `isAuthenticated` getter) gives a single tracked dep.
  // ─────────────────────────────────────────────────────────────────
  $effect(() => {
    const path = $page.url.pathname;
    if (path.startsWith('/login')) return;
    if (auth.isAuthenticated) return;
    const next = encodeURIComponent(path + $page.url.search);
    goto(`/login?next=${next}`, { replaceState: true });
  });

  $effect(() => {
    const t = auth.token; // single dep
    if (t) {
      live.start();
      // Fire-and-forget; each store handles its own loading + error, and
      // a failure (e.g. revoked token) bubbles through the api client's
      // 401 hook which clears the token, which fires THIS effect again
      // with t=null — landing in the else branch and stopping the loop.
      tenant.refresh();
      fleet.refresh();
    } else {
      live.stop();
      tenant.clear();
      fleet.clear();
    }
  });

  // ─────────────────────────────────────────────────────────────────
  // Nav — index-numbered like a chart legend.
  // ─────────────────────────────────────────────────────────────────
  const nav = [
    {
      id: 'fleet',
      href: '/',
      n: '01',
      label: 'Fleet',
      icon: LayoutGrid,
      match: (p: string) => p === '/' || p.startsWith('/devices'),
    },
    {
      id: 'alerts',
      href: '/alerts',
      n: '02',
      label: 'Alerts',
      icon: Siren,
      match: (p: string) => p.startsWith('/alerts'),
    },
    {
      id: 'audit',
      href: '/audit',
      n: '03',
      label: 'Audit',
      icon: ScrollText,
      match: (p: string) => p.startsWith('/audit'),
    },
    {
      id: 'system',
      href: '/dev/gallery',
      n: '04',
      label: 'System',
      icon: Compass,
      match: (p: string) => p.startsWith('/dev/gallery'),
    },
    {
      id: 'settings',
      href: '/settings',
      n: '05',
      label: 'Settings',
      icon: Settings2,
      match: (p: string) => p.startsWith('/settings'),
    },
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
    if (path.startsWith('/devices'))
      return { stamp: '01 FLEET', title: 'Device', tail: ['fleet', 'device'] };
    if (path.startsWith('/alerts'))
      return { stamp: '02 ALERTS', title: 'Alerts', tail: ['alerts'] };
    if (path.startsWith('/audit'))
      return { stamp: '03 AUDIT', title: 'Audit log', tail: ['audit'] };
    if (path.startsWith('/dev/gallery'))
      return { stamp: '04 SYSTEM', title: 'Design system', tail: ['system'] };
    if (path.startsWith('/settings/alerts'))
      return { stamp: '05 SETTINGS', title: 'Alert rules', tail: ['settings', 'alerts'] };
    if (path.startsWith('/settings/security'))
      return { stamp: '05 SETTINGS', title: 'Security', tail: ['settings', 'security'] };
    if (path.startsWith('/settings/users'))
      return { stamp: '05 SETTINGS', title: 'Users', tail: ['settings', 'users'] };
    if (path.startsWith('/settings/scripts'))
      return { stamp: '05 SETTINGS', title: 'Scripts', tail: ['settings', 'scripts'] };
    if (path.startsWith('/settings/tenants'))
      return { stamp: '05 SETTINGS', title: 'Tenant', tail: ['settings', 'tenants'] };
    if (path.startsWith('/settings'))
      return { stamp: '05 SETTINGS', title: 'Settings', tail: ['settings'] };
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
  // MissionStrip + StatusBar both read straight off the fleet store —
  // which hydrates from /devices on auth then merges WS overrides, so
  // there's always real state to show (instead of waiting for the next
  // WS status change event, which only fires on TRANSITIONS).
  // ─────────────────────────────────────────────────────────────────
  const missionCells = $derived(fleet.cells);
  const cellCounts = $derived(fleet.counts);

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
  <!-- Skip link — visually hidden until keyboard-focused, lets users skip
       past the rail / mission strip / topbar in one keystroke. Anchors
       on the <main id="main-content"> below. -->
  <a class="skip" href="#main-content">Skip to main content</a>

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
              {@const word =
                c.status === 'ok'
                  ? 'online'
                  : c.status === 'warn'
                    ? 'degraded'
                    : c.status === 'crit'
                      ? 'critical'
                      : 'unknown'}
              <button
                class="mc"
                data-status={c.status}
                title="{c.hostname} · {word}"
                aria-label={`device ${c.hostname} status ${word}`}
                onclick={() => navigate(`/devices/${c.id}`)}
              ></button>
            {/each}
          {/if}
        </div>
        <div class="mission-counts num">
          <span><span class="cdot" style="background: var(--ok);"></span> {cellCounts.ok} OK</span>
          <span
            ><span class="cdot" style="background: var(--warn);"></span> {cellCounts.warn} DEG</span
          >
          <span
            ><span class="cdot" style="background: var(--crit);"></span>
            {cellCounts.crit} CRIT</span
          >
          <span style="color: var(--fg-3);"
            >N=<span style="color: var(--fg);">{cellCounts.total}</span></span
          >
        </div>
      </div>

      <!-- ── TopBar ─────────────────────────────────────────────── -->
      <header class="topbar">
        <div class="topbar-lead">
          <button
            type="button"
            class="navtoggle"
            aria-label="Open navigation"
            aria-expanded={navOpen}
            onclick={() => (navOpen = true)}
          >
            <Icon icon={Menu} size="sm" />
          </button>
          <div class="topbar-text">
            <div class="topbar-crumbs">
              <span class="stamp">[{meta.stamp}]</span>
              {#each crumbs as c, i (i)}
                {@const href = crumbHref(c, i)}
                {#if href}
                  <a class="stamp crumb crumb-link" {href}>{c}</a>
                {:else}
                  <span class="stamp crumb">{c}</span>
                {/if}
                {#if i < crumbs.length - 1}
                  <span class="stamp crumb-sep">/</span>
                {/if}
              {/each}
              <span class="stamp crumb-sep">·</span>
              <span class="stamp" style="color: var(--fg-2);">{nowUtc}</span>
            </div>
            <h1 class="h-1 topbar-title">{meta.title}</h1>
          </div>
        </div>

        <!-- Right-side actions: command-palette launcher, alert bell with
             unseen-count dot, account, sign-out. The launcher button is a
             non-form-control trigger that opens the same palette ⌘K does. -->
        <div class="topbar-actions">
          <button
            type="button"
            class="cmd-launcher"
            aria-label="Open command palette"
            onclick={() => (cmdOpen = true)}
          >
            <Icon icon={Search} size="xs" />
            <span>Search</span>
            <span class="cmd-kbd"><Kbd keys={['⌘']} /><Kbd keys={['K']} /></span>
          </button>

          <a class="iconbtn" href="/alerts" aria-label="Alerts" title="Alerts">
            <Icon icon={Bell} size="sm" />
            {#if cellCounts.crit > 0}<span class="iconbtn-dot" aria-hidden="true"></span>{/if}
          </a>

          <a class="iconbtn" href="/settings" aria-label="Account" title="Account">
            <Icon icon={User} size="sm" />
          </a>

          <button
            type="button"
            class="signout"
            aria-label="Sign out"
            title="Sign out"
            onclick={signOut}
          >
            <Icon icon={LogOut} size="xs" />
            <span>Sign out</span>
          </button>
        </div>
      </header>

      <!-- ── Page content ───────────────────────────────────────── -->
      <main id="main-content" class="page" tabindex="-1">
        {@render children()}
      </main>

      <!-- ── StatusBar (terminal footer) ─────────────────────────── -->
      <footer class="statusbar">
        <span>
          <span class="cdot" style="background: {live.connected ? 'var(--ok)' : 'var(--crit)'};"
          ></span>
          CONN:{live.connected ? 'OPEN' : 'DOWN'}
        </span>
        <span class="sep">/</span>
        <span>TNT:{tenantSlug.toUpperCase()}</span>
        {#if tenant.current}
          <span class="sep">/</span>
          <span>PLAN:{tenant.current.plan.toUpperCase()}</span>
          <span class="sep">/</span>
          <span
            >NODES:<span style="color: var(--fg-1);">{cellCounts.ok}/{cellCounts.total}</span></span
          >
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

<CommandPalette bind:open={cmdOpen} />

<!-- Mobile nav sheet — same targets as the rail, shown ≤768px where the
     rail is hidden. -->
<Drawer bind:open={navOpen} side="bottom" title="Navigate" onclose={() => (navOpen = false)}>
  {#snippet body()}
    <nav class="mobilenav" aria-label="Primary navigation">
      {#each nav as item (item.id)}
        {@const current = item.match($page.url.pathname)}
        <a
          class="mobilenav-item"
          href={item.href}
          aria-current={current ? 'page' : undefined}
          onclick={() => (navOpen = false)}
        >
          <Icon icon={item.icon} size="sm" />
          <span class="mobilenav-label">{item.label}</span>
          <span class="mobilenav-n stamp">{item.n}</span>
        </a>
      {/each}
    </nav>
  {/snippet}
</Drawer>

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
    .app {
      grid-template-columns: 1fr;
    }
    .rail {
      display: none;
    }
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
    /* Inside the item, anchored to the left edge — looks correct on
       both dark and chart-paper themes (the old `left: -7px` bled into
       the bg-grid backdrop on light). */
    position: absolute;
    left: 0;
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
  .mc:hover {
    transform: scaleY(1.4);
  }
  .mc:focus-visible {
    transform: scaleY(1.6);
    outline: 1px solid var(--accent);
    outline-offset: 1px;
  }
  .mc[data-status='ok'] {
    background: var(--ok);
  }
  .mc[data-status='warn'] {
    background: var(--warn);
  }
  /* Crit gets a slower 2s blink to be noticeable at fleet-overview
     distance without being distracting at the operator's desk. Warn
     no longer blinks — the colour is enough. Both gated on
     prefers-reduced-motion. */
  .mc[data-status='crit'] {
    background: var(--crit);
    animation: helm-blink 2s var(--ease-in-out) infinite;
  }
  .mc[data-status='unk'] {
    background: var(--neu);
    opacity: 0.5;
  }
  @media (prefers-reduced-motion: reduce) {
    .mc[data-status='crit'] {
      animation: none;
    }
  }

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
    flex-wrap: wrap;
  }
  .topbar-lead {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    min-width: 0;
  }
  .topbar-text {
    min-width: 0;
  }
  /* Hamburger — only present once the rail is hidden (≤768px). Opens the
     mobile nav drawer. Square hairline button matching .iconbtn. */
  .navtoggle {
    display: none;
    width: 34px;
    height: 34px;
    flex-shrink: 0;
    background: transparent;
    border: 1px solid var(--line);
    border-radius: var(--r-1);
    color: var(--fg-1);
    cursor: pointer;
    place-items: center;
    transition:
      background var(--d-fast) var(--ease-out),
      border-color var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out);
  }
  .navtoggle:hover {
    background: var(--bg-1);
    border-color: var(--line-2);
    color: var(--fg);
  }
  @media (max-width: 768px) {
    .navtoggle {
      display: grid;
    }
  }
  .topbar-crumbs {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 6px;
    flex-wrap: wrap;
  }
  .crumb {
    color: var(--fg-2);
  }
  .crumb-link {
    color: var(--fg-2);
    text-decoration: none;
    transition: color var(--d-fast) var(--ease-out);
  }
  .crumb-link:hover {
    color: var(--accent);
    text-decoration: none;
  }
  .crumb-sep {
    color: var(--fg-4);
  }
  .topbar-title {
    font-size: var(--t-3xl);
    letter-spacing: -0.025em;
  }

  /* Right-side actions */
  .topbar-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    padding-bottom: 4px;
  }
  .cmd-launcher {
    height: 30px;
    padding: 0 10px;
    background: transparent;
    border: 1px solid var(--line);
    border-radius: var(--r-1);
    cursor: pointer;
    color: var(--fg-2);
    font-family: var(--f-mono);
    font-size: 11px;
    letter-spacing: var(--tr-wide);
    text-transform: uppercase;
    display: inline-flex;
    align-items: center;
    gap: 10px;
    transition:
      background var(--d-fast) var(--ease-out),
      border-color var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out);
  }
  .cmd-launcher:hover {
    background: var(--bg-1);
    border-color: var(--line-2);
    color: var(--fg);
  }
  .cmd-kbd {
    display: inline-flex;
    gap: 3px;
  }
  /* Below ~900 px the topbar gets crowded; collapse the launcher to
     icon-only so the bell + account + sign-out actions still fit on
     one row. ⌘K still opens it. */
  @media (max-width: 900px) {
    .cmd-launcher span {
      display: none;
    }
    .cmd-launcher {
      padding: 0 var(--s-4);
    }
  }

  /* IconButton variants — small hairline square */
  .iconbtn {
    position: relative;
    width: 30px;
    height: 30px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--r-1);
    cursor: pointer;
    color: var(--fg-1);
    display: grid;
    place-items: center;
    text-decoration: none;
    transition:
      background var(--d-fast) var(--ease-out),
      border-color var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out);
  }
  .iconbtn:hover {
    background: var(--bg-1);
    border-color: var(--line-2);
    color: var(--fg);
    text-decoration: none;
  }
  .iconbtn-dot {
    position: absolute;
    top: 4px;
    right: 4px;
    width: 6px;
    height: 6px;
    background: var(--crit);
    border-radius: 50%;
  }

  /* Sign-out — visually-distinct mono stamp button (matches Button stamp
     variant but inline so we don't have to wire a click handler through
     a generic button just to call signOut). */
  .signout {
    height: 30px;
    padding: 0 10px;
    background: transparent;
    border: 1px solid var(--line);
    border-radius: var(--r-1);
    cursor: pointer;
    color: var(--fg-2);
    font-family: var(--f-mono);
    font-size: 11px;
    letter-spacing: var(--tr-wider);
    text-transform: uppercase;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    transition:
      background var(--d-fast) var(--ease-out),
      border-color var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out);
  }
  .signout:hover {
    border-color: var(--accent);
    color: var(--accent);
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
  .statusbar .sep {
    color: var(--fg-4);
  }
  .statusbar .grow {
    flex: 1;
  }

  main.bare {
    padding: 0;
  }

  /* ── Mobile nav (inside the bottom Drawer) ─────────────────────── */
  .mobilenav {
    display: flex;
    flex-direction: column;
  }
  .mobilenav-item {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    padding: var(--s-5) var(--s-4);
    color: var(--fg-1);
    text-decoration: none;
    border-bottom: 1px solid var(--line);
    transition: background var(--d-fast) var(--ease-out);
  }
  .mobilenav-item:last-child {
    border-bottom: none;
  }
  .mobilenav-item:hover,
  .mobilenav-item:focus-visible {
    background: var(--bg-1);
    color: var(--fg);
    text-decoration: none;
  }
  .mobilenav-item[aria-current='page'] {
    color: var(--fg);
  }
  .mobilenav-item[aria-current='page'] :global(svg) {
    color: var(--accent);
  }
  .mobilenav-label {
    flex: 1;
    font-size: var(--t-base);
    font-weight: var(--weight-medium);
  }
  .mobilenav-n {
    color: var(--fg-3);
    font-size: 10px;
  }

  /* Skip link — hidden until keyboard focus reveals it at the top-left,
     over everything else. Click / Enter jumps focus past the rail and
     into the page <main>. */
  .skip {
    position: fixed;
    top: var(--s-4);
    left: var(--s-4);
    z-index: var(--z-tooltip);
    padding: var(--s-3) var(--s-5);
    background: var(--accent);
    color: var(--accent-fg);
    font-family: var(--f-mono);
    font-size: var(--t-sm);
    font-weight: var(--weight-medium);
    text-transform: uppercase;
    letter-spacing: var(--tr-wide);
    text-decoration: none;
    border-radius: var(--r-1);
    transform: translateY(-200%);
    transition: transform var(--d-fast) var(--ease-out);
  }
  .skip:focus {
    transform: translateY(0);
  }
</style>
