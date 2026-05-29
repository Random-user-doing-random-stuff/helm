<script lang="ts">
  import type { Snippet } from 'svelte';

  /**
   * Small printer's marks at the four corners of a framed region — a
   * cartographic chart character. Optional inset label sits at the top-
   * right, broken out of the line with a bg fill.
   *
   * Use sparingly; corner marks are decorative chrome, not load-bearing.
   * Good for the login frame, hero panels on the System page, and
   * sometimes around a single hero metric.
   */
  let {
    label,
    children,
  }: {
    label?: string;
    children: Snippet;
  } = $props();
</script>

<div class="cm">
  {@render children()}
  <span class="mk tl" aria-hidden="true"></span>
  <span class="mk tr" aria-hidden="true"></span>
  <span class="mk bl" aria-hidden="true"></span>
  <span class="mk br" aria-hidden="true"></span>
  {#if label}
    <span class="cm-label stamp">{label}</span>
  {/if}
</div>

<style>
  .cm {
    position: relative;
  }
  .mk {
    position: absolute;
    width: 8px;
    height: 8px;
  }
  .mk.tl {
    top: -1px;
    left: -1px;
    border-top: 1px solid var(--line-3);
    border-left: 1px solid var(--line-3);
  }
  .mk.tr {
    top: -1px;
    right: -1px;
    border-top: 1px solid var(--line-3);
    border-right: 1px solid var(--line-3);
  }
  .mk.bl {
    bottom: -1px;
    left: -1px;
    border-bottom: 1px solid var(--line-3);
    border-left: 1px solid var(--line-3);
  }
  .mk.br {
    bottom: -1px;
    right: -1px;
    border-bottom: 1px solid var(--line-3);
    border-right: 1px solid var(--line-3);
  }
  .cm-label {
    position: absolute;
    top: -7px;
    right: 12px;
    padding: 0 var(--s-3);
    background: var(--bg);
  }
</style>
