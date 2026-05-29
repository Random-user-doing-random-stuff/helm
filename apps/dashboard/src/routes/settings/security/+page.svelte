<script lang="ts">
  import { onMount } from 'svelte';
  import { helm } from '$lib/api/client';
  import { toast } from '$lib/stores/toast.svelte';
  import Card from '$lib/components/Card.svelte';
  import Button from '$lib/components/Button.svelte';
  import Stepper from '$lib/components/Stepper.svelte';
  import Input from '$lib/components/Input.svelte';
  import FormField from '$lib/components/FormField.svelte';
  import Banner from '$lib/components/Banner.svelte';
  import Spinner from '$lib/components/Spinner.svelte';
  import Badge from '$lib/components/Badge.svelte';
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
  import { ShieldCheck, ShieldOff } from '@lucide/svelte';
  import Icon from '$lib/components/Icon.svelte';

  type Step = 'idle' | 'scan' | 'verify' | 'done';
  let step = $state<Step>('idle');
  let loading = $state(true);
  let status = $state<{ enabled: boolean; pending: boolean }>({ enabled: false, pending: false });
  let qr = $state<{ provisioning_url: string; qr_png_base64: string } | null>(null);
  let code = $state('');
  let submitting = $state(false);
  let error = $state<string | null>(null);

  let disableOpen = $state(false);
  let disablePassword = $state('');
  let disableCode = $state('');

  async function refresh() {
    loading = true;
    try {
      status = await helm.totpStatus();
      step = status.enabled ? 'done' : status.pending ? 'verify' : 'idle';
    } catch (e) {
      error = (e as Error).message;
    } finally {
      loading = false;
    }
  }

  onMount(refresh);

  async function startSetup() {
    error = null;
    try {
      qr = await helm.totpSetup();
      step = 'scan';
    } catch (e) {
      error = (e as Error).message;
    }
  }

  async function verify() {
    if (code.length < 6) {
      error = 'Code must be 6 digits';
      return;
    }
    submitting = true;
    error = null;
    try {
      await helm.totpEnable(code);
      toast.success('TOTP enabled', 'You will need a code on every login.');
      code = '';
      qr = null;
      await refresh();
    } catch (e) {
      error = (e as Error).message;
    } finally {
      submitting = false;
    }
  }

  async function disable() {
    try {
      await helm.totpDisable(disablePassword, disableCode);
      toast.success('TOTP disabled');
      disablePassword = '';
      disableCode = '';
      await refresh();
    } catch (e) {
      toast.error('Could not disable TOTP', (e as Error).message);
    }
  }

  const stepperSteps = [
    { id: 'idle', label: 'Start' },
    { id: 'scan', label: 'Scan QR' },
    { id: 'verify', label: 'Verify code' },
    { id: 'done', label: 'Enabled' },
  ];
</script>

<header class="title-row">
  <h1>Security</h1>
  <a href="/settings" class="back">← Settings</a>
</header>

