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
  /* Cartography skeleton — flat bg-2 block that breathes via opacity.
     Sharp corners by default (matches the brutalist radii); a `circle`
     variant keeps the pill radius for avatar placeholders. */
  .sk {
    display: inline-block;
    background: var(--bg-2);
    animation: helm-blink 1.6s var(--ease-in-out) infinite;
    vertical-align: middle;
  }
  .sk[data-rounded='sm'] { border-radius: var(--r-1); }
  .sk[data-rounded='md'] { border-radius: var(--r-1); }
  .sk[data-rounded='lg'] { border-radius: var(--r-2); }
  .sk[data-rounded='full'] { border-radius: var(--r-pill); }
  @media (prefers-reduced-motion: reduce) {
    .sk { animation: none; opacity: 0.85; }
  }
</style>
