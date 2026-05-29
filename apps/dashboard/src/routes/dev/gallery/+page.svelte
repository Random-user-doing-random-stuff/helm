<script lang="ts">
  // Internal "component browser". Every primitive in every variant, all on
  // one scrollable page. Lives under /dev/gallery; 404s in production.
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Badge from '$lib/components/Badge.svelte';
  import StatusDot from '$lib/components/StatusDot.svelte';
  import MetricGauge from '$lib/components/MetricGauge.svelte';
  // Cartography primitives — added in the Helm 2.0 redesign.
  import HelmGlyph from '$lib/components/HelmGlyph.svelte';
  import MetricBar from '$lib/components/MetricBar.svelte';
  import CornerMarks from '$lib/components/CornerMarks.svelte';
  import Divider from '$lib/components/Divider.svelte';
  import Vital from '$lib/components/Vital.svelte';
  import SevTile from '$lib/components/SevTile.svelte';
  import StatCell from '$lib/components/StatCell.svelte';
  import BigMetric from '$lib/components/BigMetric.svelte';
  import InfoGrid from '$lib/components/InfoGrid.svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import List from '$lib/components/List.svelte';
  import ListItem from '$lib/components/ListItem.svelte';
  import Input from '$lib/components/Input.svelte';
  import Select from '$lib/components/Select.svelte';
  import Checkbox from '$lib/components/Checkbox.svelte';
  import Card from '$lib/components/Card.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import Drawer from '$lib/components/Drawer.svelte';
  import Tabs from '$lib/components/Tabs.svelte';
  import Tooltip from '$lib/components/Tooltip.svelte';
  import Spinner from '$lib/components/Spinner.svelte';
  import Skeleton from '$lib/components/Skeleton.svelte';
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
  let bannerDismissed = $state({ info: false, success: false, warn: false, error: false });
  let stepperStep = $state('verify');
  let uploaded = $state<File[]>([]);
  let multiTags = $state<string[]>(['prod']);
  let comboValue = $state<string>('a');
  const tagOptions = [
    { value: 'prod', label: 'Production' },
    { value: 'stage', label: 'Staging' },
    { value: 'dev', label: 'Development' },
    { value: 'eu-west', label: 'EU West' },
    { value: 'us-east', label: 'US East' },
  ];
  const tableRows = Array.from({ length: 23 }, (_, i) => ({
    id: `dev-${i.toString().padStart(3, '0')}`,
    hostname: `pi-${i.toString().padStart(3, '0')}`,
    cpu: Math.round(20 + Math.random() * 60),
    uptimeDays: Math.round(Math.random() * 90),
  }));
  const tableColumns = [
    { id: 'hostname', header: 'Hostname', sortable: true },
    { id: 'cpu', header: 'CPU %', sortable: true, align: 'right' as const },
    { id: 'uptimeDays', header: 'Up (days)', sortable: true, align: 'right' as const },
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
  const chartVals = Array.from(
    { length: 60 },
    (_, i) => 40 + 20 * Math.sin(i / 5) + (Math.random() - 0.5) * 5,
  );
</script>

<PageHeader
  title="Design system"
  description="Every primitive in every variant. Dev-only — not deployed to production. If you're a friend joining the project, start here."
>
  {#snippet eyebrow()}<span>04 SYSTEM · cartography</span>{/snippet}
</PageHeader>

<!-- ── [04.A] Cartography primitives ─────────────────────────── -->
<Divider stamp="[04.A]" label="CARTOGRAPHY · NEW IN HELM 2.0" />

<section class="cart-row">
  <div class="cart-pair">
    <span class="lbl">HelmGlyph</span>
    <div class="row">
      <HelmGlyph size={24} />
      <HelmGlyph size={32} />
      <HelmGlyph size={48} />
    </div>
  </div>
  <div class="cart-pair">
    <span class="lbl">Divider</span>
    <div class="col">
      <Divider />
      <Divider stamp="[01.A]" label="VITALS · 60s WINDOW" />
    </div>
  </div>
</section>

<section>
  <span class="lbl">CornerMarks</span>
  <div class="cm-demo">
    <CornerMarks label="EXAMPLE">
      <div class="cm-body">A framed region with printer's marks at each corner.</div>
    </CornerMarks>
  </div>
</section>

<section>
  <span class="lbl">Vital cells (Fleet KPI band)</span>
  <div class="vital-band">
    <Vital label="ONLINE" value={24} max={28} tone="ok" sub="of 28" index="01" />
    <Vital label="DEGRADED" value={3} tone="warn" sub="needs attention" index="02" />
    <Vital label="CRITICAL" value={1} tone="crit" sub="unreachable" index="03" />
    <Vital
      label="AVG CPU"
      value="42%"
      tone="ok"
      sub="peak 78%"
      spark={[20, 22, 21, 28, 26, 30, 38, 42, 46, 50, 42]}
      index="04"
    />
  </div>
</section>

<section>
  <span class="lbl">SevTile (Alerts)</span>
  <div class="sev-band">
    <SevTile label="CRITICAL" count={4} tone="crit" index="01" on onclick={() => {}} />
    <SevTile label="WARNING" count={7} tone="warn" index="02" on onclick={() => {}} />
    <SevTile label="INFO" count={2} tone="info" index="03" on={false} onclick={() => {}} />
  </div>
</section>

<section>
  <span class="lbl">MetricBar</span>
  <div class="col" style="max-width:360px">
    <MetricBar value={42} tone="ok" label="CPU" />
    <MetricBar value={73} tone="warn" label="MEM" />
    <MetricBar value={91} tone="crit" label="DISK" />
    <MetricBar value={null} tone="ok" label="TEMP" />
  </div>
</section>

<section>
  <span class="lbl">BigMetric</span>
  <div class="bigm-band">
    <BigMetric
      label="CPU"
      value={42}
      unit="%"
      tone="ok"
      hist={[20, 22, 21, 28, 26, 30, 38, 42]}
      windowLabel="60m"
    />
    <BigMetric
      label="MEM"
      value={67}
      unit="%"
      tone="warn"
      hist={[50, 55, 60, 62, 64, 66, 67]}
      windowLabel="60m"
    />
    <BigMetric label="TEMP" value={null} unit="°C" tone="ok" hist={[]} windowLabel="60m" />
  </div>
</section>

<section>
  <span class="lbl">StatCell (device-detail strip)</span>
  <div class="stat-band">
    <StatCell label="IP" value="10.0.1.42" />
    <StatCell label="MAC" value="b8:27:eb:e6:bd:0c" />
    <StatCell label="UPTIME" value="14d 3h" />
    <StatCell label="LAST SEEN" value="3s ago" last />
  </div>
</section>

<section>
  <span class="lbl">InfoGrid</span>
  <InfoGrid
    items={[
      ['HOSTNAME', 'helm-pi-04'],
      ['MODEL', 'Raspberry Pi 5'],
      ['ARCH', 'aarch64'],
      ['MEMORY', '8 GB LPDDR4'],
      ['CORES', '4'],
      ['STORAGE', '64 GB SD'],
    ]}
  />
</section>

<section>
  <span class="lbl">List + ListItem</span>
  <List>
    <ListItem onclick={() => {}}>
      <strong>helm-pi-01</strong>
      <span class="muted">10.0.1.41 · 14d 3h uptime</span>
    </ListItem>
    <ListItem onclick={() => {}} state="selected">
      <strong>helm-pi-02</strong>
      <span class="muted">10.0.1.42 · 7d 12h uptime</span>
    </ListItem>
    <ListItem state="muted">
      <strong>helm-pi-03</strong>
      <span class="muted">unreachable</span>
    </ListItem>
  </List>
</section>

<!-- ── [04.B] Legacy primitives ─────────────────────────────── -->
<Divider stamp="[04.B]" label="PRIMITIVES" />

<section>
  <h2>Button</h2>
  <div class="row">
    {#each ['primary', 'secondary', 'ghost', 'destructive', 'link'] as v (v)}
      <Button variant={v as 'primary'}>{v}</Button>
    {/each}
  </div>
  <div class="row">
    {#each ['sm', 'md', 'lg'] as s (s)}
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
    {#each ['neutral', 'brand', 'success', 'warn', 'danger', 'info'] as t (t)}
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
    {#each ['online', 'degraded', 'critical', 'offline', 'unknown'] as s (s)}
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
    <FormField label="Default"><Input bind:value={inputValue} /></FormField>
    <FormField label="Mono"><Input value="192.168.1.1" mono /></FormField>
    <FormField label="Invalid" error="Looks malformed">
      <Input invalid value="bad@" />
    </FormField>
    <FormField label="Disabled"><Input disabled value="locked" /></FormField>
    <FormField label="Select">
      <Select
        bind:value={selectValue}
        options={[
          { value: 'online', label: 'Online' },
          { value: 'offline', label: 'Offline' },
        ]}
      />
    </FormField>
    <FormField label="Checkbox">
      <Checkbox bind:checked label="Notify by email" />
    </FormField>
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
    <KpiCard
      label="Critical"
      value={3}
      icon={Server}
      tone="danger"
      onclick={() => toast.info('clicked')}
    />
    <KpiCard label="Offline" value={5} tone="neutral" />
  </div>
</section>

<section>
  <h2>Tabs</h2>
  <Tabs
    tabs={[
      { id: 'a', label: 'Alpha' },
      { id: 'b', label: 'Bravo' },
      { id: 'c', label: 'Charlie' },
    ]}
  >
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
  <h2>Spinner</h2>
  <div class="row">
    <Spinner size="sm" />
    <Spinner size="md" />
    <Spinner size="lg" />
  </div>
</section>

<section>
  <h2>Skeleton</h2>
  <p class="muted">
    Layout-preserving loading placeholders. Use instead of a centered spinner for list/table loads.
  </p>
  <div class="col">
    <Skeleton width="60%" />
    <Skeleton width="80%" />
    <Skeleton width="40%" />
  </div>
  <div class="row" style="margin-top: var(--space-3); align-items: center;">
    <Skeleton variant="circle" width="32px" />
    <div style="flex: 1;">
      <Skeleton width="40%" />
      <div style="height: var(--space-1);"></div>
      <Skeleton width="70%" />
    </div>
  </div>
  <div style="margin-top: var(--space-3);">
    <Skeleton variant="block" width="100%" height="120px" />
  </div>
</section>

<section>
  <h2>Tooltip</h2>
  <div class="row">
    <Tooltip label="Top placement (default)"><Button size="sm">top</Button></Tooltip>
    <Tooltip label="Bottom placement" placement="bottom"><Button size="sm">bottom</Button></Tooltip>
    <Tooltip label="Right placement" placement="right"><Button size="sm">right</Button></Tooltip>
  </div>
</section>

<section>
  <h2>Kbd</h2>
  <div class="row">
    <Kbd keys={['Esc']} />
    <Kbd keys={['Ctrl', 'K']} />
    <Kbd keys={['Cmd', 'Shift', 'P']} />
  </div>
</section>

<section>
  <h2>Sparkline</h2>
  <div class="col">
    <div><Sparkline values={sparkData} width={160} height={32} /></div>
    <div><Sparkline values={sparkData.slice().reverse()} width={240} height={24} /></div>
  </div>
</section>

<section>
  <h2>ThemeSwitch</h2>
  <ThemeSwitch />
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
          { value: 'offline', label: 'Offline' },
        ],
      },
    ]}
    onselect={(id, v) => {
      if (id === 'status') statusFilter = v;
    }}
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
    {#each ['Sergio Pereira', 'Ana Silva', 'João Costa', 'Maria Santos', 'admin', 'k'] as n (n)}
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
  <p class="muted">
    All four kinds are dismissible here for demo. In production it's case-by-case — info/warn
    usually stay until the underlying state resolves; errors get an explicit ack.
  </p>
  <div class="col">
    {#if !bannerDismissed.info}
      <Banner
        title="Heads up"
        kind="info"
        dismissible
        ondismiss={() => (bannerDismissed.info = true)}
        >Disk usage trending higher than usual on 3 devices.</Banner
      >
    {/if}
    {#if !bannerDismissed.success}
      <Banner
        title="Deployed"
        kind="success"
        dismissible
        ondismiss={() => (bannerDismissed.success = true)}
        >Agent v0.4.2 rolled out to 100% of the fleet.</Banner
      >
    {/if}
    {#if !bannerDismissed.warn}
      <Banner
        title="Cert expiring"
        kind="warn"
        dismissible
        ondismiss={() => (bannerDismissed.warn = true)}
        >12 devices have certs that expire in &lt; 7 days.</Banner
      >
    {/if}
    {#if !bannerDismissed.error}
      <Banner
        title="Database backup overdue"
        kind="error"
        dismissible
        ondismiss={() => (bannerDismissed.error = true)}
        >Last successful backup was 6 days ago.</Banner
      >
    {/if}
    {#if bannerDismissed.info && bannerDismissed.success && bannerDismissed.warn && bannerDismissed.error}
      <Button
        variant="ghost"
        size="sm"
        onclick={() => {
          bannerDismissed = { info: false, success: false, warn: false, error: false };
        }}>Restore banners</Button
      >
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
      { id: 'done', label: 'Done' },
    ]}
  />
  <div class="row" style="margin-top: var(--space-2)">
    {#each ['account', 'verify', 'done'] as s (s)}
      <Button
        size="sm"
        variant={stepperStep === s ? 'primary' : 'ghost'}
        onclick={() => (stepperStep = s)}
      >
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
        { value: 'd', label: 'pi-201 · us-east · dev' },
      ]}
      placeholder="Search devices…"
    />
  </div>
</section>

<section>
  <h2>DataTable</h2>
  <DataTable columns={tableColumns} rows={tableRows} pageSize={10} rowKey={(r) => r.id}>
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

<!-- ─────────────────────────────────────────────────────────────────────
     Patterns. Composed examples, not single primitives. The point is to
     show how the primitives fit together for recurring page-level needs
     (auth, settings, bulk select, entity header). When a new page needs
     one of these layouts, copy from here rather than reinventing.
     ───────────────────────────────────────────────────────────────────── -->

<h1 class="patterns-header">Patterns</h1>

<section>
  <h2>Auth card</h2>
  <div style="max-width:380px">
    <Card padding="lg" title="Sign in" subtitle="Welcome back.">
      <div class="col" style="gap: var(--space-3)">
        <Banner kind="info">First time here? Ask your admin for an enrolment token.</Banner>
        <FormField label="Email">
          <Input value="admin@helm.local" type="email" />
        </FormField>
        <FormField label="Password" hint="Forgot it? Ask an admin to reset.">
          <Input value="" type="password" />
        </FormField>
        <Button>Sign in</Button>
      </div>
    </Card>
  </div>
</section>

<section>
  <h2>Settings card</h2>
  <div style="max-width:480px">
    <Card title="Notifications" subtitle="Per-user; persisted in your profile.">
      <div class="col" style="gap: var(--space-3)">
        <div class="settings-row">
          <div>
            <strong>Email on critical alerts</strong>
            <p class="muted">Sent immediately when any device enters the critical state.</p>
          </div>
          <Checkbox checked label="" />
        </div>
        <div class="settings-row">
          <div>
            <strong>Weekly digest</strong>
            <p class="muted">Summary every Monday at 09:00 in your timezone.</p>
          </div>
          <Checkbox label="" />
        </div>
        <div class="settings-row">
          <div>
            <strong>Theme</strong>
            <p class="muted">Match the OS or pick a fixed appearance.</p>
          </div>
          <ThemeSwitch />
        </div>
      </div>
    </Card>
  </div>
</section>

<section>
  <h2>Entity header</h2>
  <Card padding="md">
    <div class="entity-header">
      <Avatar name="pi-042" size="lg" />
      <div class="entity-text">
        <div class="entity-title-row">
          <h3 class="mono">pi-042</h3>
          <StatusDot status="degraded" label />
        </div>
        <div class="entity-meta">
          <Badge tone="brand">env:prod</Badge>
          <Badge tone="brand">region:eu-west</Badge>
          <Badge tone="neutral" mono>v0.4.2</Badge>
        </div>
      </div>
      <div class="entity-actions">
        <Button variant="secondary" size="sm">Diagnostics</Button>
        <Button variant="destructive" size="sm">Reboot</Button>
      </div>
    </div>
  </Card>
</section>

<section>
  <h2>Bulk action footer</h2>
  <p class="muted">
    Floating bar that appears when one or more rows are selected. Anchored bottom; on top of the
    page.
  </p>
  <div class="bulk-demo">
    <div class="bulk-bar">
      <span class="bulk-count">
        <strong>3</strong> devices selected
      </span>
      <div class="bulk-actions">
        <Button variant="secondary" size="sm">Clear</Button>
        <Button variant="secondary" size="sm">Update agent</Button>
        <Button variant="destructive" size="sm">Reboot</Button>
      </div>
    </div>
  </div>
</section>

<section>
  <h2>Status legend</h2>
  <p class="muted">
    Compact row used in KPI summary or table footers. Co-encodes status with dot + label + count.
  </p>
  <Card padding="sm">
    <div class="row" style="gap: var(--space-4)">
      <span class="legend"><StatusDot status="online" /><span>982 online</span></span>
      <span class="legend"><StatusDot status="degraded" /><span>12 degraded</span></span>
      <span class="legend"><StatusDot status="critical" /><span>3 critical</span></span>
      <span class="legend"><StatusDot status="offline" /><span>5 offline</span></span>
    </div>
  </Card>
</section>

<section>
  <h2>Confirm + ProgressBar (rollout)</h2>
  <Card title="Agent v0.4.3 → v0.5.0" subtitle="In progress · started 12 min ago">
    <div class="col" style="gap: var(--space-3)">
      <ProgressBar value={62} label="Devices updated" tone="brand" />
      <div
        class="row"
        style="gap: var(--space-4); font-size: var(--text-xs); color: var(--color-text-secondary)"
      >
        <span><StatusDot status="online" /> 621 done</span>
        <span><StatusDot status="degraded" /> 12 retrying</span>
        <span><StatusDot status="critical" /> 1 failed</span>
        <span><StatusDot status="offline" /> 366 pending</span>
      </div>
    </div>
  </Card>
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
  /* PageHeader owns the top H1; section h2s and inline labels match the
     stamp/lbl style used by the device-detail and fleet pages. */
  section {
    margin: var(--s-6) 0 var(--s-7);
  }
  h2 {
    font-family: var(--f-mono);
    font-size: var(--t-2xs);
    margin: 0 0 var(--s-4);
    color: var(--fg-3);
    text-transform: uppercase;
    letter-spacing: var(--tr-wider);
    font-weight: var(--weight-medium);
  }

  /* New cartography section helpers. */
  .cart-row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--s-6);
    margin: var(--s-6) 0 var(--s-7);
  }
  @media (max-width: 720px) {
    .cart-row {
      grid-template-columns: 1fr;
    }
  }
  .cart-pair {
    display: flex;
    flex-direction: column;
    gap: var(--s-3);
  }

  .cm-demo {
    padding: var(--s-5);
    border: 1px solid var(--line);
    max-width: 480px;
    margin-top: var(--s-3);
  }
  .cm-body {
    padding: var(--s-5);
    color: var(--fg-1);
    font-size: var(--t-sm);
  }

  .vital-band {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    border: 1px solid var(--line);
    margin-top: var(--s-3);
  }
  @media (max-width: 720px) {
    .vital-band {
      grid-template-columns: repeat(2, 1fr);
    }
  }

  .sev-band {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    border: 1px solid var(--line);
    margin-top: var(--s-3);
  }
  @media (max-width: 720px) {
    .sev-band {
      grid-template-columns: 1fr;
    }
  }

  .bigm-band {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    border: 1px solid var(--line);
    margin-top: var(--s-3);
  }
  @media (max-width: 720px) {
    .bigm-band {
      grid-template-columns: 1fr;
    }
  }

  .stat-band {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    border: 1px solid var(--line);
    margin-top: var(--s-3);
  }
  @media (max-width: 720px) {
    .stat-band {
      grid-template-columns: repeat(2, 1fr);
    }
  }
  .row {
    display: flex;
    gap: var(--space-2);
    flex-wrap: wrap;
    align-items: center;
    margin-bottom: var(--space-2);
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: var(--space-3);
  }
  /* Patterns section divider — separates primitives from compositions. */
  .patterns-header {
    margin-top: var(--space-12);
    padding-top: var(--space-6);
    border-top: var(--border-width) solid var(--color-border-default);
    font-size: var(--text-2xl);
  }
  .muted {
    color: var(--color-text-tertiary);
    font-size: var(--text-sm);
    margin: 0 0 var(--space-2);
  }

  .settings-row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-4);
    padding-bottom: var(--space-3);
    border-bottom: var(--border-width) solid var(--color-border-default);
  }
  .settings-row:last-child {
    padding-bottom: 0;
    border-bottom: none;
  }
  .settings-row strong {
    display: block;
    color: var(--color-text-primary);
    font-size: var(--text-sm);
    margin-bottom: 2px;
  }
  .settings-row .muted {
    margin: 0;
    font-size: var(--text-xs);
    color: var(--color-text-tertiary);
  }

  .entity-header {
    display: flex;
    align-items: center;
    gap: var(--space-4);
  }
  .entity-text {
    flex: 1;
    min-width: 0;
  }
  .entity-title-row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin-bottom: var(--space-1);
  }
  .entity-title-row h3 {
    margin: 0;
    font-size: var(--text-lg);
    font-weight: var(--weight-semibold);
  }
  .entity-meta {
    display: flex;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .entity-actions {
    display: flex;
    gap: var(--space-2);
    flex-shrink: 0;
  }

  .bulk-demo {
    position: relative;
    height: 96px;
    background: var(--color-bg-subtle);
    border-radius: var(--radius-lg);
    border: var(--border-width) dashed var(--color-border-default);
    overflow: hidden;
  }
  .bulk-bar {
    position: absolute;
    bottom: var(--space-3);
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-2) var(--space-4);
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-full);
    box-shadow: var(--shadow-md);
  }
  .bulk-count {
    font-size: var(--text-sm);
    color: var(--color-text-secondary);
  }
  .bulk-count strong {
    color: var(--color-text-primary);
    font-variant-numeric: tabular-nums;
  }
  .bulk-actions {
    display: flex;
    gap: var(--space-2);
  }

  .legend {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-sm);
    color: var(--color-text-primary);
    font-variant-numeric: tabular-nums;
  }
</style>
