<script lang="ts">
  // Internal "component browser". Every primitive in every variant, all on
  // one scrollable page. Lives under /dev/gallery; 404s in production.
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Badge from '$lib/components/Badge.svelte';
  import StatusDot from '$lib/components/StatusDot.svelte';
  import MetricGauge from '$lib/components/MetricGauge.svelte';
  import Input from '$lib/components/Input.svelte';
  import Select from '$lib/components/Select.svelte';
  import Checkbox from '$lib/components/Checkbox.svelte';
  import Card from '$lib/components/Card.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import Drawer from '$lib/components/Drawer.svelte';
  import Tabs from '$lib/components/Tabs.svelte';
  import Tooltip from '$lib/components/Tooltip.svelte';
  import Spinner from '$lib/components/Spinner.svelte';
  import EmptyState from '$lib/components/EmptyState.svelte';
  import Kbd from '$lib/components/Kbd.svelte';
  import KpiCard from '$lib/components/KpiCard.svelte';
  import Sparkline from '$lib/components/Sparkline.svelte';
  import Chart from '$lib/components/Chart.svelte';
  import ThemeSwitch from '$lib/components/ThemeSwitch.svelte';
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
  import FilterBar from '$lib/components/FilterBar.svelte';
  import Avatar from '$lib/components/Avatar.svelte';
  import ProgressBar from '$lib/components/ProgressBar.svelte';
  import Banner from '$lib/components/Banner.svelte';
  import Stepper from '$lib/components/Stepper.svelte';
  import FileUpload from '$lib/components/FileUpload.svelte';
  import TimeRange from '$lib/components/TimeRange.svelte';
  import MultiSelect from '$lib/components/MultiSelect.svelte';
  import Combobox from '$lib/components/Combobox.svelte';
  import DataTable from '$lib/components/DataTable.svelte';
  import Form from '$lib/components/Form.svelte';
  import FormField from '$lib/components/FormField.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import { Server, AlertTriangle, CircleCheck, Cpu, Trash2, RefreshCw } from '@lucide/svelte';

  let modalOpen = $state(false);
  let drawerOpen = $state(false);
  let confirmOpen = $state(false);
  let confirmTyped = $state(false);
  let checked = $state(false);
  let inputValue = $state('agent-001');
  let selectValue = $state('online');
  let query = $state('');
  let statusFilter = $state('');

  // State for new components below.
  let bannerDismissed = $state(false);
  let stepperStep = $state('verify');
  let uploaded = $state<File[]>([]);
  let multiTags = $state<string[]>(['prod']);
  let comboValue = $state<string>('a');
  const tagOptions = [
    { value: 'prod', label: 'Production' },
    { value: 'stage', label: 'Staging' },
    { value: 'dev', label: 'Development' },
    { value: 'eu-west', label: 'EU West' },
    { value: 'us-east', label: 'US East' }
  ];
  const tableRows = Array.from({ length: 23 }, (_, i) => ({
    id: `dev-${i.toString().padStart(3, '0')}`,
    hostname: `pi-${i.toString().padStart(3, '0')}`,
    cpu: Math.round(20 + Math.random() * 60),
    uptimeDays: Math.round(Math.random() * 90)
  }));
  const tableColumns = [
    { id: 'hostname', header: 'Hostname', sortable: true },
    { id: 'cpu', header: 'CPU %', sortable: true, align: 'right' as const },
    { id: 'uptimeDays', header: 'Up (days)', sortable: true, align: 'right' as const }
  ];

  // Demo form state
  let formValues = $state({ email: '', password: '' });
  const validateForm = (v: typeof formValues) => {
    const errs: { email?: string; password?: string } = {};
    if (!v.email) errs.email = 'Required';
    else if (!/.+@.+/.test(v.email)) errs.email = 'Looks invalid';
    if (!v.password) errs.password = 'Required';
    else if (v.password.length < 8) errs.password = 'At least 8 characters';
    return errs;
  };

  const now = Math.floor(Date.now() / 1000);
  const sparkData = [10, 12, 9, 14, 18, 16, 22, 19, 25, 23, 28, 26, 30];
  const chartTs = Array.from({ length: 60 }, (_, i) => now - (59 - i) * 60);
  const chartVals = Array.from({ length: 60 }, (_, i) =>
    40 + 20 * Math.sin(i / 5) + (Math.random() - 0.5) * 5
  );
