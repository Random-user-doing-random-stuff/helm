<script lang="ts">
  import { onMount } from 'svelte';
  import { helm, type Script, type ScriptInput } from '$lib/api/client';
  import { toast } from '$lib/stores/toast.svelte';
  import Button from '$lib/components/Button.svelte';
  import Card from '$lib/components/Card.svelte';
  import Badge from '$lib/components/Badge.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import Form from '$lib/components/Form.svelte';
  import FormField from '$lib/components/FormField.svelte';
  import Input from '$lib/components/Input.svelte';
  import Select from '$lib/components/Select.svelte';
  import Checkbox from '$lib/components/Checkbox.svelte';
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
  import EmptyState from '$lib/components/EmptyState.svelte';
  import Banner from '$lib/components/Banner.svelte';
  import Skeleton from '$lib/components/Skeleton.svelte';
  import Icon from '$lib/components/Icon.svelte';
  import { ScrollText, Plus, Pencil, Archive } from '@lucide/svelte';

  let scripts = $state<Script[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let includeArchived = $state(false);

  let editorOpen = $state(false);
  let editing = $state<Script | null>(null);
  let formValues = $state<ScriptInput>(emptyScript());

  let archiveOpen = $state(false);
  let archiving = $state<Script | null>(null);

  const INTERPRETERS = [
    { value: '/bin/sh', label: '/bin/sh (POSIX)' },
    { value: '/bin/bash', label: '/bin/bash' },
    { value: '/usr/bin/python3', label: '/usr/bin/python3' },
  ];

  function emptyScript(): ScriptInput {
    return {
      name: '',
      description: '',
      content: '',
      interpreter: '/bin/sh',
      timeout_seconds: 60,
    };
  }

  async function refresh() {
    loading = true;
    try {
      scripts = await helm.listScripts(includeArchived);
      error = null;
    } catch (e) {
      error = (e as Error).message;
    } finally {
      loading = false;
    }
  }
  onMount(refresh);

  $effect(() => {
    // Re-fetch when the archived toggle flips. Reading the value subscribes
    // the effect to it without manual wiring.
    void includeArchived;
    refresh();
  });

  function openCreate() {
    editing = null;
    formValues = emptyScript();
    editorOpen = true;
  }
  function openEdit(s: Script) {
    editing = s;
    formValues = {
      name: s.name,
      description: s.description ?? '',
      content: s.content,
      interpreter: s.interpreter,
      timeout_seconds: s.timeout_seconds,
    };
    editorOpen = true;
  }

  function validate(v: ScriptInput) {
    const errs: Partial<Record<keyof ScriptInput, string>> = {};
    if (!v.name.trim()) errs.name = 'Required';
    if (!v.content.trim()) errs.content = 'Script body is required';
    if (v.content.length > 64 * 1024) errs.content = 'Exceeds 64 KiB';
    if (v.timeout_seconds < 1 || v.timeout_seconds > 3600)
      errs.timeout_seconds = 'Between 1 and 3600';
    return errs;
  }

  async function submit(v: ScriptInput) {
    const payload: ScriptInput = {
      ...v,
      description: v.description?.trim() ? v.description : null,
    };
    try {
      if (editing) {
        await helm.updateScript(editing.id, payload);
        toast.success('Script updated', v.name);
      } else {
        await helm.createScript(payload);
        toast.success('Script created', v.name);
      }
      editorOpen = false;
      await refresh();
    } catch (e) {
      toast.error('Save failed', (e as Error).message);
    }
  }

  function askArchive(s: Script) {
    archiving = s;
    archiveOpen = true;
  }
  async function confirmArchive() {
    if (!archiving) return;
    try {
      await helm.archiveScript(archiving.id);
      toast.success('Script archived', archiving.name);
      archiving = null;
      await refresh();
    } catch (e) {
      toast.error('Archive failed', (e as Error).message);
    }
  }
</script>

<header class="title-row">
  <div>
    <a href="/settings" class="back">← Settings</a>
    <h1>Scripts</h1>
    <p class="muted">
      Pre-approved scripts shipped to agents via the <code class="mono">run_script</code> command.
      The agent matches <code class="mono">script_hash</code> against
      <code class="mono">/etc/fleet/scripts/</code> at execution time, so editing here doesn't bypass
      the on-device allow-list.
    </p>
  </div>
  <Button onclick={openCreate}>
    <Icon icon={Plus} size="sm" /> New script
  </Button>
</header>

<div class="toolbar">
  <Checkbox bind:checked={includeArchived} label="Show archived" />
</div>

{#if loading}
  <div class="rows">
    {#each Array(3) as _, i (i)}
      <Card padding="sm"><Skeleton width="50%" /></Card>
    {/each}
  </div>
{:else if error}
  <Banner kind="error" title="Could not load scripts">{error}</Banner>
{:else if scripts.length === 0}
  <EmptyState
    icon={ScrollText}
    title={includeArchived ? 'No scripts yet' : 'No active scripts'}
    description="Create your first script — e.g. a 5-second healthcheck or log-rotation helper."
  >
    {#snippet actions()}
      <Button onclick={openCreate}>Create script</Button>
    {/snippet}
  </EmptyState>
{:else}
  <div class="rows">
    {#each scripts as s (s.id)}
      {@const archived = !!s.archived_at}
      <Card padding="sm">
        <div class="row" data-archived={archived}>
          <div class="info">
            <div class="info-line">
              <strong>{s.name}</strong>
              <Badge tone="neutral" mono>{s.interpreter}</Badge>
              <Badge tone="info">{s.timeout_seconds}s</Badge>
              {#if archived}<Badge tone="neutral">archived</Badge>{/if}
            </div>
            {#if s.description}<p class="desc muted">{s.description}</p>{/if}
            <p class="hash mono muted">
              sha256:{s.content_hash.slice(0, 16)}…{s.content_hash.slice(-8)}
            </p>
          </div>
          <div class="actions">
            <Button variant="ghost" size="sm" disabled={archived} onclick={() => openEdit(s)}>
              <Icon icon={Pencil} size="sm" /> Edit
            </Button>
            {#if !archived}
              <Button variant="ghost" size="sm" onclick={() => askArchive(s)}>
                <Icon icon={Archive} size="sm" /> Archive
              </Button>
            {/if}
          </div>
        </div>
      </Card>
    {/each}
  </div>
{/if}

<!-- Editor modal -->
<Modal bind:open={editorOpen} title={editing ? `Edit ${editing.name}` : 'New script'} size="lg">
  {#snippet body()}
    <Form values={formValues} {validate} onsubmit={submit}>
      {#snippet body({ errors, submitting })}
        <div class="form-grid">
          <FormField label="Name" required error={errors.name}>
            <Input bind:value={formValues.name} invalid={!!errors.name} placeholder="rotate-logs" />
          </FormField>
          <FormField label="Interpreter">
            <Select bind:value={formValues.interpreter} options={INTERPRETERS} />
          </FormField>
          <div class="form-full">
            <FormField label="Description" hint="Optional — shown in the list">
              <Input
                bind:value={formValues.description as string}
                placeholder="Rotates /var/log/*.log older than 7 days"
              />
            </FormField>
          </div>
          <FormField
            label="Timeout (seconds)"
            hint="1–3600. The agent kills the process at this point."
            error={errors.timeout_seconds}
          >
            <Input
              bind:value={
                () => String(formValues.timeout_seconds),
                (v) => (formValues.timeout_seconds = parseInt(v, 10))
              }
              type="number"
              invalid={!!errors.timeout_seconds}
            />
          </FormField>
          <div class="form-full">
            <FormField
              label="Script body"
              required
              hint="Plain text. Max 64 KiB. Shebang is implicit from interpreter."
              error={errors.content}
            >
              <textarea
                class="code"
                bind:value={formValues.content}
                rows="14"
                spellcheck="false"
                placeholder={`#!/bin/sh\nset -eu\necho "hello from $(hostname)"`}
              ></textarea>
            </FormField>
          </div>
        </div>
        <footer class="form-footer">
          <Button variant="secondary" onclick={() => (editorOpen = false)}>Cancel</Button>
          <Button type="submit" loading={submitting}>{editing ? 'Save' : 'Create'}</Button>
        </footer>
      {/snippet}
    </Form>
  {/snippet}
</Modal>

<ConfirmDialog
  bind:open={archiveOpen}
  title={`Archive ${archiving?.name ?? 'script'}?`}
  body="Archived scripts can no longer be dispatched. Their hash is preserved so historical run_script audit entries remain meaningful."
  confirmLabel="Archive"
  onconfirm={confirmArchive}
/>

<style>
  .title-row {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: var(--space-4);
    margin-bottom: var(--space-4);
  }
  .back {
    color: var(--color-text-secondary);
    font-size: var(--text-sm);
    text-decoration: none;
  }
  .back:hover {
    color: var(--color-text-primary);
  }
  h1 {
    margin: var(--space-1) 0 0;
    font-size: var(--text-xl);
    font-weight: var(--weight-semibold);
  }
  .muted {
    color: var(--color-text-tertiary);
    font-size: var(--text-sm);
    margin: var(--space-2) 0 0;
    max-width: 700px;
  }
  .toolbar {
    margin-bottom: var(--space-3);
    display: flex;
    justify-content: flex-end;
  }
  .rows {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .row {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: var(--space-4);
  }
  .row[data-archived='true'] {
    opacity: 0.65;
  }
  .info {
    min-width: 0;
    flex: 1;
  }
  .info-line {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .info-line strong {
    color: var(--color-text-primary);
  }
  .desc {
    margin: var(--space-1) 0 0;
    font-size: var(--text-sm);
  }
  .hash {
    margin: var(--space-1) 0 0;
    font-size: var(--text-xs);
  }
  .actions {
    display: flex;
    gap: var(--space-2);
    flex-shrink: 0;
  }
  .form-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3) var(--space-4);
  }
  .form-full {
    grid-column: 1 / -1;
  }
  .form-footer {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
    margin-top: var(--space-5);
    padding-top: var(--space-3);
    border-top: var(--border-width) solid var(--color-border-default);
  }
  .code {
    width: 100%;
    padding: var(--space-3);
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-md);
    font-family: var(--font-mono);
    font-size: var(--text-xs);
    line-height: var(--leading-base);
    color: var(--color-text-primary);
    resize: vertical;
    min-height: 200px;
  }
  .code:focus {
    outline: 2px solid var(--color-brand-600);
    outline-offset: -1px;
    border-color: transparent;
  }
</style>
