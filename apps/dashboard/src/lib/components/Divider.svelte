<script lang="ts">
  /**
   * Hairline divider with optional inset stamp + label — gives sections a
   * cartographic legend feel. Without `stamp`/`label`, it's just a 1px line.
   *
   * Example:
   *   <Divider stamp="[01.A]" label="VITALS · 60s WINDOW" />
   */
  let {
    label,
    stamp,
  }: {
    label?: string;
    stamp?: string;
  } = $props();

  const hasInset = $derived(!!(label || stamp));
</script>

{#if hasInset}
  <div class="row">
    {#if stamp}<span class="stamp">{stamp}</span>{/if}
    {#if label}<span class="lbl">{label}</span>{/if}
    <span class="line"></span>
  </div>
{:else}
  <hr class="hr" />
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    color: var(--fg-3);
  }
  .line {
    flex: 1;
    height: 1px;
    background: var(--line);
  }
  .hr {
    border: none;
    height: 1px;
    background: var(--line);
    margin: 0;
  }
</style>
