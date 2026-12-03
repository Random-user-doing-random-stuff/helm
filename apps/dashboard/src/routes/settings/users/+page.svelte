<script lang="ts">
  import { onMount } from 'svelte';
  import { helm, type User, type UserRole, type InviteUserInput } from '#lib/api/client';
  import { auth } from '#lib/stores/auth.svelte';
  import { toast } from '#lib/stores/toast.svelte';
  import Button from '#lib/components/Button.svelte';
  import Card from '#lib/components/Card.svelte';
  import Badge from '#lib/components/Badge.svelte';
  import Modal from '#lib/components/Modal.svelte';
  import Form from '#lib/components/Form.svelte';
  import FormField from '#lib/components/FormField.svelte';
  import Input from '#lib/components/Input.svelte';
  import Select from '#lib/components/Select.svelte';
  import ConfirmDialog from '#lib/components/ConfirmDialog.svelte';
  import EmptyState from '#lib/components/EmptyState.svelte';
  import Banner from '#lib/components/Banner.svelte';
  import Skeleton from '#lib/components/Skeleton.svelte';
  import Avatar from '#lib/components/Avatar.svelte';
  import Icon from '#lib/components/Icon.svelte';
  import { UserPlus, KeyRound, ShieldOff, RotateCcw, Users } from '@lucide/svelte';

  let users = $state<User[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);

  // JWT subject is the current user's id; we use it to gate self-mutating
  // actions in the UI (the backend enforces the same guards regardless).
  const currentUserId = $derived(auth.userId);

  const ROLES: { value: UserRole; label: string }[] = [
    { value: 'viewer', label: 'viewer' },
    { value: 'operator', label: 'operator' },
    { value: 'admin', label: 'admin' },
    { value: 'owner', label: 'owner' },
  ];

  // ── Invite modal state ──
  let inviteOpen = $state(false);
  let inviteValues = $state<InviteUserInput>(emptyInvite());

  function emptyInvite(): InviteUserInput {
    return { email: '', full_name: '', role: 'viewer', password: '' };
  }

  // ── Role-change inline state ──
  // Disable the Select while a PATCH is in flight per-user.
  let rolePending = $state<Record<string, boolean>>({});

  // ── Reset password modal state ──
  let pwOpen = $state(false);
  let pwTarget = $state<User | null>(null);
  let pwValue = $state('');

  // ── Deactivate confirm ──
  let deactivateOpen = $state(false);
  let deactivateTarget = $state<User | null>(null);

  async function refresh() {
    loading = true;
    try {
      users = await helm.listUsers();
      error = null;
    } catch (e) {
      error = (e as Error).message;
    } finally {
      loading = false;
    }
  }
  onMount(refresh);

  function validateInvite(v: InviteUserInput) {
    const errs: Partial<Record<keyof InviteUserInput, string>> = {};
    if (!v.email.trim() || !v.email.includes('@')) errs.email = 'Valid email required';
    if (v.password.length < 8) errs.password = 'At least 8 characters';
    return errs;
  }

  async function submitInvite(v: InviteUserInput) {
    try {
      const u = await helm.inviteUser({
        ...v,
        full_name: v.full_name?.trim() ? v.full_name : null,
      });
      toast.success('User invited', u.email);
      inviteOpen = false;
      inviteValues = emptyInvite();
      await refresh();
    } catch (e) {
      toast.error('Invite failed', (e as Error).message);
    }
  }

  async function changeRole(u: User, newRole: UserRole) {
    if (newRole === u.role) return;
    rolePending[u.id] = true;
    try {
      const updated = await helm.setUserRole(u.id, newRole);
      // Update in place to avoid full refetch.
      const i = users.findIndex((x) => x.id === u.id);
      if (i >= 0) users[i] = updated;
      toast.success(`Role updated`, `${u.email} → ${newRole}`);
    } catch (e) {
      toast.error('Role change failed', (e as Error).message);
      // Re-fetch so the Select snaps back to the actual server state.
      await refresh();
    } finally {
      rolePending[u.id] = false;
    }
  }

  function openReset(u: User) {
    pwTarget = u;
    pwValue = '';
    pwOpen = true;
  }
  async function submitReset() {
    if (!pwTarget) return;
    if (pwValue.length < 8) {
      toast.error('Password too short', 'At least 8 characters required');
      return;
    }
    try {
      await helm.resetUserPassword(pwTarget.id, pwValue);
      toast.success('Password reset', pwTarget.email);
      pwOpen = false;
      pwTarget = null;
      pwValue = '';
    } catch (e) {
      toast.error('Reset failed', (e as Error).message);
    }
  }

  function askDeactivate(u: User) {
    deactivateTarget = u;
    deactivateOpen = true;
  }
  async function confirmDeactivate() {
    if (!deactivateTarget) return;
    try {
      await helm.deactivateUser(deactivateTarget.id);
      toast.success('User deactivated', deactivateTarget.email);
      deactivateTarget = null;
      await refresh();
    } catch (e) {
      toast.error('Deactivate failed', (e as Error).message);
    }
  }

  async function reactivate(u: User) {
    try {
      const updated = await helm.reactivateUser(u.id);
      const i = users.findIndex((x) => x.id === u.id);
      if (i >= 0) users[i] = updated;
      toast.success('User reactivated', u.email);
    } catch (e) {
      toast.error('Reactivate failed', (e as Error).message);
    }
  }

  function roleTone(role: UserRole): 'brand' | 'info' | 'neutral' {
    return role === 'owner' || role === 'admin'
      ? 'brand'
      : role === 'operator'
        ? 'info'
        : 'neutral';
  }
</script>

