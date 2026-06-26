import { test, expect, type Page } from '@playwright/test';

async function login(page: Page) {
  await page.goto('/login');
  await page.getByLabel('Email').fill('admin@helm.local');
  await page.getByLabel('Password', { exact: false }).fill('admin');
  await page.getByRole('button', { name: /CONTINUE/i }).click();
  await expect(page).toHaveURL('/');
}

test('device detail renders tabs and command actions, gated by fake fleet', async ({ page }) => {
  await login(page);

  // Try to click into the first device. If the fleet is empty, skip — this
  // test only has signal when there is at least one device. The integration
  // tests cover the storage layer, and fleet.spec covers the empty state.
  const firstRow = page.locator('.tr[role="row"]').first();
  if (!(await firstRow.isVisible().catch(() => false))) {
    test.skip(true, 'no devices in the fleet — run helmctl fake-fleet first');
  }

  await firstRow.click();
  await expect(page).toHaveURL(/\/devices\/[0-9a-f-]+/);

  // Device detail tabs are plain buttons (OVERVIEW / COMMANDS / INFO), not
  // ARIA tabs. The telemetry tab is "OVERVIEW", not "Metrics".
  await expect(page.getByRole('button', { name: /OVERVIEW/i })).toBeVisible();
  await expect(page.getByRole('button', { name: /COMMANDS/i })).toBeVisible();
  await expect(page.getByRole('button', { name: /INFO/i })).toBeVisible();

  // Switch to Commands tab and confirm the quick-action buttons are there.
  // Scope to the quick-actions grid — the command HISTORY below can contain
  // rows like "reboot succeeded …" whose names also match /Reboot/.
  await page.getByRole('button', { name: /COMMANDS/i }).click();
  const actions = page.locator('.actions-grid');
  await expect(actions.getByRole('button', { name: 'Clear /tmp' })).toBeVisible();
  await expect(actions.getByRole('button', { name: 'Reboot' })).toBeVisible();
});
