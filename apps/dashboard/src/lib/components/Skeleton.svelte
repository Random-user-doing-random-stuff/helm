<script lang="ts">
  /**
   * Loading placeholder. Use in lists / detail panels while the real data
   * loads, so the layout doesn't reflow when content arrives.
   *
   * Variants:
   *   - text   — single line (height = 1em-ish)
   *   - block  — generic rectangular block (caller sets height)
   *   - circle — for avatar / icon placeholders
   *
   * Width is any CSS length; defaults to 100%.
   * For `circle`, height is forced equal to width.
   *
   * Animation: subtle pulse using a CSS keyframe on background-color.
   * Honors `prefers-reduced-motion`.
   */
  interface Props {
    variant?: 'text' | 'block' | 'circle';
    width?: string;
    height?: string;
    rounded?: 'sm' | 'md' | 'lg' | 'full';
    /** Hide from assistive tech — the surrounding region usually has its own aria-busy. */
    decorative?: boolean;
    class?: string;
  }
  let {
    variant = 'text',
    width = '100%',
    height,
    rounded,
    decorative = true,
    class: klass = ''
  }: Props = $props();

  const h = $derived(
    variant === 'circle' ? width : (height ?? (variant === 'text' ? '1em' : '24px'))
  );
  const r = $derived(
    rounded ??
      (variant === 'circle'
        ? 'full'
        : variant === 'text'
          ? 'sm'
          : 'md')
  );
</script>

<span
  class="sk {klass}"
  data-variant={variant}
  data-rounded={r}
  style:width
  style:height={h}
  aria-hidden={decorative ? 'true' : undefined}
  role={decorative ? undefined : 'progressbar'}
></span>

<style>
  .sk {
    display: inline-block;
    background: var(--color-bg-subtle);
    animation: pulse 1.4s ease-in-out infinite;
    vertical-align: middle;
  }
  .sk[data-rounded='sm'] { border-radius: var(--radius-sm); }
  .sk[data-rounded='md'] { border-radius: var(--radius-md); }
  .sk[data-rounded='lg'] { border-radius: var(--radius-lg); }
  .sk[data-rounded='full'] { border-radius: var(--radius-full); }
  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.55; }
  }
  @media (prefers-reduced-motion: reduce) {
    .sk { animation: none; opacity: 0.85; }
  }
</style>
