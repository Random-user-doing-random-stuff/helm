<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/stores';
  import { helm } from '#lib/api/client';
  import { auth } from '#lib/stores/auth.svelte';
  import HelmGlyph from '#lib/components/HelmGlyph.svelte';
  import Button from '#lib/components/Button.svelte';
  import Icon from '#lib/components/Icon.svelte';
  import { Mail, Lock, KeyRound, ArrowRight } from '@lucide/svelte';

  // Two-step flow. The MFA step appears either because the server tells us
  // the credentials are valid but TOTP is required (we get an error to that
  // effect), or because the user has TOTP enabled — we don't know up front,
  // so we try without first and ask for the code only if needed.
  let step = $state<'creds' | 'mfa'>('creds');

  let email = $state('');
  let password = $state('');
  let code = $state('');
  let submitting = $state(false);
  let error = $state<string | null>(null);

  // Per-field validation errors. Set on submit; cleared on input.
  // Avoids the default browser "Please fill out this field" popups
  // (which clash with the cartography aesthetic) and gives us the
  // chart-paper-friendly inline error stamps from the design system.
  let fieldErrors = $state<{ email?: string; password?: string; code?: string }>({});

  // Restored after a successful sign-in. Restricted to in-app paths (must
  // start with `/` but not `//`) so a crafted `?next=https://attacker` is
  // ignored — closes the open-redirect class of bug.
  const nextUrl = $derived.by(() => {
    const raw = $page.url.searchParams.get('next');
    if (!raw || !raw.startsWith('/') || raw.startsWith('//')) return '/';
    return raw;
  });

  // Live UTC for the corner stamps so login matches the rest of the app's
  // chart-paper character.
  let nowUtc = $state(utcStamp());
  let clockId: ReturnType<typeof setInterval> | null = null;
  onMount(() => {
    clockId = setInterval(() => (nowUtc = utcStamp()), 1000);
    return () => {
      if (clockId) clearInterval(clockId);
    };
  });
  function utcStamp() {
    const d = new Date();
    const pad = (n: number) => String(n).padStart(2, '0');
    return `${d.getUTCFullYear()}-${pad(d.getUTCMonth() + 1)}-${pad(d.getUTCDate())} ${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())}:${pad(d.getUTCSeconds())}Z`;
  }

  /**
   * Validate the current step's fields. Returns true if clean; populates
   * `fieldErrors` with cartography-styled inline messages otherwise.
   * Messages are intentionally terse — "Required", "Needs an @" — to
   * fit the mono stamp font without wrapping.
   */
  function validateStep(): boolean {
    const errs: typeof fieldErrors = {};
    if (step === 'creds') {
      if (!email.trim()) errs.email = 'Required';
      else if (!email.includes('@')) errs.email = 'Needs an @';
      if (!password) errs.password = 'Required';
    } else {
      const digits = code.replace(/\D/g, '');
      if (!code) errs.code = 'Required';
      else if (digits.length !== 6) errs.code = 'Must be 6 digits';
    }
    fieldErrors = errs;
    return Object.keys(errs).length === 0;
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (!validateStep()) return;
    submitting = true;
    error = null;
    try {
      const r = await helm.login(email, password, step === 'mfa' ? code : undefined);
      auth.setToken(r.access_token);
      goto(nextUrl);
    } catch (err) {
      const msg = (err as Error).message;
      // Heuristic: a string containing "totp" / "code" from the server
      // means the password was OK and we need the second factor. Bump to
      // the MFA step and clear the inline error so the layout shifts
      // cleanly rather than showing a red banner.
      const needsMfa = /totp|code|2fa|mfa/i.test(msg);
      if (step === 'creds' && needsMfa) {
        step = 'mfa';
        error = null;
      } else {
        error = msg;
      }
    } finally {
      submitting = false;
    }
  }

  // Clear a field's error on input — the user's already fixing it.
  function clearError(field: keyof typeof fieldErrors) {
    if (fieldErrors[field]) fieldErrors = { ...fieldErrors, [field]: undefined };
  }

  function backToCreds() {
    step = 'creds';
    code = '';
    error = null;
  }

  // Action: focus the bound element on mount. Lets us steer the cursor
  // into the first field of each step without using the `autofocus`
  // HTML attribute (which Svelte flags with an a11y warning because it
  // hijacks keyboard users on page load).
  function focusOnMount(el: HTMLInputElement) {
    el.focus();
  }
