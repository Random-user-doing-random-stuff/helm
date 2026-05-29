<script lang="ts">
  import type { Component } from 'svelte';
  import Icon from './Icon.svelte';

  type Tone = 'neutral' | 'success' | 'warn' | 'danger' | 'info';

  let {
    label,
    value,
    icon,
    tone = 'neutral',
    href,
    onclick,
  }: {
    label: string;
    value: string | number;
    icon?: Component<{ size?: number; color?: string; strokeWidth?: number }>;
    tone?: Tone;
    href?: string;
    onclick?: () => void;
  } = $props();

  const Tag = $derived(href ? 'a' : onclick ? 'button' : 'div');
</script>

<svelte:element
  this={Tag}
  class="kpi"
  data-tone={tone}
  data-interactive={!!(href || onclick)}
  role={onclick && !href ? 'button' : undefined}
  {href}
  type={Tag === 'button' ? 'button' : undefined}
  {onclick}
>
  {#if icon}
    <span class="icon"><Icon {icon} size="md" /></span>
  {/if}
  <div class="text">
    <span class="label">{label}</span>
    <strong class="value">{value}</strong>
  </div>
</svelte:element>

<style>
  /* Cartography KPI card. Hairline frame on the bg, no shadow, large
     mono-tabular value. Hover lifts to bg-1 (subtle vs the page bg) to
     signal interactivity without using a coloured border. */
  .kpi {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    padding: var(--s-5) var(--s-6);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--r-1);
    text-decoration: none;
    color: inherit;
    text-align: left;
    appearance: none;
    cursor: default;
    font: inherit;
  }
  .kpi[data-interactive='true'] {
    cursor: pointer;
    transition:
      background var(--d-fast) var(--ease-out),
      border-color var(--d-fast) var(--ease-out);
  }
  .kpi[data-interactive='true']:hover {
    background: var(--bg-1);
    border-color: var(--line-2);
  }

  .icon {
    width: 32px;
    height: 32px;
    border-radius: var(--r-1);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .kpi[data-tone='neutral'] .icon {
    background: var(--bg-2);
    color: var(--fg-1);
  }
  .kpi[data-tone='success'] .icon {
    background: var(--ok-soft);
    color: var(--ok);
  }
  .kpi[data-tone='warn'] .icon {
    background: var(--warn-soft);
    color: var(--warn);
  }
  .kpi[data-tone='danger'] .icon {
    background: var(--crit-soft);
    color: var(--crit);
  }
  .kpi[data-tone='info'] .icon {
    background: var(--info-soft);
    color: var(--info);
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }
  .label {
    font-family: var(--f-mono);
    font-size: 10px;
    color: var(--fg-3);
    text-transform: uppercase;
    letter-spacing: var(--tr-wider);
    font-weight: var(--weight-medium);
  }
  .value {
    font-family: var(--f-mono);
    font-size: var(--t-2xl);
    font-feature-settings: 'tnum';
    font-variant-numeric: tabular-nums;
    color: var(--fg);
    font-weight: var(--weight-medium);
    line-height: 1;
    letter-spacing: -0.01em;
  }
</style>
