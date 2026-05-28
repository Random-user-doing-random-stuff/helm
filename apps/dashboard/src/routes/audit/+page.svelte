<script lang="ts">
  import { onMount } from 'svelte';
  import { helm, type AuditEntry } from '$lib/api/client';
  import Divider from '$lib/components/Divider.svelte';
  import Vital from '$lib/components/Vital.svelte';
  import Skeleton from '$lib/components/Skeleton.svelte';
  import Button from '$lib/components/Button.svelte';
  import EmptyState from '$lib/components/EmptyState.svelte';
  import Icon from '$lib/components/Icon.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import SearchInput from '$lib/components/SearchInput.svelte';
  import { ScrollText, Download } from '@lucide/svelte';

  let entries = $state<AuditEntry[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let query = $state('');

  type Tab = 'all' | 'mut' | 'auth';
  let tab = $state<Tab>('all');

  onMount(async () => {
    try {
      entries = await helm.listAudit();
    } catch (e) {
      error = (e as Error).message;
    } finally {
      loading = false;
    }
  });

  // Derive a cartography "verb" from the server's `action` string. Verbs
  // are 3–4 char mono codes — EXEC / AUTH / MUT / VIEW / ALERT — that
  // pick a colour and a tab membership.
  type Verb = 'EXEC' | 'AUTH' | 'DISP' | 'ROT' | 'MUT' | 'ALERT' | 'VIEW';
  function verbOf(action: string): Verb {
    const a = action.toLowerCase();
    if (a.startsWith('login') || a.startsWith('logout') || a.includes('auth') || a.includes('totp')) return 'AUTH';
    if (a.startsWith('command_issued') || a.startsWith('exec')) return 'DISP';
    if (a.startsWith('command_acked') || a.startsWith('command_failed')) return 'EXEC';
    if (a.startsWith('cert_') || a.includes('rotate')) return 'ROT';
    if (a.startsWith('alert_')) return 'ALERT';
    if (a.startsWith('create') || a.startsWith('update') || a.startsWith('delete') || a.includes('enable') || a.includes('disable')) return 'MUT';
    return 'VIEW';
  }
  function verbColor(v: Verb): string {
    return v === 'EXEC' || v === 'DISP' ? 'var(--accent)'
      :  v === 'AUTH' || v === 'ROT'    ? 'var(--info)'
      :  v === 'MUT'                    ? 'var(--warn)'
      :  v === 'ALERT'                  ? 'var(--crit)'
      :                                    'var(--fg-3)';
  }

  // Counts for the vitals row.
  const stats = $derived.by(() => {
    const distinct = new Set(entries.map((e) => e.actor_user_id ?? 'system')).size;
    let mutating = 0;
    let alerts = 0;
    for (const e of entries) {
      const v = verbOf(e.action);
      if (v === 'EXEC' || v === 'MUT' || v === 'DISP') mutating++;
      if (v === 'ALERT') alerts++;
    }
    return { distinct, mutating, alerts };
  });

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return entries.filter((e) => {
      const v = verbOf(e.action);
      if (tab === 'mut' && !(v === 'EXEC' || v === 'MUT' || v === 'DISP')) return false;
      if (tab === 'auth' && v !== 'AUTH') return false;
      if (q) {
        const hay = `${e.action} ${e.target_type ?? ''} ${e.target_id ?? ''} ${e.actor_user_id ?? ''}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
  });

  function fmtTime(iso: string): string {
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return '—';
    const pad = (n: number) => String(n).padStart(2, '0');
    return `${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())}:${pad(d.getUTCSeconds())}Z`;
  }

  function targetCell(e: AuditEntry): string {
    if (!e.target_type) return '—';
    if (!e.target_id) return e.target_type;
    return `${e.target_type}/${e.target_id.slice(0, 8)}`;
  }

  /**
   * Render the audit payload as a single terse value — the most
   * informative field for that action. Matches the design's compact
   * audit log (e.g. `restart_service` not `kind=restart_service ·
   * command_id=… · bulk=true`). Surfaces:
   *   - command_* actions → the kind ("reboot")
   *   - alert_*           → the rule_id slice
   *   - login/logout/auth → the actor email (already in `actor_user_id`,
   *     fall back to the action name itself)
   *   - mutating CRUD     → the target_type ("alert_rule")
   * The full payload remains available on row expand (TODO once row
   * expand lands; for now opCell is the only summary). */
  function opCell(e: AuditEntry): string {
    const p = (e.payload ?? {}) as Record<string, unknown>;
    if (typeof p.kind === 'string') return p.kind;
    if (typeof p.rule_id === 'string') return (p.rule_id as string).slice(0, 8);
    if (typeof p.alert_id === 'string') return (p.alert_id as string).slice(0, 8);
    if (typeof p.email === 'string') return p.email as string;
    if (typeof p.hostname === 'string') return p.hostname as string;
    // Generic fallback: first scalar value, truncated.
    for (const v of Object.values(p)) {
      if (typeof v === 'string' || typeof v === 'number') {
        const s = String(v);
        return s.length > 28 ? s.slice(0, 26) + '…' : s;
      }
    }
    return '';
  }
</script>

<!-- ── [03.A] Vitals ─────────────────────────────────────────────── -->
<Divider stamp="[03.A]" label="APPEND-ONLY · LAST 24H" />
<div class="vitals stagger">
  <Vital label="ENTRIES"  value={entries.length} sub="last 24h"  tone="ok"   index="01" />
  <Vital label="DISTINCT" value={stats.distinct} sub="actors"    tone="ok"   index="02" />
  <Vital label="MUTATING" value={stats.mutating} sub="EXEC/MUT"  tone={stats.mutating ? 'warn' : 'ok'} index="03" />
  <Vital label="ALERTS"   value={stats.alerts}   sub="raised"    tone={stats.alerts ? 'crit' : 'ok'}  index="04" />
</div>

<!-- ── Toolbar ─────────────────────────────────────────────────── -->
<div class="toolbar">
  <SearchInput bind:value={query} placeholder="filter actor / target / action" width="320px" />
  <Segmented
    bind:value={tab as string}
    ariaLabel="Audit category filter"
    options={[
      { value: 'all',  label: 'ALL' },
      { value: 'mut',  label: 'ACTIONS' },
      { value: 'auth', label: 'AUTH' }
    ]}
  />
  <span class="grow"></span>
  <Button variant="secondary" size="sm">
    <Icon icon={Download} size="sm" />&nbsp;Export CSV
  </Button>
</div>

<!-- ── Log table ──────────────────────────────────────────────────── -->
{#if loading}
  <div class="frame">
    <div class="thead">
      <span class="th">Time</span>
      <span class="th">Actor</span>
      <span class="th">Verb</span>
      <span class="th">Target</span>
      <span class="th">Operation</span>
      <span class="th th-r">Result</span>
    </div>
    {#each Array(8) as _, i (i)}
      <div class="row">
        <Skeleton width="80px" />
        <Skeleton width="100px" />
        <Skeleton width="50px" />
        <Skeleton width="100px" />
        <Skeleton width="180px" />
        <Skeleton width="40px" />
      </div>
    {/each}
  </div>
{:else if error}
  <div class="error-banner">
    <span class="stamp" style="color: var(--crit);">[ERR]</span>
    <span>{error}</span>
  </div>
{:else if filtered.length === 0}
  <EmptyState
    icon={ScrollText}
    title={entries.length === 0 ? 'Audit log is empty' : 'No entries match'}
    description={entries.length === 0
      ? 'Actions like login, device enrol, command issue all land here.'
      : 'Loosen the filter or pick a different tab.'}
  />
{:else}
  <div class="frame">
    <div class="thead">
      <span class="th">Time</span>
      <span class="th">Actor</span>
      <span class="th">Verb</span>
      <span class="th">Target</span>
      <span class="th">Operation</span>
      <span class="th th-r">Result</span>
    </div>
    {#each filtered as e, i (e.id)}
      {@const v = verbOf(e.action)}
      {@const isLast = i === filtered.length - 1}
      <div class="row mono" data-last={isLast}>
        <span class="td-time">{fmtTime(e.created_at)}</span>
        <span class="td-actor">{e.actor_user_id?.slice(0, 8) ?? 'system'}</span>
        <span class="td-verb" style:color={verbColor(v)}>{v}</span>
        <span class="td-target">{targetCell(e)}</span>
        <span class="td-op">{opCell(e)}</span>
        <span class="td-r">ok</span>
      </div>
    {/each}
  </div>
{/if}

<style>
  .vitals {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    margin: var(--s-5) 0 var(--s-7);
    border: 1px solid var(--line);
  }

  .toolbar {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    margin: var(--s-5) 0;
    flex-wrap: wrap;
  }
  .grow { flex: 1; }

  /* .seg + .search moved to <Segmented> + <SearchInput> DS components. */

  /* ── Log frame ─────────────────────────────────────────────── */
  .frame {
    border: 1px solid var(--line);
    font-family: var(--f-mono);
    font-size: 12px;
  }
  .thead {
    display: grid;
    grid-template-columns: 92px 1fr 92px 1fr 1fr 90px;
    padding: var(--s-4) var(--s-6);
    gap: var(--s-5);
    background: var(--bg-1);
    border-bottom: 1px solid var(--line);
  }
  .th {
    font-family: var(--f-mono);
    font-size: 10px;
    color: var(--fg-3);
    text-transform: uppercase;
    letter-spacing: var(--tr-wider);
  }
  .th-r { text-align: right; }

  .row {
    display: grid;
    grid-template-columns: 92px 1fr 92px 1fr 1fr 90px;
    padding: var(--s-3) var(--s-6);
    gap: var(--s-5);
    align-items: center;
    border-bottom: 1px solid var(--line);
  }
  .row[data-last='true'] { border-bottom: none; }
  .td-time   { color: var(--fg-3); }
  .td-actor  { color: var(--fg-1); }
  .td-verb   { font-weight: var(--weight-medium); letter-spacing: var(--tr-wide); }
  .td-target { color: var(--fg); }
  .td-op     { color: var(--fg-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .td-r      { text-align: right; color: var(--ok); }

  .error-banner {
    padding: var(--s-6);
    border: 1px solid var(--crit);
    color: var(--fg);
    display: flex;
    align-items: center;
    gap: var(--s-5);
  }
</style>
