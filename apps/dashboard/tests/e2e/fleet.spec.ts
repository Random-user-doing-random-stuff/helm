import { test, expect } from '@playwright/test';
import { devicesGrid, login } from './helpers';

test('fleet page shows vitals and the devices grid or empty state', async ({ page }) => {
  await login(page);

  // Vitals always render — even on an empty fleet (all zeros).
  for (const label of ['ONLINE', 'DEGRADED', 'CRITICAL']) {
    await expect(page.getByText(label, { exact: true }).first()).toBeVisible();
  }

  // Either the grid (with fake-fleet running) or the empty state.
  await expect(devicesGrid(page).or(page.getByText('No devices yet'))).toBeVisible();
});

test('status pills switch the active filter', async ({ page }) => {
  await login(page);

  const pills = page.getByRole('group', { name: 'Filter nodes by status' });
  const all = pills.getByRole('button', { name: /^ALL/ });
  const ok = pills.getByRole('button', { name: /^OK/ });

  await expect(all).toHaveAttribute('aria-pressed', 'true');
  await ok.click();
  await expect(ok).toHaveAttribute('aria-pressed', 'true');
  await expect(all).toHaveAttribute('aria-pressed', 'false');
  await all.click();
  await expect(all).toHaveAttribute('aria-pressed', 'true');
});

test('search input is wired and updates the filter', async ({ page }) => {
  await login(page);
  const search = page.getByPlaceholder(/filter hostname/);
  await expect(search).toBeVisible();
  await search.fill('definitely-not-a-real-host-xyz');
  // Nothing matches: either the no-match state or the empty-fleet state.
  await expect(page.getByText(/NO MATCH|No devices yet/)).toBeVisible();
});
