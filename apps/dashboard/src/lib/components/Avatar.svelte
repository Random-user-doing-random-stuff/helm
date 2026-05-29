<script lang="ts">
  // Avatar: shows a user's image, or falls back to deterministic initials +
  // a hash-derived background colour so different users are visually distinct
  // even without uploaded images.

  type Size = 'sm' | 'md' | 'lg' | 'xl';

  let {
    name,
    src,
    size = 'md',
    title,
  }: {
    name: string;
    src?: string;
    size?: Size;
    title?: string;
  } = $props();

  const px = $derived({ sm: 20, md: 28, lg: 36, xl: 48 }[size]);

  const initials = $derived.by(() => {
    const parts = name.trim().split(/\s+/).filter(Boolean);
    if (parts.length === 0) return '?';
    if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase();
    return (parts[0][0] + parts[parts.length - 1][0]).toUpperCase();
  });

  // Hash → one of the viz palette indices (1..6).
  const tone = $derived.by(() => {
    let h = 0;
    for (let i = 0; i < name.length; i++) h = (h * 31 + name.charCodeAt(i)) | 0;
    return (Math.abs(h) % 6) + 1;
  });
</script>

<span
  class="avatar"
  style:width="{px}px"
  style:height="{px}px"
  data-tone={tone}
  title={title ?? name}
  role="img"
  aria-label={name}
>
  {#if src}
    <img {src} alt="" />
  {:else}
    <span class="initials" style:font-size="{Math.round(px * 0.4)}px">{initials}</span>
  {/if}
</span>

<style>
  .avatar {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: var(--radius-full);
    color: var(--color-text-inverse);
    font-weight: var(--weight-semibold);
    overflow: hidden;
    flex-shrink: 0;
    user-select: none;
  }
  .avatar[data-tone='1'] {
    background: var(--color-viz-1);
  }
  .avatar[data-tone='2'] {
    background: var(--color-viz-2);
  }
  .avatar[data-tone='3'] {
    background: var(--color-viz-3);
  }
  .avatar[data-tone='4'] {
    background: var(--color-viz-4);
  }
  .avatar[data-tone='5'] {
    background: var(--color-viz-5);
  }
  .avatar[data-tone='6'] {
    background: var(--color-viz-6);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .initials {
    line-height: 1;
  }
</style>
