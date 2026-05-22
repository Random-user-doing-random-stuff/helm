import { test, expect, type Page } from '@playwright/test';

async function login(page: Page) {
  await page.goto('/login');
  await page.getByLabel('Email').fill('admin@helm.local');
  await page.getByLabel('Password', { exact: false }).fill('admin');
  await page.getByRole('button', { name: 'Sign in' }).click();
  await expect(page).toHaveURL('/');
}

test('device detail renders tabs and command actions, gated by fake fleet', async ({ page }) => {
  await login(page);

  // Try to click into the first device. If the fleet is empty, skip — this
  // test only has signal when there is at least one device. The integration
  // tests cover the storage layer, and fleet.spec covers the empty state.
  const firstRow = page.locator('tbody tr').first();
  if (!(await firstRow.isVisible().catch(() => false))) {
    test.skip(true, 'no devices in the fleet — run helmctl fake-fleet first');
  }

  await firstRow.click();
  await expect(page).toHaveURL(/\/devices\/[0-9a-f-]+/);

  // Device detail tabs.
  await expect(page.getByRole('tab', { name: /Metrics/ })).toBeVisible();
  await expect(page.getByRole('tab', { name: /Commands/ })).toBeVisible();
  await expect(page.getByRole('tab', { name: /Info/ })).toBeVisible();

  // Switch to Commands tab and confirm the action buttons are there.
  await page.getByRole('tab', { name: /Commands/ }).click();
  await expect(page.getByRole('button', { name: 'Clear /tmp' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Reboot' })).toBeVisible();
});
