<script lang="ts">
  import { goto } from '$app/navigation';
  import Card from '$lib/components/Card.svelte';
  import Button from '$lib/components/Button.svelte';
  import ThemeSwitch from '$lib/components/ThemeSwitch.svelte';
  import { auth } from '$lib/stores/auth.svelte';
  import { theme } from '$lib/stores/theme.svelte';

  function signOut() {
    auth.setToken(null);
    goto('/login');
  }

  function setDensity(d: 'default' | 'compact') {
    if (typeof document !== 'undefined') {
      document.body.setAttribute('data-density', d);
      localStorage.setItem('helm.density', d);
    }
  }
  const currentDensity = $state<'default' | 'compact'>(
    typeof document !== 'undefined' ? ((document.body.getAttribute('data-density') as 'default' | 'compact') ?? 'default') : 'default'
  );
</script>

<header class="title-row">
  <h1>Settings</h1>
</header>

<div class="grid">
  <Card title="Appearance" subtitle="Visual preferences, per-browser.">
    <div class="row">
      <span class="label">Theme</span>
      <ThemeSwitch />
    </div>
    <div class="row">
      <span class="label">Density</span>
      <div class="seg" role="radiogroup" aria-label="Density">
        <button
          type="button"
          role="radio"
          aria-checked={currentDensity === 'default'}
          class="opt" data-active={currentDensity === 'default'}
          onclick={() => setDensity('default')}
        >Default</button>
        <button
          type="button"
          role="radio"
          aria-checked={currentDensity === 'compact'}
          class="opt" data-active={currentDensity === 'compact'}
          onclick={() => setDensity('compact')}
        >Compact</button>
      </div>
    </div>
  </Card>

  <Card title="Alerting" subtitle="Rules evaluated against device metrics.">
    <p class="card-text">Create rules to fire alerts when CPU, memory, disk or temperature cross thresholds for a sustained window.</p>
    <a href="/settings/alerts" class="card-link">Manage alert rules →</a>
  </Card>

  <Card title="Security" subtitle="Two-factor authentication and session security.">
    <p class="card-text">Enable TOTP to require a code from your authenticator app at every login.</p>
    <a href="/settings/security" class="card-link">Manage TOTP →</a>
  </Card>

  <Card title="Users" subtitle="Invite teammates, change roles, deactivate accounts.">
    <p class="card-text">Admins and owners can manage who has access to this tenant.</p>
    <a href="/settings/users" class="card-link">Manage users →</a>
  </Card>

  <Card title="Scripts" subtitle="Pre-approved scripts shipped to agents via run_script.">
    <p class="card-text">Author the scripts the fleet is allowed to run. Each version is pinned by SHA-256.</p>
    <a href="/settings/scripts" class="card-link">Manage scripts →</a>
  </Card>

  <Card title="Tenant" subtitle="Workspace info — plan, device usage, slug.">
    <p class="card-text">View the active tenant's details and quota. Multi-tenant switching is on the roadmap.</p>
    <a href="/settings/tenants" class="card-link">View tenant →</a>
  </Card>

  <Card title="Session" subtitle="Sign out clears your local token; it does not revoke server-side.">
    <Button variant="destructive" onclick={signOut}>Sign out</Button>
  </Card>

  <Card title="About" subtitle="This Helm instance">
    <dl>
      <dt>Theme preference</dt><dd>{theme.current}</dd>
      <dt>Tenant scope</dt><dd>From your JWT</dd>
    </dl>
  </Card>
</div>

<style>
  .title-row { margin-bottom: var(--space-4); }
  h1 { margin: 0; font-size: var(--text-xl); font-weight: var(--weight-semibold); }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    gap: var(--space-4);
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: var(--space-2) 0;
    border-bottom: var(--border-width) solid var(--color-border-default);
    font-size: var(--text-sm);
    color: var(--color-text-secondary);
  }
  .row:last-child { border-bottom: none; }
  .seg { display: inline-flex; background: var(--color-bg-subtle); padding: 2px; border-radius: var(--radius-md); gap: 2px; }
  .opt {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    padding: var(--space-1) var(--space-3);
    border-radius: var(--radius-sm);
    font: inherit;
    font-size: var(--text-xs);
    color: var(--color-text-secondary);
  }
  .opt[data-active='true'] {
    background: var(--color-bg-surface);
    color: var(--color-text-primary);
    box-shadow: var(--shadow-xs);
  }
  dl { display: grid; grid-template-columns: 140px 1fr; gap: var(--space-2); margin: 0; font-size: var(--text-sm); }
  dt { color: var(--color-text-tertiary); }
  dd { margin: 0; }
  .card-text {
    margin: 0 0 var(--space-3);
    color: var(--color-text-secondary);
    font-size: var(--text-sm);
    line-height: var(--leading-base);
  }
  .card-link {
    color: var(--color-brand-600);
    font-size: var(--text-sm);
    text-decoration: none;
    font-weight: var(--weight-medium);
  }
  .card-link:hover { text-decoration: underline; }
</style>
