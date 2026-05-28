<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import Button from '$lib/components/Button.svelte';
  import Divider from '$lib/components/Divider.svelte';
  import Badge from '$lib/components/Badge.svelte';
  import Icon from '$lib/components/Icon.svelte';
  import { auth } from '$lib/stores/auth.svelte';
  import { theme, type Theme } from '$lib/stores/theme.svelte';
  import { accent, type Accent } from '$lib/stores/accent.svelte';
  import { tenant } from '$lib/stores/tenant.svelte';
  import { helm, type User } from '$lib/api/client';
  import { LogOut, Bell, ScrollText, Users, ShieldCheck, ChevronRight, Building2 } from '@lucide/svelte';

  // The cartography settings is two screens fused: top half is the
  // workspace+account profile (mostly read-only), bottom half is appearance
  // toggles. Danger lives at the bottom in a hairline-crit panel.

  // Fetch the current operator so the OPERATOR row isn't a placeholder.
  let me = $state<User | null>(null);
  let meLoading = $state(true);
  onMount(async () => {
    if (!tenant.current) await tenant.refresh();
    try {
      const uid = auth.userId;
      if (uid) {
        // /users/me would be nicer; we don't have it yet, so look up via
        // /users (admin-only). Fall back gracefully on 403 for non-admins.
        const list = await helm.listUsers().catch(() => null);
        me = list?.find((u) => u.id === uid) ?? null;
      }
    } finally {
      meLoading = false;
    }
  });

  // Density: per-browser. Mirrors body[data-density] and persists in
  // localStorage so the next reload preserves the choice.
  let density = $state<'default' | 'compact'>(
    typeof document !== 'undefined'
      ? ((document.body.getAttribute('data-density') as 'default' | 'compact') ?? 'default')
      : 'default'
  );
  function setDensity(d: 'default' | 'compact') {
    density = d;
    if (typeof document !== 'undefined') {
      document.body.setAttribute('data-density', d);
      try { localStorage.setItem('helm.density', d); } catch { /* ignore */ }
    }
  }

  // Theme: same pattern as density, via the existing theme store.
  function setTheme(t: Theme) {
    theme.set(t);
  }

  // Accent: 4 hex swatches mapped to the named palette.
  const ACCENTS: { v: Accent; hex: string; label: string }[] = [
    { v: 'lime', hex: '#D4F23F', label: 'LIME' },
    { v: 'azur', hex: '#6AB8FF', label: 'AZUR' },
    { v: 'ambr', hex: '#F2B23F', label: 'AMBR' },
    { v: 'cor',  hex: '#FF7A5C', label: 'COR' }
  ];

  function signOutEverywhere() {
    // Real "revoke all sessions" is server-side work (1.0 follow-up — needs
    // a sessions table that survives JWT). For now: same behaviour as a
    // local sign-out, with the destructive label so the intent is correct
    // when the backend lands.
    auth.setToken(null);
    goto('/login');
  }

  const operatorLine = $derived.by(() => {
    if (meLoading) return 'loading…';
    if (!me) return auth.userId ? auth.userId.slice(0, 8) : '—';
    const name = me.full_name?.trim();
    return name ? `${name} · ${me.email}` : me.email;
  });
</script>