</script>

<header>
  <h1>Helm DS · Gallery</h1>
  <p>
    Every primitive in every variant. Dev-only — not deployed to production. If you're
    a friend joining the project, start here.
  </p>
</header>

<section>
  <h2>Button</h2>
  <div class="row">
    {#each ['primary', 'secondary', 'ghost', 'destructive', 'link'] as v}
      <Button variant={v as 'primary'}>{v}</Button>
    {/each}
  </div>
  <div class="row">
    {#each ['sm', 'md', 'lg'] as s}
      <Button size={s as 'sm'}>size {s}</Button>
    {/each}
    <Button disabled>disabled</Button>
    <Button loading>loading</Button>
  </div>
</section>

<section>
  <h2>IconButton</h2>
  <div class="row">
    <IconButton icon={RefreshCw} label="Reload" />
    <IconButton icon={Trash2} label="Delete" variant="danger" />
    <IconButton icon={Cpu} label="Subtle" variant="subtle" />
    <IconButton icon={Cpu} label="Disabled" disabled />
  </div>
</section>

<section>
  <h2>Badge</h2>
  <div class="row">
    {#each ['neutral', 'brand', 'success', 'warn', 'danger', 'info'] as t}
      <Badge tone={t as 'neutral'}>{t}</Badge>
    {/each}
  </div>
  <div class="row">
    <Badge variant="outline">outline</Badge>
    <Badge variant="solid" tone="brand">solid</Badge>
    <Badge mono>v1.2.3</Badge>
    <Badge size="sm">small</Badge>
  </div>
</section>

<section>
  <h2>StatusDot</h2>
  <div class="row">
    {#each ['online', 'degraded', 'critical', 'offline', 'unknown'] as s}
      <StatusDot status={s as 'online'} label />
    {/each}
  </div>
</section>

<section>
  <h2>MetricGauge</h2>
  <div class="col" style="max-width:320px">
    <MetricGauge value={22} kind="cpu" />
    <MetricGauge value={73} kind="cpu" />
    <MetricGauge value={94} kind="cpu" />
    <MetricGauge value={45} kind="mem" />
    <MetricGauge value={62} kind="temp" />
    <MetricGauge value={82} kind="temp" />
  </div>
</section>

<section>
  <h2>Input / Select / Checkbox</h2>
  <div class="grid">
    <div><label>Default</label><Input bind:value={inputValue} /></div>
    <div><label>Mono + leading</label>
      <Input value="192.168.1.1" mono />
    </div>
    <div><label>Invalid</label><Input invalid value="bad@" /></div>
    <div><label>Disabled</label><Input disabled value="locked" /></div>
    <div><label>Select</label>
      <Select bind:value={selectValue} options={[
        { value: 'online', label: 'Online' },
        { value: 'offline', label: 'Offline' }
      ]} />
    </div>
    <div><label>Checkbox</label><Checkbox bind:checked label="Notify by email" /></div>
  </div>
</section>

<section>
  <h2>Card</h2>
  <div class="grid">
    <Card title="With title" subtitle="And a subtitle">Body content here.</Card>
    <Card padding="sm">Small padding</Card>
    <Card padding="none"><div style="padding:8px">No card padding (custom)</div></Card>
  </div>
</section>

<section>
  <h2>KpiCard</h2>
  <div class="grid">
    <KpiCard label="Online" value={982} icon={CircleCheck} tone="success" />
    <KpiCard label="Degraded" value={12} icon={AlertTriangle} tone="warn" />
    <KpiCard label="Critical" value={3} icon={Server} tone="danger" onclick={() => toast.info('clicked')} />
    <KpiCard label="Offline" value={5} tone="neutral" />
  </div>
</section>

<section>
  <h2>Tabs</h2>
  <Tabs tabs={[
    { id: 'a', label: 'Alpha' },
    { id: 'b', label: 'Bravo' },
    { id: 'c', label: 'Charlie' }
  ]}>
    {#snippet panel(id)}
      <Card>Panel content for tab <strong>{id}</strong></Card>
    {/snippet}
  </Tabs>
</section>

<section>
  <h2>Modal + Drawer + ConfirmDialog</h2>
  <div class="row">
    <Button onclick={() => (modalOpen = true)}>Open Modal</Button>
    <Button onclick={() => (drawerOpen = true)} variant="secondary">Open Drawer</Button>
    <Button onclick={() => (confirmOpen = true)} variant="destructive">Confirm Destructive</Button>
    <Button onclick={() => (confirmTyped = true)} variant="destructive">Confirm + type</Button>
  </div>
</section>

<section>
  <h2>Toast</h2>
  <div class="row">
    <Button onclick={() => toast.info('Info', 'Just so you know.')}>info</Button>
    <Button onclick={() => toast.success('Saved', 'Saved successfully.')}>success</Button>
    <Button onclick={() => toast.warn('Heads up', 'Disk above 80%.')}>warn</Button>
    <Button onclick={() => toast.error('Failed', 'Something broke.')}>error</Button>
    <Button onclick={() => toast.critical('CRITICAL', 'Production fleet alert.')}>critical</Button>
  </div>
</section>

<section>
  <h2>Misc</h2>
  <div class="col">
    <div><Spinner size="sm" /> <Spinner size="md" /> <Spinner size="lg" /></div>
    <div><Tooltip label="A hint"><Button size="sm">hover me</Button></Tooltip></div>
    <div><Kbd keys={['Ctrl', 'K']} /></div>
    <div><Sparkline values={sparkData} width={160} height={32} /></div>
    <div><ThemeSwitch /></div>
  </div>
</section>

<section>
  <h2>FilterBar</h2>
  <FilterBar
    bind:query
    placeholder="Search…"
    selects={[
      {
        id: 'status',
        label: 'Any status',
        value: statusFilter,
        options: [
          { value: 'online', label: 'Online' },
          { value: 'offline', label: 'Offline' }
        ]
      }
    ]}
    onselect={(id, v) => { if (id === 'status') statusFilter = v; }}
  />
</section>

<section>
  <h2>Chart</h2>
  <Card><Chart timestamps={chartTs} values={chartVals} unit="pct" label="CPU %" /></Card>
</section>

<section>
  <h2>EmptyState</h2>
  <Card padding="none">
    <EmptyState
      icon={Server}
      title="Nothing here"
      description="Try a different filter, or generate some fake devices."
    />
  </Card>
</section>

<section>
  <h2>Avatar</h2>
  <div class="row">
    {#each ['Sergio Pereira', 'Ana Silva', 'João Costa', 'Maria Santos', 'admin', 'k'] as n}
      <Avatar name={n} />
    {/each}
    <Avatar name="Big Test" size="lg" />
    <Avatar name="Extra Large" size="xl" />
  </div>
</section>

<section>
  <h2>ProgressBar</h2>
  <div class="col" style="max-width:360px">
    <ProgressBar value={15} label="Uploading" />
    <ProgressBar value={62} label="Rollout in progress" tone="brand" />
    <ProgressBar value={95} label="Almost done" tone="success" />
    <ProgressBar value={40} label="Indeterminate (no value)" indeterminate />
  </div>
</section>

<section>
  <h2>Banner</h2>
  <div class="col">
    <Banner title="Heads up" kind="info">Disk usage trending higher than usual on 3 devices.</Banner>
    <Banner title="Deployed" kind="success">Agent v0.4.2 rolled out to 100% of the fleet.</Banner>
    <Banner title="Cert expiring" kind="warn">12 devices have certs that expire in &lt; 7 days.</Banner>
    {#if !bannerDismissed}
      <Banner
        title="Database backup overdue"
        kind="error"
        dismissible
        ondismiss={() => (bannerDismissed = true)}
      >Last successful backup was 6 days ago.</Banner>
    {/if}
  </div>
</section>

<section>
  <h2>Stepper</h2>
  <Stepper
    current={stepperStep}
    steps={[
      { id: 'account', label: 'Account' },
      { id: 'verify', label: 'Verify TOTP' },
      { id: 'done', label: 'Done' }
    ]}
  />
  <div class="row" style="margin-top: var(--space-2)">
    {#each ['account', 'verify', 'done'] as s}
      <Button size="sm" variant={stepperStep === s ? 'primary' : 'ghost'} onclick={() => (stepperStep = s)}>
        → {s}
      </Button>
    {/each}
  </div>
</section>

<section>
  <h2>FileUpload</h2>
  <div style="max-width:480px">
    <FileUpload bind:files={uploaded} accept=".sh,.py" maxSizeBytes={64 * 1024} />
  </div>
</section>

<section>
  <h2>TimeRange</h2>
  <TimeRange />
</section>

<section>
  <h2>MultiSelect</h2>
  <div style="max-width:360px">
    <MultiSelect bind:selected={multiTags} options={tagOptions} placeholder="Pick tags…" />
  </div>
</section>

<section>
  <h2>Combobox</h2>
  <div style="max-width:280px">
    <Combobox
      bind:value={comboValue}
      options={[
        { value: 'a', label: 'pi-001 · eu-west · prod' },
        { value: 'b', label: 'pi-002 · eu-west · prod' },
        { value: 'c', label: 'pi-100 · us-east · staging' },
        { value: 'd', label: 'pi-201 · us-east · dev' }
      ]}
      placeholder="Search devices…"
    />
  </div>
</section>

<section>
  <h2>DataTable</h2>
  <DataTable
    columns={tableColumns}
    rows={tableRows}
    pageSize={10}
    rowKey={(r) => r.id}
  >
    {#snippet cell(row, col)}
      {#if col.id === 'hostname'}
        <span class="mono">{row.hostname}</span>
      {:else}
        {row[col.id]}
      {/if}
    {/snippet}
  </DataTable>
</section>

<section>
  <h2>Form + FormField</h2>
  <div style="max-width:360px">
    <Form
      values={formValues}
      validate={validateForm}
      onsubmit={(v) => toast.success('Form submitted', v.email)}
    >
      {#snippet body({ errors, submitting })}
        <div class="col" style="gap: var(--space-3)">
          <FormField label="Email" required error={errors.email}>
            <Input bind:value={formValues.email} type="email" invalid={!!errors.email} />
          </FormField>
          <FormField label="Password" required hint="At least 8 characters" error={errors.password}>
            <Input bind:value={formValues.password} type="password" invalid={!!errors.password} />
          </FormField>
          <Button type="submit" loading={submitting}>Sign in</Button>
        </div>
      {/snippet}
    </Form>
  </div>
</section>

<Modal bind:open={modalOpen} title="Modal example">
  {#snippet body()}
    <p>Press ESC or click the backdrop to close. The body is a snippet slot.</p>
  {/snippet}
  {#snippet footer()}
    <Button variant="secondary" onclick={() => (modalOpen = false)}>Cancel</Button>
    <Button onclick={() => (modalOpen = false)}>OK</Button>
  {/snippet}
</Modal>

<Drawer bind:open={drawerOpen} title="Drawer example" side="right">
  {#snippet body()}
    <p>Right-side drawer. Same close semantics as Modal.</p>
  {/snippet}
</Drawer>

<ConfirmDialog
  bind:open={confirmOpen}
  title="Reboot 12 devices?"
  body="This will reboot every production device in the eu-west region."
  destructive
  confirmLabel="Reboot"
  onconfirm={() => toast.success('Reboot queued')}
/>

<ConfirmDialog
  bind:open={confirmTyped}
  title="Delete tenant?"
  body="This action cannot be undone."
  destructive
  confirmLabel="Delete"
  typeToConfirm="DELETE"
  onconfirm={() => toast.success('Tenant deleted')}
/>

<style>
  header {
    margin-bottom: var(--space-8);
    padding-bottom: var(--space-4);
    border-bottom: var(--border-width) solid var(--color-border-default);
  }
  h1 { margin: 0 0 var(--space-2); font-size: var(--text-2xl); }
  header p { margin: 0; color: var(--color-text-secondary); font-size: var(--text-sm); max-width: 640px; }
  section { margin-bottom: var(--space-8); }
  h2 {
    font-size: var(--text-md);
    margin: 0 0 var(--space-3);
    color: var(--color-text-secondary);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    font-weight: var(--weight-semibold);
  }
  .row { display: flex; gap: var(--space-2); flex-wrap: wrap; align-items: center; margin-bottom: var(--space-2); }
  .col { display: flex; flex-direction: column; gap: var(--space-2); }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: var(--space-3);
  }
  label {
    display: block;
    font-size: var(--text-xs);
    color: var(--color-text-tertiary);
    margin-bottom: var(--space-1);
  }
</style>