<header class="title-row">
  <div>
    <a href="/settings" class="back">← Settings</a>
    <h1>Users</h1>
    <p class="muted">
      Manage who has access to this tenant. Admins can invite, change roles, reset passwords and
      deactivate accounts. You can't change your own role or deactivate yourself — and the last
      remaining admin can't be demoted.
    </p>
  </div>
  <Button onclick={() => (inviteOpen = true)}>
    <Icon icon={UserPlus} size="sm" /> Invite user
  </Button>
</header>

{#if loading}
  <div class="rows">
    {#each Array(4) as _, i (i)}
      <Card padding="sm"><Skeleton width="60%" /></Card>
    {/each}
  </div>
{:else if error}
  <Banner kind="error" title="Could not load users">{error}</Banner>
{:else if users.length === 0}
  <EmptyState icon={Users} title="No users yet" description="Invite a teammate to get started." />
{:else}
  <div class="rows">
    {#each users as u (u.id)}
      {@const isSelf = u.id === currentUserId}
      {@const isInactive = !!u.deactivated_at}
      <Card padding="sm">
        <div class="row" data-inactive={isInactive}>
          <div class="who">
            <Avatar name={u.full_name || u.email} />
            <div class="who-text">
              <div class="who-line">
                <strong>{u.full_name || u.email}</strong>
                {#if isSelf}<Badge tone="info">you</Badge>{/if}
                {#if isInactive}<Badge tone="neutral">deactivated</Badge>{/if}
                {#if u.totp_enabled}<Badge tone="success">TOTP</Badge>{/if}
                {#if u.locked_until}<Badge tone="warn">locked</Badge>{/if}
              </div>
              {#if u.full_name}
                <div class="email mono">{u.email}</div>
              {/if}
              <div class="meta muted">
                Joined {new Date(u.created_at).toLocaleDateString()}
                {#if u.last_login_at}· Last seen {new Date(
                    u.last_login_at,
                  ).toLocaleString()}{:else}· Never signed in{/if}
              </div>
            </div>
          </div>

          <div class="actions">
            <Badge tone={roleTone(u.role)}>{u.role}</Badge>
            <Select
              value={u.role}
              disabled={isSelf || isInactive || !!rolePending[u.id]}
              options={ROLES}
              onchange={(v) => changeRole(u, v as UserRole)}
            />
            <Button variant="ghost" size="sm" disabled={isInactive} onclick={() => openReset(u)}>
              <Icon icon={KeyRound} size="sm" /> Reset password
            </Button>
            {#if isInactive}
              <Button variant="secondary" size="sm" onclick={() => reactivate(u)}>
                <Icon icon={RotateCcw} size="sm" /> Reactivate
              </Button>
            {:else}
              <Button variant="ghost" size="sm" disabled={isSelf} onclick={() => askDeactivate(u)}>
                <Icon icon={ShieldOff} size="sm" /> Deactivate
              </Button>
            {/if}
          </div>
        </div>
      </Card>
    {/each}
  </div>
{/if}

<!-- Invite modal -->
<Modal bind:open={inviteOpen} title="Invite user" size="md">
  {#snippet body()}
    <Form values={inviteValues} validate={validateInvite} onsubmit={submitInvite}>
      {#snippet body({ errors, submitting })}
        <div class="form-grid">
          <FormField label="Email" required error={errors.email}>
            <Input
              bind:value={inviteValues.email}
              type="email"
              invalid={!!errors.email}
              placeholder="name@example.com"
            />
          </FormField>
          <FormField label="Full name" hint="Optional">
            <Input bind:value={inviteValues.full_name as string} placeholder="Jane Doe" />
          </FormField>
          <FormField label="Role">
            <Select bind:value={inviteValues.role} options={ROLES} />
          </FormField>
          <FormField
            label="Initial password"
            required
            error={errors.password}
            hint="At least 8 characters. The recipient should change it on first login."
          >
            <Input bind:value={inviteValues.password} type="password" invalid={!!errors.password} />
          </FormField>
        </div>
        <footer class="form-footer">
          <Button variant="secondary" onclick={() => (inviteOpen = false)}>Cancel</Button>
          <Button type="submit" loading={submitting}>Invite</Button>
        </footer>
      {/snippet}
    </Form>
  {/snippet}
</Modal>

<!-- Reset password modal -->
<Modal bind:open={pwOpen} title={`Reset password for ${pwTarget?.email ?? ''}`} size="sm">
  {#snippet body()}
    <FormField label="New password" required hint="At least 8 characters.">
      <Input bind:value={pwValue} type="password" />
    </FormField>
    <footer class="form-footer">
      <Button variant="secondary" onclick={() => (pwOpen = false)}>Cancel</Button>
      <Button onclick={submitReset}>Set password</Button>
    </footer>
  {/snippet}
</Modal>

<ConfirmDialog
  bind:open={deactivateOpen}
  title={`Deactivate ${deactivateTarget?.email ?? ''}?`}
  body="The account is soft-deleted: it cannot sign in, but its audit history is preserved. You can reactivate it later."
  destructive
  confirmLabel="Deactivate"
  onconfirm={confirmDeactivate}
/>

<style>
  .title-row {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: var(--space-4);
    margin-bottom: var(--space-6);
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
    max-width: 640px;
  }
  .rows {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-4);
    flex-wrap: wrap;
  }
  .row[data-inactive='true'] {
    opacity: 0.6;
  }
  .who {
    display: flex;
    gap: var(--space-3);
    min-width: 0;
    flex: 1;
    align-items: center;
  }
  .who-text {
    min-width: 0;
  }
  .who-line {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .who-line strong {
    color: var(--color-text-primary);
  }
  .email {
    font-size: var(--text-xs);
    color: var(--color-text-secondary);
    margin-top: 2px;
  }
  .meta {
    font-size: var(--text-xs);
    margin-top: 2px;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .form-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3) var(--space-4);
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
