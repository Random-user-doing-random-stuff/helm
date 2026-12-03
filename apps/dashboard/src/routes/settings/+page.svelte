<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import Button from '#lib/components/Button.svelte';
  import Divider from '#lib/components/Divider.svelte';
  import Badge from '#lib/components/Badge.svelte';
  import Icon from '#lib/components/Icon.svelte';
  import Segmented from '#lib/components/Segmented.svelte';
  import { auth } from '#lib/stores/auth.svelte';
  import { theme, type Theme } from '#lib/stores/theme.svelte';
  import { accent, type Accent } from '#lib/stores/accent.svelte';
  import { tenant } from '#lib/stores/tenant.svelte';
  import { helm, type User } from '#lib/api/client';
  import { LogOut, ChevronRight } from '@lucide/svelte';

  // The cartography settings is a flat hairline screen, not a hub of
  // glossy cards. Sections [05.A..D] match `helm2/screen-settings.jsx`
  // exactly:
  //
  //   [05.A] WORKSPACE   — tenant / plan / operator / MFA  (read-only rows)
  //   [05.B] AREAS       — sub-page links (alert rules / scripts / users)
  //   [05.C] APPEARANCE  — theme / density / accent  (segmented + swatches)
  //   [05.D] DANGER      — sign out (and eventually session revoke)
  //
  // The previous "iconified Areas cards" pattern is gone — replaced by
  // flat rows that match the workspace rows visually, so the page reads
  // as one consistent ledger instead of a card-grid sub-page hub.

  let me = $state<User | null>(null);
  let meLoading = $state(true);
  onMount(async () => {
    if (!tenant.current) await tenant.refresh();
    try {
      // Single round-trip via /users/me. Replaces the older path that
      // fetched the entire listUsers() (admin-only, 403-spammy) just to
      // find one row. Any authenticated user can hit /me.
      me = await helm.currentUser().catch(() => null);
    } finally {
      meLoading = false;
    }
  });

  // Density: per-browser. Mirrors body[data-density] and persists in
  // localStorage so the next reload preserves the choice.
  let density = $state<'regular' | 'compact'>(
    typeof document !== 'undefined'
      ? (() => {
          // Tolerate the legacy 'default' value persisted from before the
          // rename so a returning user with localStorage doesn't get
          // stuck in a non-matching state.
          const v = document.body.getAttribute('data-density');
          return v === 'compact' ? 'compact' : 'regular';
        })()
      : 'regular',
  );
  function setDensity(d: 'regular' | 'compact') {
    density = d;
    if (typeof document !== 'undefined') {
      document.body.setAttribute('data-density', d);
      try {
        localStorage.setItem('helm.density', d);
      } catch {
        /* ignore */
      }
    }
  }

  function setTheme(t: Theme) {
    theme.set(t);
  }

  const ACCENTS: { v: Accent; hex: string; label: string }[] = [
    { v: 'lime', hex: '#D4F23F', label: 'LIME' },
    { v: 'azur', hex: '#6AB8FF', label: 'AZUR' },
    { v: 'ambr', hex: '#F2B23F', label: 'AMBR' },
    { v: 'cor', hex: '#FF7A5C', label: 'COR' },
  ];

  function signOutEverywhere() {
    // Real "revoke all sessions" is server-side work (1.0 follow-up —
    // needs a sessions table that survives JWT). For now: same as a
    // local sign-out, with the destructive label so the intent is
    // correct when the backend lands.
    auth.setToken(null);
    goto('/login');
  }

  const operatorLine = $derived.by(() => {
    if (meLoading) return 'loading…';
    if (!me) return auth.userId ? auth.userId.slice(0, 8) : '—';
    const name = me.full_name?.trim();
    return name ? `${name} · ${me.email}` : me.email;
  });

  // Areas — flat hairline rows. Each `meta` is a function so the value
  // is recomputed reactively (e.g. MFA reflects me?.totp_enabled once
  // /users/me resolves). Returns '—' until known.
  const areas = $derived([
    { href: '/settings/alerts', label: 'ALERT RULES', meta: 'manage' },
    { href: '/settings/scripts', label: 'SCRIPTS', meta: 'manage' },
    { href: '/settings/users', label: 'USERS', meta: 'manage' },
    { href: '/settings/tenants', label: 'TENANT INFO', meta: 'view' },
    {
      href: '/settings/security',
      label: 'MY SECURITY',
      meta: meLoading ? '—' : me?.totp_enabled ? 'enabled' : 'disabled',
    },
  ]);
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
      </span>
    </div>
  </section>

  <!-- ── [05.B] Areas ──────────────────────────────────────────── -->
  <Divider stamp="[05.B]" label="AREAS" />
  <section class="panel">
    {#each areas as a, i (a.href)}
      <a class="row row-link" href={a.href} data-last={i === areas.length - 1}>
        <span class="lbl">{a.label}</span>
        <span class="value">
          <span class="num meta">{a.meta}</span>
          <Icon icon={ChevronRight} size="sm" />
        </span>
      </a>
    {/each}
  </section>

  <!-- ── [05.C] Appearance ─────────────────────────────────────── -->
  <Divider stamp="[05.C]" label="APPEARANCE" />
  <section class="panel">
    <div class="control">
      <div class="control-text">
        <span class="lbl">THEME</span>
        <span class="control-desc">Light edition uses a chart-paper background.</span>
      </div>
      <Segmented
        value={theme.current}
        ariaLabel="Theme"
        options={[
          { value: 'dark', label: 'dark' },
          { value: 'light', label: 'light' },
          { value: 'system', label: 'system' },
        ]}
        onchange={(v) => setTheme(v as Theme)}
      />
    </div>

    <div class="control">
      <div class="control-text">
        <span class="lbl">DENSITY</span>
        <span class="control-desc">Compact tightens table rows for &gt;200-row grids.</span>
      </div>
      <Segmented
        value={density}
        ariaLabel="Density"
        options={[
          { value: 'default', label: 'regular' },
          { value: 'compact', label: 'compact' },
        ]}
        onchange={(v) => setDensity(v as 'regular' | 'compact')}
      />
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
        Clears your local token. Server-side session revocation across regions lands with the
        sessions table (tracked on the 1.0 roadmap).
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
    max-width: 720px;
  }

  /* ── Generic hairline panel — same for read-only rows, sub-page
        link rows, and appearance controls. */
  .panel {
    border: 1px solid var(--line);
    margin-top: var(--s-5);
  }

  /* ── Row — used by both Workspace + Areas. The grid keeps the lbl
        column aligned across both sections so the page reads as one
        flat ledger. */
  .row {
    display: grid;
    grid-template-columns: 180px 1fr;
    padding: var(--s-5) var(--s-6);
    gap: var(--s-5);
    align-items: center;
    border-bottom: 1px solid var(--line);
    color: inherit;
    text-decoration: none;
    transition: background var(--d-fast) var(--ease-out);
  }
  .row-last,
  .row[data-last='true'] {
    border-bottom: none;
  }

  /* Link row — same shape, hover tint, accent on the trailing icon. */
  .row-link {
    cursor: pointer;
  }
  .row-link:hover {
    background: var(--bg-1);
    text-decoration: none;
  }
  .row-link:hover :global(svg) {
    color: var(--accent);
  }
  .row-link .meta {
    font-size: var(--t-xs);
    color: var(--fg-3);
    text-transform: uppercase;
    letter-spacing: var(--tr-wide);
    margin-right: var(--s-3);
  }

  .row .value {
    display: inline-flex;
    align-items: center;
    gap: var(--s-3);
    font-size: var(--t-base);
    color: var(--fg);
  }
  .row .value.mono {
    font-family: var(--f-mono);
  }
  .usage {
    font-size: var(--t-xs);
    color: var(--fg-3);
  }
  .muted {
    color: var(--fg-3);
  }

  @media (max-width: 720px) {
    /* Stack the label above the value on narrow viewports. The link
       row keeps its "meta · →" right-aligned via flex inside the
       value cell. */
    .row {
      grid-template-columns: 1fr;
      gap: var(--s-2);
    }
    .row-link .value {
      justify-content: flex-end;
    }
  }

  /* ── Appearance control rows. */
  .control {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: var(--s-5);
    padding: var(--s-5) var(--s-6);
    border-bottom: 1px solid var(--line);
    align-items: center;
  }
  .control-last {
    border-bottom: none;
  }
  .control-text {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .control-desc {
    font-size: var(--t-xs);
    color: var(--fg-3);
  }
  @media (max-width: 720px) {
    .control {
      grid-template-columns: 1fr;
    }
  }

  /* Segmented control styling moved to <Segmented> DS component. */

  .swatches {
    display: inline-flex;
    gap: 6px;
  }
  .swatch {
    width: 30px;
    height: 30px;
    border: 1px solid transparent;
    cursor: pointer;
    padding: 0;
    transition: border-color var(--d-fast) var(--ease-out);
  }
  .swatch:hover {
    border-color: var(--fg-2);
  }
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

  /* ── Danger band. */
  .danger {
    margin-top: var(--s-5);
    padding: var(--s-6);
    border: 1px solid var(--crit);
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--s-5);
    flex-wrap: wrap;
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
