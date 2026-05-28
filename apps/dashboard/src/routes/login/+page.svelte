<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/stores';
  import { helm } from '$lib/api/client';
  import { auth } from '$lib/stores/auth.svelte';
  import HelmGlyph from '$lib/components/HelmGlyph.svelte';
  import Button from '$lib/components/Button.svelte';
  import Icon from '$lib/components/Icon.svelte';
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

  async function submit(e: SubmitEvent) {
    e.preventDefault();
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
          Real-time telemetry, signed commands, and append-only audit for
          Raspberry Pi fleets. Built for one operator on a Tuesday afternoon.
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

      <form onsubmit={submit}>
        {#if step === 'creds'}
          <div class="field">
            <div class="field-head">
              <span class="stamp faint">[01]</span>
              <span class="lbl">EMAIL</span>
            </div>
            <div class="input">
              <Icon icon={Mail} size="sm" />
              <input
                type="email"
                bind:value={email}
                autocomplete="email"
                required
                use:focusOnMount
              />
            </div>
          </div>

          <div class="field">
            <div class="field-head">
              <div class="field-head-l">
                <span class="stamp faint">[02]</span>
                <span class="lbl">PASSWORD</span>
              </div>
              <!-- Forgot-password flow is a 1.0 follow-up — render as
                   visually-identical disabled link so the layout slot
                   exists today without a dead href. -->
              <span class="forgot stamp" aria-disabled="true">Forgot ↗</span>
            </div>
            <div class="input">
              <Icon icon={Lock} size="sm" />
              <input
                type="password"
                bind:value={password}
                autocomplete="current-password"
                required
              />
            </div>
          </div>
        {:else}
          <div class="field">
            <div class="field-head">
              <span class="stamp faint">[03]</span>
              <span class="lbl">CODE</span>
            </div>
            <div class="input mfa-input">
              <Icon icon={KeyRound} size="sm" />
              <input
                type="text"
                inputmode="numeric"
                bind:value={code}
                placeholder="000 000"
                autocomplete="one-time-code"
                required
                use:focusOnMount
              />
            </div>
          </div>
        {/if}

        {#if error}
          <p class="error">{error}</p>
        {/if}

        <div class="spacer"></div>

        <Button type="submit" variant="primary" size="lg" fullWidth loading={submitting}>
          {#if submitting}
            AUTHENTICATING…
          {:else if step === 'creds'}
            CONTINUE&nbsp;<Icon icon={ArrowRight} size="sm" />
          {:else}
            OPEN CONTROL PLANE&nbsp;<Icon icon={ArrowRight} size="sm" />
          {/if}
        </Button>

        {#if step === 'mfa'}
          <button type="button" class="back" onclick={backToCreds}>
            ← Back to credentials
          </button>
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
  .tl { top: 14px; left: 14px; }
  .tr { top: 14px; right: 14px; }
  .bl { bottom: 14px; left: 14px; }
  .br { bottom: 14px; right: 14px; }

  .grid {
    position: absolute;
    inset: 0;
    display: grid;
    grid-template-columns: 1fr 480px;
  }
  @media (max-width: 900px) {
    .grid { grid-template-columns: 1fr; }
    .left { display: none; }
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
  .brand-stamp { margin-left: 6px; color: var(--fg-3); }

  .lede {
    flex: 1;
    display: flex;
    align-items: center;
  }
  .lede > div { max-width: 620px; }
  .lede h1 {
    margin: 0;
    font-size: clamp(48px, 7vw, 96px);
  }
  .prefix { color: var(--fg-3); }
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
  .snap-last { border-right: none; }
  .snap-cell .metric {
    font-size: 28px;
    margin-top: 8px;
  }
  .snap-cell .metric.accent { color: var(--accent); }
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
  .form-head { margin-bottom: 24px; }
  .form-head .dim { color: var(--fg-3); }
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
  .field { display: flex; flex-direction: column; gap: 6px; }
  .field-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }
  .field-head-l { display: flex; gap: 8px; align-items: baseline; }
  .faint { color: var(--fg-4); }

  .forgot {
    color: var(--fg-3);
    text-decoration: none;
  }
  .forgot:hover { color: var(--accent); text-decoration: none; }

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

  .spacer { flex: 1; min-height: 12px; }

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
  .back:hover { color: var(--fg); }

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
  .footer-dot { display: inline-flex; align-items: center; gap: 6px; }
  .cdot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
  }
  .cdot.ok { background: var(--ok); }
</style>
