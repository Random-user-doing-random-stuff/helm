<script lang="ts">
  type Size = 'sm' | 'md' | 'lg';
  let { size = 'md', label = 'Loading' }: { size?: Size; label?: string } = $props();
  const px = $derived({ sm: 14, md: 18, lg: 24 }[size]);
</script>

<span class="spinner" style="--px:{px}px" role="status" aria-label={label}></span>

<style>
  .spinner {
    width: var(--px);
    height: var(--px);
    border: 2px solid currentColor;
    border-top-color: transparent;
    border-radius: 50%;
    display: inline-block;
    animation: spin 0.8s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .spinner {
      animation-duration: 2s;
    }
  }
</style>
