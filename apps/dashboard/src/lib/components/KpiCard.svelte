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
    onclick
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
  href={href}
  type={Tag === 'button' ? 'button' : undefined}
  onclick={onclick}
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
  .kpi {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-md);
    text-decoration: none;
    color: inherit;
    text-align: left;
    appearance: none;
    cursor: default;
    font: inherit;
  }
  .kpi[data-interactive='true'] {
    cursor: pointer;
    transition: background var(--duration-fast), border-color var(--duration-fast);
  }
  .kpi[data-interactive='true']:hover {
    background: var(--color-bg-subtle);
    border-color: var(--color-border-strong);
  }
  .icon {
    width: 32px;
    height: 32px;
    border-radius: var(--radius-md);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .kpi[data-tone='neutral'] .icon { background: var(--color-bg-subtle); color: var(--color-text-secondary); }
  .kpi[data-tone='success'] .icon { background: var(--color-status-online-bg); color: var(--color-status-online); }
  .kpi[data-tone='warn']    .icon { background: var(--color-status-degraded-bg); color: var(--color-status-degraded); }
  .kpi[data-tone='danger']  .icon { background: var(--color-status-critical-bg); color: var(--color-status-critical); }
  .kpi[data-tone='info']    .icon { background: var(--color-brand-50); color: var(--color-brand-600); }

  .text { display: flex; flex-direction: column; min-width: 0; }
  .label {
    font-size: var(--text-xs);
    color: var(--color-text-tertiary);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .value {
    font-size: var(--text-xl);
    font-variant-numeric: tabular-nums;
    color: var(--color-text-primary);
    line-height: var(--leading-xl);
  }
</style>
