<script lang="ts">
  // Horizontal stepper for multi-step flows (TOTP enrollment, agent install
  // wizard). Each step is either "complete", "active" or "pending".

  import Icon from './Icon.svelte';
  import { Check } from '@lucide/svelte';

  type Step = { id: string; label: string };

  let {
    steps,
    current,
  }: {
    steps: Step[];
    /** id of the current step. Steps before it are "complete". */
    current: string;
  } = $props();

  const idx = $derived(steps.findIndex((s) => s.id === current));

  function stateOf(i: number): 'complete' | 'active' | 'pending' {
    if (i < idx) return 'complete';
    if (i === idx) return 'active';
    return 'pending';
  }
</script>

<ol class="stepper" aria-label="Progress">
  {#each steps as s, i (s.id)}
    {@const st = stateOf(i)}
    <li class="step" data-state={st} aria-current={st === 'active' ? 'step' : undefined}>
      <span class="bullet">
        {#if st === 'complete'}
          <Icon icon={Check} size="sm" />
        {:else}
          {i + 1}
        {/if}
      </span>
      <span class="label">{s.label}</span>
      {#if i < steps.length - 1}
        <span class="connector" aria-hidden="true"></span>
      {/if}
    </li>
  {/each}
</ol>

<style>
  .stepper {
    display: flex;
    align-items: center;
    gap: 0;
    list-style: none;
    padding: 0;
    margin: 0;
  }
  .step {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex: 1;
    min-width: 0;
  }
  .step:last-child {
    flex: 0 0 auto;
  }

  .bullet {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-full);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: var(--text-sm);
    font-weight: var(--weight-semibold);
    flex-shrink: 0;
    background: var(--color-bg-muted);
    color: var(--color-text-tertiary);
    border: var(--border-width) solid transparent;
    transition:
      background var(--duration-base),
      color var(--duration-base);
  }
  .step[data-state='active'] .bullet {
    background: var(--color-brand-600);
    color: var(--color-text-inverse);
  }
  .step[data-state='complete'] .bullet {
    background: var(--color-status-online);
    color: var(--color-text-inverse);
  }

  .label {
    font-size: var(--text-sm);
    color: var(--color-text-tertiary);
    white-space: nowrap;
  }
  .step[data-state='active'] .label {
    color: var(--color-text-primary);
    font-weight: var(--weight-medium);
  }
  .step[data-state='complete'] .label {
    color: var(--color-text-secondary);
  }

  .connector {
    flex: 1;
    height: 1px;
    background: var(--color-border-default);
    margin: 0 var(--space-3);
    min-width: 24px;
  }
  .step[data-state='complete'] .connector {
    background: var(--color-status-online);
  }
</style>
