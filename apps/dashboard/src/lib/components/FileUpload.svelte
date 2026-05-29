<script lang="ts">
  // FileUpload with drag-and-drop + click-to-select.
  // Designed for the scripts upload flow: small text files, ≤ a few MB.
  // Returns the picked File(s); does NOT do the upload itself — the parent
  // can read with FileReader, send via fetch, etc.

  import Icon from './Icon.svelte';
  import { Upload, File as FileIcon, X } from '@lucide/svelte';

  let {
    accept,
    multiple = false,
    maxSizeBytes,
    files = $bindable<File[]>([]),
    onchange,
  }: {
    accept?: string;
    multiple?: boolean;
    maxSizeBytes?: number;
    files?: File[];
    onchange?: (files: File[]) => void;
  } = $props();

  let dragging = $state(false);
  let error = $state<string | null>(null);
  let input: HTMLInputElement;

  function accept_files(list: FileList | File[]) {
    const arr = Array.from(list);
    if (maxSizeBytes !== undefined) {
      const oversized = arr.find((f) => f.size > maxSizeBytes);
      if (oversized) {
        error = `${oversized.name} is too large (max ${formatSize(maxSizeBytes)})`;
        return;
      }
    }
    error = null;
    files = multiple ? [...files, ...arr] : arr.slice(0, 1);
    onchange?.(files);
  }

  function onDrop(e: DragEvent) {
    e.preventDefault();
    dragging = false;
    if (e.dataTransfer?.files) accept_files(e.dataTransfer.files);
  }

  function onPick(e: Event) {
    const list = (e.target as HTMLInputElement).files;
    if (list) accept_files(list);
  }

  function remove(idx: number) {
    files = files.filter((_, i) => i !== idx);
    onchange?.(files);
  }

  function formatSize(bytes: number) {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }
</script>

<div class="wrap">
  <button
    type="button"
    class="dropzone"
    data-dragging={dragging}
    aria-label="Select files"
    onclick={() => input.click()}
    ondragenter={() => (dragging = true)}
    ondragleave={() => (dragging = false)}
    ondragover={(e) => {
      e.preventDefault();
      dragging = true;
    }}
    ondrop={onDrop}
  >
    <Icon icon={Upload} size="lg" />
    <span class="primary">Drop files here, or click to browse</span>
    {#if accept}<span class="secondary">{accept}</span>{/if}
    {#if maxSizeBytes !== undefined}
      <span class="secondary">Max {formatSize(maxSizeBytes)}</span>
    {/if}
  </button>

  <input bind:this={input} type="file" {accept} {multiple} hidden onchange={onPick} />

  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}

  {#if files.length > 0}
    <ul class="files">
      {#each files as f, i (i)}
        <li>
          <Icon icon={FileIcon} size="sm" />
          <span class="name mono">{f.name}</span>
          <span class="size">{formatSize(f.size)}</span>
          <button
            class="remove"
            type="button"
            aria-label={`Remove ${f.name}`}
            onclick={() => remove(i)}
          >
            <Icon icon={X} size="sm" />
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .wrap {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .dropzone {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-6);
    border: 2px dashed var(--color-border-default);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
    color: var(--color-text-secondary);
    cursor: pointer;
    transition:
      border-color var(--duration-fast),
      background var(--duration-fast);
    font: inherit;
    text-align: center;
  }
  .dropzone:hover,
  .dropzone[data-dragging='true'] {
    border-color: var(--color-brand-600);
    background: var(--color-brand-50);
    color: var(--color-text-primary);
  }
  .primary {
    font-size: var(--text-sm);
  }
  .secondary {
    font-size: var(--text-xs);
    color: var(--color-text-tertiary);
  }

  .error {
    margin: 0;
    color: var(--color-status-critical);
    font-size: var(--text-sm);
  }

  .files {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .files li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    background: var(--color-bg-subtle);
    border-radius: var(--radius-md);
    font-size: var(--text-sm);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .size {
    color: var(--color-text-tertiary);
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
  }
  .remove {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    color: var(--color-text-tertiary);
    padding: var(--space-1);
    border-radius: var(--radius-sm);
  }
  .remove:hover {
    background: var(--color-bg-muted);
    color: var(--color-status-critical);
  }
</style>