</script>

<div class="login">
  <!-- Corner stamps — printed-chart marks at all four corners. -->
  <span class="corner stamp tl">HELM/CHART · 38°43′N 9°08′W</span>
  <span class="corner stamp tr">AUTH · TLS 1.3 · helm.local</span>
  <span class="corner stamp bl">LIS-01 · {nowUtc}</span>
  <span class="corner stamp br">v{__APP_VERSION__}</span>

  <div class="grid">
    <!-- ── Left panel: editorial branding ───────────────────────── -->
    <section class="left">
      <header class="brand">
        <HelmGlyph size={36} />
        <span class="wordmark">HELM</span>
        <span class="brand-stamp stamp">CONTROL PLANE · MK II</span>
      </header>

      <div class="lede">
        <h1 class="display">
          <span class="prefix">// </span>Steer the fleet.
        </h1>
        <p class="tagline">
          Real-time telemetry, signed commands, and append-only audit for Raspberry Pi fleets. Built
          for one operator on a Tuesday afternoon.
        </p>

        <!-- Telemetry snapshot — chart-paper inside, accent values. These
             are intentionally generic. Real per-tenant numbers belong in
             the dashboard after sign-in, not on a public-ish login page. -->
        <div class="snap">
          <div class="snap-cell">
            <span class="lbl">NODES</span>
            <div class="metric accent">142</div>
            <span class="num sub">across 4 regions</span>
          </div>
          <div class="snap-cell">
            <span class="lbl">ONLINE</span>
            <div class="metric accent">98.6%</div>
            <span class="num sub">30-day rolling</span>
          </div>
          <div class="snap-cell snap-last">
            <span class="lbl">LAT.</span>
            <div class="metric accent">14ms</div>
            <span class="num sub">p50 east-west</span>
          </div>
        </div>
      </div>

      <footer class="trio">
        <span class="stamp">/01 OBSERVE</span>
        <span class="stamp">/02 DISPATCH</span>
        <span class="stamp">/03 AUDIT</span>
      </footer>
    </section>

    <!-- ── Right panel: form ────────────────────────────────────── -->
    <section class="right">
      <header class="form-head">
        <span class="stamp dim">
          [A] SIGN-IN · STEP {step === 'creds' ? '1/2' : '2/2'}
        </span>
        <h2 class="h-1 form-title">
          {step === 'creds' ? 'Operator credentials' : 'Two-factor code'}
        </h2>
        <p class="form-sub">
          {step === 'creds'
            ? 'Single-tenant. SSO available via IdP.'
            : 'Enter the 6-digit TOTP from your authenticator.'}
        </p>
      </header>

      <form onsubmit={submit} novalidate>
        {#if step === 'creds'}
          <!-- Real <label> so the visible "EMAIL" copy IS the
               accessible name; the bracketed `[01]` index is decorative
               and hidden from assistive tech. -->
          <label class="field">
            <div class="field-head">
              <div class="field-head-l">
                <span class="stamp faint" aria-hidden="true">[01]</span>
                <span class="lbl">EMAIL</span>
              </div>
              {#if fieldErrors.email}
                <span class="field-err stamp" role="alert">{fieldErrors.email}</span>
              {/if}
            </div>
            <div class="input" data-invalid={!!fieldErrors.email}>
              <Icon icon={Mail} size="sm" />
              <input
                type="email"
                bind:value={email}
                autocomplete="email"
                aria-invalid={!!fieldErrors.email}
                aria-describedby={fieldErrors.email ? 'email-err' : undefined}
                oninput={() => clearError('email')}
                use:focusOnMount
              />
            </div>
          </label>

          <label class="field">
            <div class="field-head">
              <div class="field-head-l">
                <span class="stamp faint" aria-hidden="true">[02]</span>
                <span class="lbl">PASSWORD</span>
              </div>
              {#if fieldErrors.password}
                <span class="field-err stamp" role="alert">{fieldErrors.password}</span>
              {:else}
                <!-- Forgot-password flow is a 1.0 follow-up — render
                     as visually-identical disabled link so the layout
                     slot exists today without a dead href. -->
                <span class="forgot stamp" aria-disabled="true">Forgot ↗</span>
              {/if}
            </div>
            <div class="input" data-invalid={!!fieldErrors.password}>
              <Icon icon={Lock} size="sm" />
              <input
                type="password"
                bind:value={password}
                autocomplete="current-password"
                aria-invalid={!!fieldErrors.password}
                oninput={() => clearError('password')}
              />
            </div>
          </label>
        {:else}
          <label class="field">
            <div class="field-head">
              <div class="field-head-l">
                <span class="stamp faint" aria-hidden="true">[03]</span>
                <span class="lbl">CODE</span>
              </div>
              {#if fieldErrors.code}
                <span class="field-err stamp" role="alert">{fieldErrors.code}</span>
              {/if}
            </div>
            <div class="input mfa-input" data-invalid={!!fieldErrors.code}>
              <Icon icon={KeyRound} size="sm" />
              <input
                type="text"
                inputmode="numeric"
                bind:value={code}
                placeholder="000 000"
                autocomplete="one-time-code"
                aria-invalid={!!fieldErrors.code}
                oninput={() => clearError('code')}
                use:focusOnMount
              />
            </div>
          </label>
        {/if}

        {#if error}
          <p class="error">{error}</p>
        {/if}

        <div class="spacer"></div>

        <Button type="submit" variant="primary" size="lg" fullWidth loading={submitting}>
          {#if !submitting}<Icon icon={ArrowRight} size="sm" />{/if}
          {#if submitting}
            AUTHENTICATING…
          {:else if step === 'creds'}
            &nbsp;CONTINUE
          {:else}
            &nbsp;OPEN CONTROL PLANE
          {/if}
        </Button>

        {#if step === 'mfa'}
          <button type="button" class="back" onclick={backToCreds}> ← Back to credentials </button>
        {/if}

        <footer class="form-foot">
          <span class="footer-dot">
            <span class="cdot ok"></span> secure
          </span>
          <span>tls 1.3 · helm.local</span>
        </footer>
      </form>
    </section>
  </div>
</div>

<style>
  /* Login is a chrome-less page (the global +layout renders us in <main
     class="bare">), so we own the full viewport — no sidebar, no chart-
     grid backdrop above us. */

  .login {
    position: relative;
    min-height: 100vh;
    background: var(--bg);
    overflow: hidden;
    color: var(--fg-1);
  }

  /* Corner stamps — small mono labels at all four corners. */
  .corner {
    position: absolute;
    color: var(--fg-4);
    font-size: 9px;
    z-index: 2;
  }
  .tl {
    top: 14px;
    left: 14px;
  }
  .tr {
    top: 14px;
    right: 14px;
  }
  .bl {
    bottom: 14px;
    left: 14px;
  }
  .br {
    bottom: 14px;
    right: 14px;
  }

  .grid {
    position: absolute;
    inset: 0;
    display: grid;
    grid-template-columns: 1fr 480px;
  }
  /* Below ~1100px the left editorial column compresses; the right form
     stays the same fixed width so credentials don't reflow. Below 700px
     we stack — there isn't room for both at that point. */
  @media (max-width: 1100px) {
    .grid {
      grid-template-columns: 1fr 420px;
    }
  }
  @media (max-width: 700px) {
    .grid {
      grid-template-columns: 1fr;
    }
    .left {
      display: none;
    }
  }

  /* ── Left panel ───────────────────────────────────────────── */
  .left {
    padding: 40px 48px;
    border-right: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    gap: 24px;
    position: relative;
    min-width: 0;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 14px;
    color: var(--fg);
  }
  .wordmark {
    font-family: var(--f-display);
    font-size: 22px;
    font-weight: var(--weight-medium);
    letter-spacing: -0.03em;
  }
  .brand-stamp {
    margin-left: 6px;
    color: var(--fg-3);
  }

  .lede {
    flex: 1;
    display: flex;
    align-items: center;
  }
  .lede > div {
    max-width: 620px;
  }
  .lede h1 {
    margin: 0;
    /* The design hard-codes 96px; we go fluid below 1100px so the
       headline doesn't crash into the form panel at smaller widths. */
    font-size: 96px;
  }
  @media (max-width: 1100px) {
    .lede h1 {
      font-size: 72px;
    }
  }
  @media (max-width: 900px) {
    .lede h1 {
      font-size: 56px;
    }
  }
  .prefix {
    color: var(--fg-3);
  }
  .tagline {
    margin: 28px 0 0;
    font-family: var(--f-sans);
    font-size: 16px;
    color: var(--fg-2);
    line-height: 1.6;
    max-width: 520px;
  }

  .snap {
    margin-top: 36px;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    border: 1px solid var(--line);
  }
  .snap-cell {
    padding: 16px 18px;
    border-right: 1px solid var(--line);
  }
  .snap-last {
    border-right: none;
  }
  .snap-cell .metric {
    font-size: 28px;
    margin-top: 8px;
  }
  .snap-cell .metric.accent {
    color: var(--accent);
  }
  .sub {
    display: block;
    font-size: 11px;
    color: var(--fg-3);
    margin-top: 4px;
  }

  .trio {
    display: flex;
    gap: 14px;
    color: var(--fg-3);
  }

  /* ── Right panel: form ────────────────────────────────────── */
  .right {
    background: var(--bg-1);
    padding: 40px 48px;
    display: flex;
    flex-direction: column;
    position: relative;
  }
  .form-head {
    margin-bottom: 24px;
  }
  .form-head .dim {
    color: var(--fg-3);
  }
  .form-title {
    margin: 10px 0 0;
    font-size: 28px;
  }
  .form-sub {
    margin: 8px 0 0;
    font-size: 13px;
    color: var(--fg-2);
  }

  form {
    display: flex;
    flex-direction: column;
    gap: 14px;
    flex: 1;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .field-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }
  .field-head-l {
    display: flex;
    gap: 8px;
    align-items: baseline;
  }
  .faint {
    color: var(--fg-4);
  }

  .forgot {
    color: var(--fg-3);
    text-decoration: none;
  }
  .forgot:hover {
    color: var(--accent);
    text-decoration: none;
  }

  .input {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 38px;
    padding: 0 10px;
    background: transparent;
    border: 1px solid var(--line-2);
    border-radius: var(--r-1);
    color: var(--fg-3);
    transition:
      border-color var(--d-fast) var(--ease-out),
      box-shadow var(--d-fast) var(--ease-out),
      background var(--d-fast) var(--ease-out);
  }
  .input:focus-within {
    border-color: var(--accent);
    background: var(--bg-1);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  /* Invalid field — hairline crit. Overrides the focus halo so the user
     sees red-but-focused, not green-but-focused. */
  .input[data-invalid='true'] {
    border-color: var(--crit);
    box-shadow: 0 0 0 3px var(--crit-soft);
    color: var(--crit);
  }
  .field-err {
    color: var(--crit);
  }
  .input input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: var(--fg);
    font-family: var(--f-mono);
    font-size: 12px;
    min-width: 0;
  }
  .mfa-input input {
    font-size: 22px;
    letter-spacing: 0.3em;
  }

  .error {
    margin: 0;
    color: var(--crit);
    font-size: 12px;
    font-family: var(--f-mono);
  }

  .spacer {
    flex: 1;
    min-height: 12px;
  }

  .back {
    background: transparent;
    border: none;
    color: var(--fg-3);
    font-family: var(--f-mono);
    font-size: 10px;
    letter-spacing: var(--tr-wide);
    text-transform: uppercase;
    cursor: pointer;
    align-self: flex-start;
    padding: 0;
  }
  .back:hover {
    color: var(--fg);
  }

  .form-foot {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-top: 10px;
    padding-top: 14px;
    border-top: 1px solid var(--line);
    font-family: var(--f-mono);
    font-size: 10px;
    color: var(--fg-3);
    letter-spacing: var(--tr-wide);
    text-transform: uppercase;
  }
  .footer-dot {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .cdot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
  }
  .cdot.ok {
    background: var(--ok);
  }
</style>