<div class="page">
  <!-- ── [05.A] Workspace ──────────────────────────────────────── -->
  <Divider stamp="[05.A]" label="WORKSPACE" />
  <section class="panel">
    <div class="row">
      <span class="lbl">TENANT</span>
      <span class="value mono">{tenant.current?.slug ?? '—'}</span>
    </div>
    <div class="row">
      <span class="lbl">PLAN</span>
      <span class="value">
        {#if tenant.current}
          <Badge tone="info" mono>{tenant.current.plan}</Badge>
          <span class="usage num">
            {tenant.current.device_count} / {tenant.current.max_devices} devices
          </span>
        {:else}
          <span class="muted">—</span>
        {/if}
      </span>
    </div>
    <div class="row">
      <span class="lbl">OPERATOR</span>
      <span class="value">{operatorLine}</span>
    </div>
    <div class="row row-last">
      <span class="lbl">MFA</span>
      <span class="value">
        {#if me?.totp_enabled}
          <Badge tone="success" mono dot>Enabled · TOTP</Badge>
        {:else}
          <Badge tone="warn" mono>Disabled</Badge>
        {/if}
        <a href="/settings/security" class="row-link">
          Manage <Icon icon={ChevronRight} size="xs" />
        </a>
      </span>
    </div>
  </section>

  <!-- ── [05.B] Areas (sub-page links) ────────────────────────── -->
  <Divider stamp="[05.B]" label="AREAS" />
  <section class="panel">
    <a class="nav-row" href="/settings/alerts">
      <span class="nav-icon"><Icon icon={Bell} size="sm" /></span>
      <div class="nav-text">
        <strong>Alerting</strong>
        <span class="nav-desc">Rules evaluated against device metrics every sample.</span>
      </div>
      <Icon icon={ChevronRight} size="sm" />
    </a>
    <a class="nav-row" href="/settings/scripts">
      <span class="nav-icon"><Icon icon={ScrollText} size="sm" /></span>
      <div class="nav-text">
        <strong>Scripts</strong>
        <span class="nav-desc">Pre-approved scripts shipped to agents via <code class="mono">run_script</code>.</span>
      </div>
      <Icon icon={ChevronRight} size="sm" />
    </a>
    <a class="nav-row" href="/settings/users">
      <span class="nav-icon"><Icon icon={Users} size="sm" /></span>
      <div class="nav-text">
        <strong>Users</strong>
        <span class="nav-desc">Invite teammates, change roles, deactivate accounts.</span>
      </div>
      <Icon icon={ChevronRight} size="sm" />
    </a>
    <a class="nav-row" href="/settings/tenants">
      <span class="nav-icon"><Icon icon={Building2} size="sm" /></span>
      <div class="nav-text">
        <strong>Tenant</strong>
        <span class="nav-desc">Plan, usage, workspace metadata.</span>
      </div>
      <Icon icon={ChevronRight} size="sm" />
    </a>
    <a class="nav-row nav-row-last" href="/settings/security">
      <span class="nav-icon"><Icon icon={ShieldCheck} size="sm" /></span>
      <div class="nav-text">
        <strong>Security</strong>
        <span class="nav-desc">Two-factor authentication for your own account.</span>
      </div>
      <Icon icon={ChevronRight} size="sm" />
    </a>
  </section>

  <!-- ── [05.C] Appearance ─────────────────────────────────────── -->
  <Divider stamp="[05.C]" label="APPEARANCE" />
  <section class="panel">
    <div class="control">
      <div class="control-text">
        <span class="lbl">THEME</span>
        <span class="control-desc">Light edition uses a chart-paper background.</span>
      </div>
      <div class="seg" role="radiogroup" aria-label="Theme">
        {#each ['dark', 'light', 'system'] as t (t)}
          <button
            type="button"
            role="radio"
            aria-checked={theme.current === t}
            class="seg-opt"
            data-active={theme.current === t}
            onclick={() => setTheme(t as Theme)}
          >{t}</button>
        {/each}
      </div>
    </div>

    <div class="control">
      <div class="control-text">
        <span class="lbl">DENSITY</span>
        <span class="control-desc">Compact tightens table rows for &gt;200-row grids.</span>
      </div>
      <div class="seg" role="radiogroup" aria-label="Density">
        <button
          type="button"
          role="radio"
          aria-checked={density === 'default'}
          class="seg-opt"
          data-active={density === 'default'}
          onclick={() => setDensity('default')}
        >regular</button>
        <button
          type="button"
          role="radio"
          aria-checked={density === 'compact'}
          class="seg-opt"
          data-active={density === 'compact'}
          onclick={() => setDensity('compact')}
        >compact</button>
      </div>
    </div>

    <div class="control control-last">
      <div class="control-text">
        <span class="lbl">ACCENT</span>
        <span class="control-desc">Used only at small sizes. Never as a background.</span>
      </div>
      <div class="swatches" role="radiogroup" aria-label="Accent">
        {#each ACCENTS as a (a.v)}
          <button
            type="button"
            role="radio"
            aria-checked={accent.current === a.v}
            class="swatch"
            data-active={accent.current === a.v}
            style:background={a.hex}
            title={a.label}
            onclick={() => accent.set(a.v)}
          >
            <span class="sr-only">{a.label}</span>
          </button>
        {/each}
      </div>
    </div>
  </section>

  <!-- ── [05.D] Danger ─────────────────────────────────────────── -->
  <Divider stamp="[05.D]" label="DANGER" />
  <section class="danger">
    <div class="danger-text">
      <strong>Sign out</strong>
      <p>
        Clears your local token. Server-side session revocation across regions
        lands with the sessions table (tracked on the 1.0 roadmap).
      </p>
    </div>
    <Button variant="destructive" onclick={signOutEverywhere}>
      <Icon icon={LogOut} size="sm" />&nbsp;Sign out
    </Button>
  </section>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: var(--s-7);
    max-width: 960px;
  }

  /* ── Generic hairline panel — used for the read-only rows and
        the appearance controls. */
  .panel {
    border: 1px solid var(--line);
    margin-top: var(--s-5);
  }

  /* ── Read-only row (TENANT / PLAN / OPERATOR / MFA). */
  .row {
    display: grid;
    grid-template-columns: 180px 1fr;
    padding: var(--s-5) var(--s-6);
    gap: var(--s-5);
    align-items: center;
    border-bottom: 1px solid var(--line);
  }
  .row-last { border-bottom: none; }
  .row .value {
    display: inline-flex;
    align-items: center;
    gap: var(--s-3);
    font-size: var(--t-base);
    color: var(--fg);
  }
  .row .value.mono { font-family: var(--f-mono); }
  .usage {
    font-size: var(--t-xs);
    color: var(--fg-3);
  }
  .muted { color: var(--fg-3); }
  .row-link {
    margin-left: auto;
    color: var(--fg-3);
    font-family: var(--f-mono);
    font-size: var(--t-2xs);
    letter-spacing: var(--tr-wide);
    text-transform: uppercase;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    text-decoration: none;
  }
  .row-link:hover { color: var(--accent); text-decoration: none; }

  /* ── Navigation row — links into sub-pages. */
  .nav-row {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: var(--s-5);
    padding: var(--s-5) var(--s-6);
    border-bottom: 1px solid var(--line);
    color: inherit;
    text-decoration: none;
    transition: background var(--d-fast) var(--ease-out);
  }
  .nav-row:hover {
    background: var(--bg-1);
    text-decoration: none;
  }
  .nav-row:hover :global(svg:last-child) { color: var(--accent); }
  .nav-row-last { border-bottom: none; }
  .nav-icon {
    width: 32px;
    height: 32px;
    border-radius: var(--r-1);
    background: var(--bg-2);
    color: var(--fg);
    display: grid;
    place-items: center;
  }
  .nav-text { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .nav-text strong { color: var(--fg); font-size: var(--t-md); }
  .nav-desc { color: var(--fg-2); font-size: var(--t-sm); }

  /* ── Appearance control rows. */
  .control {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: var(--s-5);
    padding: var(--s-5) var(--s-6);
    border-bottom: 1px solid var(--line);
    align-items: center;
  }
  .control-last { border-bottom: none; }
  .control-text { display: flex; flex-direction: column; gap: 4px; }
  .control-desc { font-size: var(--t-xs); color: var(--fg-3); }

  .seg {
    display: inline-flex;
    border: 1px solid var(--line-2);
    border-radius: var(--r-1);
    padding: 1px;
  }
  .seg-opt {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    height: 24px;
    padding: 0 var(--s-5);
    font-family: var(--f-mono);
    font-size: var(--t-xs);
    font-weight: var(--weight-medium);
    text-transform: uppercase;
    letter-spacing: var(--tr-wide);
    color: var(--fg-2);
    border-radius: var(--r-1);
    transition:
      background var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out);
  }
  .seg-opt[data-active='true'] {
    background: var(--bg-3);
    color: var(--fg);
  }

  .swatches { display: inline-flex; gap: 6px; }
  .swatch {
    width: 30px;
    height: 30px;
    border: 1px solid transparent;
    cursor: pointer;
    padding: 0;
    transition: border-color var(--d-fast) var(--ease-out);
  }
  .swatch:hover { border-color: var(--fg-2); }
  .swatch[data-active='true'] {
    border-color: var(--fg);
    outline: 1px solid var(--accent);
    outline-offset: 2px;
  }
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
  }

  /* ── Danger band — hairline crit, action on the right. */
  .danger {
    margin-top: var(--s-5);
    padding: var(--s-6);
    border: 1px solid var(--crit);
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--s-5);
  }
  .danger-text strong {
    color: var(--fg);
    font-size: var(--t-base);
    font-weight: var(--weight-medium);
  }
  .danger-text p {
    margin: 4px 0 0;
    color: var(--fg-2);
    font-size: var(--t-xs);
    max-width: 60ch;
  }
</style>
