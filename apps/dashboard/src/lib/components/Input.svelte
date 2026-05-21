<script lang="ts">
  import type { Snippet } from 'svelte';

  type Size = 'sm' | 'md' | 'lg';

  let {
    value = $bindable(''),
    type = 'text',
    placeholder,
    size = 'md',
    disabled = false,
    invalid = false,
    mono = false,
    autocomplete,
    required = false,
    inputmode,
    name,
    id,
    leading,
    trailing,
    oninput,
    onchange,
    onkeydown
  }: {
    value?: string;
    type?: 'text' | 'email' | 'password' | 'search' | 'url' | 'tel' | 'number';
    placeholder?: string;
    size?: Size;
    disabled?: boolean;
    invalid?: boolean;
    mono?: boolean;
    autocomplete?: string;
    required?: boolean;
    inputmode?: 'text' | 'numeric' | 'tel' | 'email' | 'search' | 'url' | 'decimal';
    name?: string;
    id?: string;
    leading?: Snippet;
    trailing?: Snippet;
    oninput?: (e: Event) => void;
    onchange?: (e: Event) => void;
    onkeydown?: (e: KeyboardEvent) => void;
  } = $props();
</script>

<span class="wrap" data-size={size} data-invalid={invalid} data-disabled={disabled}>
  {#if leading}<span class="affix">{@render leading()}</span>{/if}
  <input
    bind:value
    {type}
    {placeholder}
    {disabled}
    {autocomplete}
    {required}
    {inputmode}
    {name}
    {id}
    class:mono
    aria-invalid={invalid ? 'true' : undefined}
    {oninput}
    {onchange}
    {onkeydown}
  />
  {#if trailing}<span class="affix">{@render trailing()}</span>{/if}
</span>

<style>
  .wrap {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-surface);
    width: 100%;
    box-sizing: border-box;
    transition: border-color var(--duration-fast), box-shadow var(--duration-fast);
  }
  .wrap[data-size='sm'] { height: 28px; }
  .wrap[data-size='md'] { height: 32px; }
  .wrap[data-size='lg'] { height: 40px; }

  .wrap:focus-within {
    border-color: var(--color-brand-600);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--color-brand-600) 18%, transparent);
  }
  .wrap[data-invalid='true'] {
    border-color: var(--color-status-critical);
  }
  .wrap[data-invalid='true']:focus-within {
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--color-status-critical) 18%, transparent);
  }
  .wrap[data-disabled='true'] {
    background: var(--color-bg-subtle);
    cursor: not-allowed;
  }

  input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    color: var(--color-text-primary);
    font: inherit;
    font-size: var(--text-sm);
    padding: 0;
  }
  input.mono { font-family: var(--font-mono); }
  input::placeholder { color: var(--color-text-tertiary); }
  input:disabled { cursor: not-allowed; color: var(--color-text-tertiary); }

  .affix {
    display: inline-flex;
    align-items: center;
    color: var(--color-text-tertiary);
  }
</style>
