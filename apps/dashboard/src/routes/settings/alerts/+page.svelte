<script lang="ts">
  import { onMount } from 'svelte';
  import { helm, type AlertRule, type AlertRuleInput } from '#lib/api/client';
  import { toast } from '#lib/stores/toast.svelte';
  import Button from '#lib/components/Button.svelte';
  import Card from '#lib/components/Card.svelte';
  import Badge from '#lib/components/Badge.svelte';
  import Modal from '#lib/components/Modal.svelte';
  import Form from '#lib/components/Form.svelte';
  import FormField from '#lib/components/FormField.svelte';
  import Input from '#lib/components/Input.svelte';
  import Select from '#lib/components/Select.svelte';
  import Checkbox from '#lib/components/Checkbox.svelte';
  import ConfirmDialog from '#lib/components/ConfirmDialog.svelte';
  import EmptyState from '#lib/components/EmptyState.svelte';
  import Spinner from '#lib/components/Spinner.svelte';
  import Banner from '#lib/components/Banner.svelte';
  import { Bell, Plus, Pencil, Trash2 } from '@lucide/svelte';
  import Icon from '#lib/components/Icon.svelte';

  let rules = $state<AlertRule[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);

  let editorOpen = $state(false);
  let editing = $state<AlertRule | null>(null); // null = create
  let formValues = $state<AlertRuleInput>(emptyRule());
  let deleteOpen = $state(false);
  let deleting = $state<AlertRule | null>(null);

  function emptyRule(): AlertRuleInput {
    return {
      name: '',
      description: '',
      enabled: true,
      metric: 'cpu_pct',
      operator: '>',
      threshold: 80,
      window_seconds: 60,
      severity: 'warn',
      selector: {},
    };
  }

  async function refresh() {
    loading = true;
    try {
      rules = await helm.listAlertRules();
      error = null;
    } catch (e) {
      error = (e as Error).message;
    } finally {
      loading = false;
    }
  }

  onMount(refresh);

  function openCreate() {
    editing = null;
    formValues = emptyRule();
    editorOpen = true;
  }
  function openEdit(r: AlertRule) {
    editing = r;
    formValues = {
      name: r.name,
      description: r.description ?? '',
      enabled: r.enabled,
      metric: r.metric,
      operator: r.operator,
      threshold: r.threshold,
      window_seconds: r.window_seconds,
      severity: r.severity,
      selector: r.selector,
    };
    editorOpen = true;
  }

  function validate(v: AlertRuleInput) {
    const errs: Partial<Record<keyof AlertRuleInput, string>> = {};
    if (!v.name.trim()) errs.name = 'Required';
    if (Number.isNaN(v.threshold)) errs.threshold = 'Must be a number';
    if (v.window_seconds < 1 || v.window_seconds > 3600) errs.window_seconds = 'Between 1 and 3600';
    return errs;
  }

  async function submit(v: AlertRuleInput) {
    // Coerce description '' → null so it stays NULL in the DB.
    const payload: AlertRuleInput = {
      ...v,
      description: v.description?.trim() ? v.description : null,
    };
    try {
      if (editing) {
        await helm.updateAlertRule(editing.id, payload);
        toast.success('Rule updated', v.name);
      } else {
        await helm.createAlertRule(payload);
        toast.success('Rule created', v.name);
      }
      editorOpen = false;
      await refresh();
    } catch (e) {
      toast.error('Save failed', (e as Error).message);
    }
  }

  async function toggle(r: AlertRule) {
    try {
      await helm.setAlertRuleEnabled(r.id, !r.enabled);
      r.enabled = !r.enabled;
      toast.success(`Rule ${r.enabled ? 'enabled' : 'disabled'}`, r.name);
    } catch (e) {
      toast.error('Toggle failed', (e as Error).message);
    }
  }

  function askDelete(r: AlertRule) {
    deleting = r;
    deleteOpen = true;
  }

  async function confirmDelete() {
    if (!deleting) return;
    try {
      await helm.deleteAlertRule(deleting.id);
      toast.success('Rule deleted', deleting.name);
      deleting = null;
      await refresh();
    } catch (e) {
      toast.error('Delete failed', (e as Error).message);
    }
  }

  function severityTone(s: string) {
    return s === 'critical' || s === 'error' ? 'danger' : s === 'warn' ? 'warn' : 'info';
  }

  function describe(r: AlertRule) {
    const metric =
      (
        {
          cpu_pct: 'CPU',
          mem_pct: 'Memory',
          disk_pct: 'Disk',
          temp_cpu_c: 'CPU temp',
        } as Record<string, string>
      )[r.metric] ?? r.metric;
    const unit = r.metric === 'temp_cpu_c' ? '°C' : '%';
    return `${metric} ${r.operator} ${r.threshold}${unit} for ${r.window_seconds}s`;
  }
</script>

<header class="title-row">
  <div>
    <h1>Alert rules</h1>
    <p class="muted">
      Rules evaluated against device metrics every sample. The engine reloads from the database
      every 30 s, so changes here propagate without restart.
    </p>
  </div>
  <Button onclick={openCreate}>
    <Icon icon={Plus} size="sm" /> New rule
  </Button>
</header>

