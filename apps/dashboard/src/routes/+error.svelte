<script lang="ts">
  import { page } from '$app/stores';
  import EmptyState from '$lib/components/EmptyState.svelte';
  import Button from '$lib/components/Button.svelte';
  import { CircleAlert, FileQuestion } from '@lucide/svelte';

  const status = $derived($page.status);
  const isNotFound = $derived(status === 404);
  const message = $derived($page.error?.message);

  const title = $derived(
    isNotFound
      ? 'Page not found'
      : status === 401
        ? 'Not signed in'
        : status === 403
          ? 'Not allowed'
          : 'Something went wrong',
  );

  const description = $derived(
    isNotFound
      ? "The URL you opened doesn't match any route we know about."
      : status === 401
        ? 'Sign in and try again.'
        : status === 403
          ? "Your role doesn't have access to this page. Ask an admin if you think that's wrong."
          : (message ?? 'An unexpected error occurred. Try again, or head back to the fleet.'),
  );
</script>

<div class="wrap">
  <EmptyState
    icon={isNotFound ? FileQuestion : CircleAlert}
    title="{status} · {title}"
    {description}
  >
    {#snippet actions()}
      <Button onclick={() => history.back()}>Go back</Button>
      <Button variant="secondary" onclick={() => (location.href = '/')}>Fleet</Button>
    {/snippet}
  </EmptyState>
</div>

<style>
  .wrap {
    max-width: 520px;
    margin: var(--space-12) auto;
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-lg);
  }
</style>
