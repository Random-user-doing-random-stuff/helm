<script lang="ts">
  /**
   * Helm 2.0 mark — stamped, asymmetric. Octagonal compass with one active
   * vector to the upper-right; a small accent dot at centre. Drawn in
   * `currentColor` so it inherits the surrounding text colour for the chassis
   * lines, with an explicit `accent` prop for the live vector.
   *
   * Used in the sidebar rail brand block and on the login screen. Never gets
   * a fill background — it's a printer's mark, not a logo lockup.
   */
  let {
    size = 28,
    color = 'currentColor',
    accent = 'var(--accent)',
  }: {
    size?: number;
    color?: string;
    accent?: string;
  } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 32 32"
  fill="none"
  style:color
  style:display="block"
  style:flex="none"
  aria-hidden="true"
>
  <rect x="2" y="2" width="28" height="28" stroke="currentColor" stroke-width="1.25" />
  <path d="M16 6 L26 16 L16 26 L6 16 Z" stroke="currentColor" stroke-width="1.25" />
  <circle cx="16" cy="16" r="2" fill={accent} />
  <path d="M16 2 V6 M16 26 V30 M2 16 H6 M26 16 H30" stroke="currentColor" stroke-width="1.25" />
  <path d="M16 16 L26 6" stroke={accent} stroke-width="1.5" stroke-linecap="square" />
</svg>