{#if loading}
  <div class="center"><Spinner size="lg" /></div>
{:else if error}
  <Banner kind="error" title="Could not load rules">{error}</Banner>
{:else if rules.length === 0}
  <EmptyState
    icon={Bell}
    title="No alert rules yet"
    description="Create your first rule — e.g. 'CPU > 80% for 60s' with warn severity."
  >
    {#snippet actions()}
      <Button onclick={openCreate}>Create rule</Button>
    {/snippet}
  </EmptyState>
{:else}
  <div class="rules">
    {#each rules as r (r.id)}
      <Card padding="sm">
        <div class="rule">
          <div class="rule-main">
            <div class="rule-header">
              <strong>{r.name}</strong>
              <Badge tone={severityTone(r.severity)}>{r.severity}</Badge>
              {#if !r.enabled}<Badge tone="neutral">disabled</Badge>{/if}
            </div>
            <p class="cond mono">{describe(r)}</p>
            {#if r.description}<p class="muted small">{r.description}</p>{/if}
          </div>
          <div class="rule-actions">
            <Checkbox checked={r.enabled} onchange={() => toggle(r)} label="" />
            <Button variant="ghost" size="sm" onclick={() => openEdit(r)}>
              <Icon icon={Pencil} size="sm" /> Edit
            </Button>
            <Button variant="ghost" size="sm" onclick={() => askDelete(r)}>
              <Icon icon={Trash2} size="sm" />
            </Button>
          </div>
        </div>
      </Card>
    {/each}
  </div>
{/if}

<!-- Editor modal -->
<Modal bind:open={editorOpen} title={editing ? `Edit ${editing.name}` : 'New alert rule'} size="md">
  {#snippet body()}
    <Form values={formValues} {validate} onsubmit={submit}>
      {#snippet body({ errors, submitting })}
        <div class="form-grid">
          <FormField label="Name" required error={errors.name}>
            <Input
              bind:value={formValues.name}
              invalid={!!errors.name}
              placeholder="High CPU on prod"
            />
          </FormField>
          <FormField label="Severity">
            <Select
              bind:value={formValues.severity}
              options={[
                { value: 'info', label: 'info' },
                { value: 'warn', label: 'warn' },
                { value: 'error', label: 'error' },
                { value: 'critical', label: 'critical' },
              ]}
            />
          </FormField>
          <FormField label="Metric">
            <Select
              bind:value={formValues.metric}
              options={[
                { value: 'cpu_pct', label: 'CPU %' },
                { value: 'mem_pct', label: 'Memory %' },
                { value: 'disk_pct', label: 'Disk %' },
                { value: 'temp_cpu_c', label: 'CPU temperature °C' },
              ]}
            />
          </FormField>
          <FormField label="Operator">
            <Select
              bind:value={formValues.operator}
              options={[
                { value: '>', label: '> (greater than)' },
                { value: '>=', label: '≥ (greater or equal)' },
                { value: '<', label: '< (less than)' },
                { value: '<=', label: '≤ (less or equal)' },
                { value: '==', label: '= (equals)' },
              ]}
            />
          </FormField>
          <FormField label="Threshold" required error={errors.threshold}>
            <Input
              bind:value={
                () => String(formValues.threshold), (v) => (formValues.threshold = Number(v))
              }
              type="number"
              invalid={!!errors.threshold}
            />
          </FormField>
          <FormField
            label="Window (seconds)"
            hint="Must hold for at least N seconds"
            error={errors.window_seconds}
          >
            <Input
              bind:value={
                () => String(formValues.window_seconds),
                (v) => (formValues.window_seconds = parseInt(v, 10))
              }
              type="number"
              invalid={!!errors.window_seconds}
            />
          </FormField>
          <div class="form-full">
            <FormField label="Description" hint="Optional — shown in the rule list">
              <Input
                bind:value={formValues.description as string}
                placeholder="What does this catch?"
              />
            </FormField>
          </div>
          <div class="form-full">
            <Checkbox bind:checked={formValues.enabled} label="Enabled (evaluated by the engine)" />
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
  bind:open={deleteOpen}
  title={`Delete ${deleting?.name ?? 'rule'}?`}
  body="This permanently removes the rule. Any firing alerts it produced stay in the alert history."
  destructive
  confirmLabel="Delete"
  onconfirm={confirmDelete}
/>

<style>
  .title-row {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: var(--space-4);
    margin-bottom: var(--space-6);
  }
  h1 {
    margin: 0;
    font-size: var(--text-xl);
    font-weight: var(--weight-semibold);
  }
  .muted {
    color: var(--color-text-tertiary);
    font-size: var(--text-sm);
    margin: var(--space-1) 0 0;
    max-width: 540px;
  }
  .center {
    display: flex;
    justify-content: center;
    padding: var(--space-12);
  }
  .rules {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .rule {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-4);
  }
  .rule-main {
    flex: 1;
    min-width: 0;
  }
  .rule-header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .rule-header strong {
    font-size: var(--text-md);
    color: var(--color-text-primary);
  }
  .cond {
    margin: var(--space-1) 0 0;
    font-size: var(--text-sm);
    color: var(--color-text-secondary);
  }
  .small {
    font-size: var(--text-xs);
    margin-top: var(--space-1);
  }
  .rule-actions {
    display: flex;
    gap: var(--space-1);
    align-items: center;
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
</style>