{#if loading}
  <div class="center"><Spinner size="lg" /></div>
{:else}
  <Card
    title="Two-factor authentication (TOTP)"
    subtitle="An authenticator app code on every login."
  >
    <div class="status">
      {#if status.enabled}
        <Icon icon={ShieldCheck} size="lg" />
        <div>
          <strong>TOTP is enabled</strong>
          <p class="muted">You'll be asked for a 6-digit code every time you sign in.</p>
        </div>
        <Badge tone="success">enabled</Badge>
      {:else}
        <Icon icon={ShieldOff} size="lg" />
        <div>
          <strong>TOTP is not enabled</strong>
          <p class="muted">
            Anyone with your password can sign in. Recommended for owner / admin accounts.
          </p>
        </div>
        <Badge tone="warn">disabled</Badge>
      {/if}
    </div>

    {#if !status.enabled}
      <div class="setup">
        <Stepper current={step} steps={stepperSteps} />

        <div class="step-body">
          {#if step === 'idle'}
            <p class="muted">
              Click below to generate a secret. Scan the QR with an authenticator app (1Password,
              Aegis, Google Authenticator, Authy…), then enter the code it shows to confirm.
            </p>
            <Button onclick={startSetup}>Start TOTP setup</Button>
          {:else if step === 'scan' && qr}
            <p class="muted">
              Scan this QR with your authenticator app. Already scanned? Click <em>Next</em>.
            </p>
            <div class="qr">
              <img src="data:image/png;base64,{qr.qr_png_base64}" alt="TOTP enrollment QR code" />
              <details>
                <summary>Show provisioning URL (alternative to QR)</summary>
                <code class="mono">{qr.provisioning_url}</code>
              </details>
            </div>
            <Button onclick={() => (step = 'verify')}>Next: verify code</Button>
          {:else if step === 'verify'}
            <p class="muted">Enter the current 6-digit code from your authenticator app.</p>
            <FormField label="Verification code" required error={error ?? undefined}>
              <Input
                bind:value={code}
                inputmode="numeric"
                autocomplete="one-time-code"
                placeholder="123456"
                mono
              />
            </FormField>
            <div class="actions">
              <Button variant="ghost" onclick={() => (step = 'scan')}>Back to QR</Button>
              <Button onclick={verify} loading={submitting}>Enable TOTP</Button>
            </div>
          {/if}
        </div>
      </div>
    {:else}
      <div class="actions">
        <Button variant="destructive" onclick={() => (disableOpen = true)}>Disable TOTP</Button>
      </div>
    {/if}
  </Card>
{/if}

{#if error && step !== 'verify'}
  <div style="margin-top: var(--space-3)">
    <Banner kind="error" title="Something went wrong">{error}</Banner>
  </div>
{/if}

<ConfirmDialog
  bind:open={disableOpen}
  title="Disable TOTP?"
  body="You'll need to confirm with both your password and a current code. After this, only your password protects your account."
  destructive
  confirmLabel="Disable"
  onconfirm={disable}
></ConfirmDialog>

{#if disableOpen}
  <!-- Inputs for disable flow rendered inside the confirm dialog via a side
       slot would be nicer; ConfirmDialog's body is a fixed string. For
       now we render them inline below the dialog footer. -->
  <div class="disable-fields">
    <FormField label="Password" required>
      <Input bind:value={disablePassword} type="password" autocomplete="current-password" />
    </FormField>
    <FormField label="Current TOTP code" required>
      <Input bind:value={disableCode} inputmode="numeric" autocomplete="one-time-code" mono />
    </FormField>
  </div>
{/if}

<style>
  .title-row {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin-bottom: var(--space-6);
  }
  h1 {
    margin: 0;
    font-size: var(--text-xl);
    font-weight: var(--weight-semibold);
  }
  .back {
    color: var(--color-text-secondary);
    font-size: var(--text-sm);
    text-decoration: none;
  }
  .back:hover {
    color: var(--color-text-primary);
  }
  .center {
    display: flex;
    justify-content: center;
    padding: var(--space-12);
  }
  .status {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding-bottom: var(--space-4);
    border-bottom: var(--border-width) solid var(--color-border-default);
    margin-bottom: var(--space-4);
  }
  .status strong {
    display: block;
    font-size: var(--text-md);
  }
  .status .muted {
    color: var(--color-text-tertiary);
    font-size: var(--text-sm);
    margin: var(--space-1) 0 0;
  }
  .status > div {
    flex: 1;
  }
  .setup {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .step-body {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    max-width: 420px;
  }
  .step-body .muted {
    margin: 0;
    color: var(--color-text-secondary);
    font-size: var(--text-sm);
    line-height: var(--leading-base);
  }
  .qr {
    background: white;
    padding: var(--space-3);
    border-radius: var(--radius-md);
    align-self: flex-start;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    border: var(--border-width) solid var(--color-border-default);
  }
  .qr img {
    width: 180px;
    height: 180px;
    image-rendering: pixelated;
  }
  .qr details summary {
    color: var(--color-text-secondary);
    font-size: var(--text-xs);
    cursor: pointer;
  }
  .qr code {
    display: block;
    word-break: break-all;
    font-size: var(--text-2xs);
    background: var(--color-bg-subtle);
    padding: var(--space-2);
    border-radius: var(--radius-sm);
    color: var(--color-text-primary);
    margin-top: var(--space-1);
  }
  .actions {
    display: flex;
    gap: var(--space-2);
    justify-content: flex-end;
  }
  .disable-fields {
    max-width: 360px;
    margin-top: var(--space-3);
    padding: var(--space-3);
    background: var(--color-bg-subtle);
    border-radius: var(--radius-md);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
</style>
