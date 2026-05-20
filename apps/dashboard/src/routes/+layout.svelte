<script lang="ts">
  import '$lib/../app.css';
  import { onMount, onDestroy } from 'svelte';
  import { page } from '$app/stores';
  import { auth } from '$lib/stores/auth.svelte';
  import { live } from '$lib/stores/live.svelte';

  let { children } = $props();

  onMount(() => {
    if (auth.isAuthenticated) live.start();
  });
  onDestroy(() => live.stop());
</script>

<div class="app">
  <header>
    <div class="brand">
      <span class="logo" aria-hidden="true">⎈</span>
      <strong>Helm</strong>
      <span class="conn" data-on={live.connected} title={live.connected ? 'Live' : 'Disconnected'}></span>
    </div>
    <nav>
      <a href="/" aria-current={$page.url.pathname === '/' ? 'page' : undefined}>Fleet</a>
      <a href="/alerts" aria-current={$page.url.pathname.startsWith('/alerts') ? 'page' : undefined}>Alerts</a>
      <a href="/audit" aria-current={$page.url.pathname.startsWith('/audit') ? 'page' : undefined}>Audit</a>
      <a href="/settings" aria-current={$page.url.pathname.startsWith('/settings') ? 'page' : undefined}>Settings</a>
    </nav>
  </header>
  <main>
    {@render children()}
  </main>
</div>

<style>
  .app {
    min-height: 100vh;
    display: flex;
    flex-direction: column;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--space-8);
    padding: var(--space-3) var(--space-6);
    background: var(--color-bg-surface);
    border-bottom: var(--border-width) solid var(--color-border-default);
    position: sticky;
    top: 0;
    z-index: var(--z-sticky);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-md);
  }
  .logo {
    color: var(--color-brand-600);
    font-size: var(--text-lg);
  }
  .conn {
    width: 8px;
    height: 8px;
    border-radius: var(--radius-full);
    background: var(--color-status-offline);
    margin-left: var(--space-2);
  }
  .conn[data-on='true'] {
    background: var(--color-status-online);
  }
  nav {
    display: flex;
    gap: var(--space-4);
  }
  nav a {
    color: var(--color-text-secondary);
    font-size: var(--text-sm);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
  }
  nav a[aria-current='page'] {
    color: var(--color-text-primary);
    background: var(--color-bg-subtle);
  }
  main {
    flex: 1;
    padding: var(--space-6);
  }
</style>
