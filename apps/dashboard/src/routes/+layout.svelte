<script lang="ts">
  import '$lib/../app.css';
  import { onMount, onDestroy } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/stores';
  import { auth } from '$lib/stores/auth.svelte';
  import { live } from '$lib/stores/live.svelte';
  import { theme } from '$lib/stores/theme.svelte';
  import ToastContainer from '$lib/components/ToastContainer.svelte';
  import Icon from '$lib/components/Icon.svelte';
  import { LayoutGrid, Bell, ScrollText, Settings, Cpu } from '@lucide/svelte';

  let { children } = $props();

  onMount(() => {
    // initialize theme apply (constructor runs once on import)
    void theme.current;
    if (auth.isAuthenticated) live.start();
  });
  onDestroy(() => live.stop());

  // Global auth gate. Any page outside `/login` requires a token; if missing
  // we bounce to login with `?next=` so we can restore the URL after sign-in.
  // Open-redirect protection lives in /login itself (must start with `/`,
  // not `//`).
  $effect(() => {
    const path = $page.url.pathname;
    if (path.startsWith('/login')) return;
    if (auth.isAuthenticated) return;
    const next = encodeURIComponent(path + $page.url.search);
    goto(`/login?next=${next}`, { replaceState: true });
  });

  const nav = [
    { href: '/', label: 'Fleet', icon: LayoutGrid, match: (p: string) => p === '/' || p.startsWith('/devices') },
    { href: '/alerts', label: 'Alerts', icon: Bell, match: (p: string) => p.startsWith('/alerts') },
    { href: '/audit', label: 'Audit', icon: ScrollText, match: (p: string) => p.startsWith('/audit') },
    { href: '/settings', label: 'Settings', icon: Settings, match: (p: string) => p.startsWith('/settings') }
  ];

  const isLogin = $derived($page.url.pathname.startsWith('/login'));
</script>

{#if isLogin}
  <main class="bare">
    {@render children()}
  </main>
{:else}
  <div class="app">
    <aside class="sidebar">
      <div class="brand">
        <Icon icon={Cpu} size="lg" />
        <strong>Helm</strong>
        <span class="conn" data-on={live.connected} title={live.connected ? 'Live' : 'Disconnected'}></span>
      </div>
      <nav>
        {#each nav as item (item.href)}
          <a href={item.href} aria-current={item.match($page.url.pathname) ? 'page' : undefined}>
            <Icon icon={item.icon} size="sm" />
            <span>{item.label}</span>
          </a>
        {/each}
      </nav>
    </aside>
    <main>
      {@render children()}
    </main>
  </div>
{/if}

<ToastContainer />

<style>
  .app {
    min-height: 100vh;
    display: grid;
    grid-template-columns: 220px 1fr;
  }
  @media (max-width: 768px) {
    .app { grid-template-columns: 1fr; }
    .sidebar { display: none; }
  }

  .sidebar {
    background: var(--color-bg-surface);
    border-right: var(--border-width) solid var(--color-border-default);
    padding: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    position: sticky;
    top: 0;
    height: 100vh;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-md);
    color: var(--color-brand-600);
  }
  .brand strong { color: var(--color-text-primary); }
  .conn {
    width: 8px;
    height: 8px;
    border-radius: var(--radius-full);
    background: var(--color-status-offline);
    margin-left: auto;
    transition: background var(--duration-base);
  }
  .conn[data-on='true'] { background: var(--color-status-online); }

  nav { display: flex; flex-direction: column; gap: 2px; }
  nav a {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    color: var(--color-text-secondary);
    text-decoration: none;
    border-radius: var(--radius-md);
    font-size: var(--text-sm);
    transition: background var(--duration-fast), color var(--duration-fast);
  }
  nav a:hover { background: var(--color-bg-subtle); color: var(--color-text-primary); }
  nav a[aria-current='page'] {
    background: var(--color-brand-50);
    color: var(--color-brand-700);
  }

  main {
    padding: var(--space-6) var(--space-8);
    min-width: 0;
  }
  main.bare {
    padding: 0;
  }
</style>
