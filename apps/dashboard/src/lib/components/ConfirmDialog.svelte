<script lang="ts">
  import Modal from './Modal.svelte';
  import Button from './Button.svelte';
  import Input from './Input.svelte';

  let {
    open = $bindable(false),
    title,
    // Rendered as {body} inside the same-named `body` snippet below; the svelte
    // parser's scope analysis misses that cross-reference (the prop does render
    // — see ConfirmDialog.test), so silence the false "unused" here.
    // eslint-disable-next-line @typescript-eslint/no-unused-vars
    body,
    confirmLabel = 'Confirm',
    cancelLabel = 'Cancel',
    destructive = false,
    /** If set, user must type this string verbatim to enable the confirm button. */
    typeToConfirm,
    onconfirm,
    oncancel,
  }: {
    open?: boolean;
    title: string;
    body: string;
    confirmLabel?: string;
    cancelLabel?: string;
    destructive?: boolean;
    typeToConfirm?: string;
    onconfirm?: () => void | Promise<void>;
    oncancel?: () => void;
  } = $props();

  let typed = $state('');
  let submitting = $state(false);

  const canConfirm = $derived(typeToConfirm ? typed === typeToConfirm : true);

  async function confirm() {
    submitting = true;
    try {
      await onconfirm?.();
      open = false;
      typed = '';
    } finally {
      submitting = false;
    }
  }

  function cancel() {
    open = false;
    typed = '';
    oncancel?.();
  }
</script>

<Modal bind:open {title} size="sm" onclose={cancel}>
  {#snippet body()}
    <p class="msg">{body}</p>
    {#if typeToConfirm}
      <label class="confirm-field">
        <span>Type <code class="mono">{typeToConfirm}</code> to confirm:</span>
        <Input bind:value={typed} mono />
      </label>
    {/if}
  {/snippet}
  {#snippet footer()}
    <Button variant="secondary" onclick={cancel}>{cancelLabel}</Button>
    <Button
      variant={destructive ? 'destructive' : 'primary'}
      loading={submitting}
      disabled={!canConfirm}
      onclick={confirm}
    >
      {confirmLabel}
    </Button>
  {/snippet}
</Modal>

<style>
  .msg {
    margin: 0;
    color: var(--color-text-secondary);
    font-size: var(--text-sm);
    line-height: var(--leading-md);
  }
  .confirm-field {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-top: var(--space-4);
    font-size: var(--text-sm);
    color: var(--color-text-secondary);
  }
  code {
    font-size: var(--text-xs);
    padding: 1px 6px;
    background: var(--color-bg-subtle);
    border-radius: var(--radius-sm);
  }
</style>
