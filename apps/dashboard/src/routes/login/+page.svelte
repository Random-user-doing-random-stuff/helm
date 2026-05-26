<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/stores';
  import { helm } from '$lib/api/client';
  import { auth } from '$lib/stores/auth.svelte';
  import Button from '$lib/components/Button.svelte';

  let email = $state('');
  let password = $state('');
  let totp = $state('');
  let error = $state<string | null>(null);
  let submitting = $state(false);

  // Where to send the user after successful login. Defaults to "/", but if
  // they were bounced here from a protected route we restore that URL.
  // Restricted to in-app paths (must start with "/") to avoid open-redirect.
  const nextUrl = $derived.by(() => {
    const raw = $page.url.searchParams.get('next');
    if (!raw || !raw.startsWith('/') || raw.startsWith('//')) return '/';
    return raw;
  });

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    submitting = true;
    error = null;
    try {
      const r = await helm.login(email, password, totp || undefined);
      auth.setToken(r.access_token);
      goto(nextUrl);
    } catch (err) {
      error = (err as Error).message;
    } finally {
      submitting = false;
    }
  }
</script>

<div class="card">
  <h1>Sign in to Helm</h1>
  <form onsubmit={submit}>
    <label>
      Email
      <input type="email" bind:value={email} required autocomplete="email" />
    </label>
    <label>
      Password
      <input type="password" bind:value={password} required autocomplete="current-password" />
    </label>
    <label>
      TOTP <span class="hint">(if enabled)</span>
      <input type="text" inputmode="numeric" bind:value={totp} autocomplete="one-time-code" />
    </label>
    {#if error}<p class="error">{error}</p>{/if}
    <Button type="submit" loading={submitting}>Sign in</Button>
  </form>
</div>

<style>
  .card {
    max-width: 360px;
    margin: var(--space-16) auto;
    padding: var(--space-6);
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-lg);
  }
  h1 {
    margin: 0 0 var(--space-4);
    font-size: var(--text-lg);
  }
  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-size: var(--text-sm);
    color: var(--color-text-secondary);
  }
  .hint {
    color: var(--color-text-tertiary);
    font-size: var(--text-xs);
  }
  input {
    height: 32px;
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-surface);
    color: var(--color-text-primary);
    font-family: inherit;
    font-size: var(--text-sm);
  }
  .error {
    color: var(--color-status-critical);
    font-size: var(--text-sm);
    margin: 0;
  }
</style>
