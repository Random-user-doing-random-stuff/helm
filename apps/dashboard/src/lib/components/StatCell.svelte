<script lang="ts">
  /**
   * Small read-only metadata cell — label above mono value. Used in the
   * device-detail header strip (IP / MAC / UPTIME / LAST SEEN) and in
   * the Info tab grid. Hairline-separated by the parent grid.
   */
  let {
    label,
    value,
    last = false,
  }: {
    label: string;
    value: string;
    last?: boolean;
  } = $props();
</script>

<div class="stat" data-last={last}>
  <span class="lbl">{label}</span>
  <span class="stat-value mono">{value}</span>
</div>

<style>
  .stat {
    padding: var(--s-4) var(--s-6);
    border-right: 1px solid var(--line);
  }
  .stat[data-last='true'] {
    border-right: none;
  }
  .stat-value {
    display: block;
    margin-top: var(--s-2);
    font-size: var(--t-base);
    color: var(--fg);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .lbl {
    font-family: var(--f-mono);
    font-size: var(--t-2xs);
    font-weight: var(--weight-medium);
    text-transform: uppercase;
    letter-spacing: var(--tr-wider);
    color: var(--fg-3);
  }
</style>
