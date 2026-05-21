<script lang="ts">
  /**
   * Single icon wrapper around @lucide/svelte. Standardizes size to the
   * icon scale token and lets consumers ignore stroke width / alignment.
   *
   * Usage:
   *   <Icon icon={IconCpu} />
   *   <Icon icon={IconCheck} size="lg" />
   */
  import type { Component } from 'svelte';

  type Size = 'xs' | 'sm' | 'md' | 'lg' | 'xl';

  let {
    icon: IconComponent,
    size = 'md',
    label,
    color = 'currentColor'
  }: {
    icon: Component<{ size?: number; color?: string; strokeWidth?: number }>;
    size?: Size;
    label?: string;
    color?: string;
  } = $props();

  const px = $derived(({ xs: 12, sm: 14, md: 16, lg: 20, xl: 24 })[size]);
</script>

<span
  class="icon"
  role={label ? 'img' : 'presentation'}
  aria-label={label}
  aria-hidden={label ? undefined : 'true'}
>
  <IconComponent size={px} {color} strokeWidth={2} />
</span>

<style>
  .icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    line-height: 1;
  }
</style>
