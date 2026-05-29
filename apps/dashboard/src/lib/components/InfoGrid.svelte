<script lang="ts">
  /**
   * Two-column read-only key/value grid — used in the device-detail Info
   * tab. Hairline-separated rows; label is mono-uppercase, value is mono
   * for verbatim identifiers (IPs, MACs, hostnames).
   */
  let { items }: { items: [string, string][] } = $props();
</script>

<div class="grid">
  {#each items as [k, v], i (k)}
    <div class="row" data-r={i % 2 === 0 ? 'l' : 'r'} data-last={i >= items.length - 2}>
      <span class="lbl">{k}</span>
      <span class="v mono">{v}</span>
    </div>
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    border: 1px solid var(--line);
    margin-top: var(--s-5);
  }
  .row {
    display: grid;
    grid-template-columns: 140px 1fr;
    padding: var(--s-4) var(--s-6);
    gap: var(--s-5);
    align-items: center;
    border-bottom: 1px solid var(--line);
  }
  .row[data-r='l'] {
    border-right: 1px solid var(--line);
  }
  .row[data-last='true'] {
    border-bottom: none;
  }
  .v {
    font-size: 12px;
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
  @media (max-width: 768px) {
    .grid {
      grid-template-columns: 1fr;
    }
    .row[data-r='l'] {
      border-right: none;
    }
    .row[data-last='true'] {
      border-bottom: 1px solid var(--line);
    }
    .row:last-child {
      border-bottom: none;
    }
  }
</style>
