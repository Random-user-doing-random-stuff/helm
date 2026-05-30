<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLInputAttributes } from 'svelte/elements';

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
    onkeydown,
  }: {
    value?: string;
    type?: 'text' | 'email' | 'password' | 'search' | 'url' | 'tel' | 'number';
    placeholder?: string;
    size?: Size;
    disabled?: boolean;
    invalid?: boolean;
    mono?: boolean;
    autocomplete?: HTMLInputAttributes['autocomplete'];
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
  /* Cartography input. Hairline frame, sharp corners, focus ring is the
     accent — the same halo pattern used by Button. Invalid swaps to crit. */
  .wrap {
    display: inline-flex;
    align-items: center;
    gap: var(--s-3);
    padding: 0 var(--s-4);
    border: 1px solid var(--line-2);
    border-radius: var(--r-1);
    background: transparent;
    width: 100%;
    box-sizing: border-box;
    color: var(--fg-3);
    transition:
      border-color var(--d-fast) var(--ease-out),
      background var(--d-fast) var(--ease-out),
      box-shadow var(--d-fast) var(--ease-out);
  }
  .wrap[data-size='sm'] {
    height: 28px;
  }
  .wrap[data-size='md'] {
    height: 32px;
  }
  .wrap[data-size='lg'] {
    height: 38px;
  }

  .wrap:focus-within {
    border-color: var(--accent);
    background: var(--bg-1);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  .wrap[data-invalid='true'] {
    border-color: var(--crit);
  }
  .wrap[data-invalid='true']:focus-within {
    box-shadow: 0 0 0 3px var(--crit-soft);
  }
  .wrap[data-disabled='true'] {
    background: var(--bg-2);
    cursor: not-allowed;
    opacity: 0.6;
  }

  input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    color: var(--fg);
    font-family: var(--f-sans);
    font-size: var(--t-base);
    padding: 0;
  }
  input.mono {
    font-family: var(--f-mono);
    font-size: 12px;
    font-feature-settings: 'tnum', 'zero';
  }
  input::placeholder {
    color: var(--fg-3);
  }
  input:disabled {
    cursor: not-allowed;
    color: var(--fg-3);
  }

  .affix {
    display: inline-flex;
    align-items: center;
    color: var(--fg-3);
  }
</style>
