import { test, expect } from '@playwright/test';
import { firstDeviceRow, login } from './helpers';

test('device detail renders tabs and command actions, gated by fake fleet', async ({ page }) => {
  await login(page);

  // Only has signal when there is at least one device; fleet.spec covers
  // the empty state.
  const row = await firstDeviceRow(page);
  test.skip(!row, 'no devices in the fleet — run helmctl fake-fleet first');

  await row!.click();
  await expect(page).toHaveURL(/\/devices\/[0-9a-f-]+/);

  await expect(page.getByRole('button', { name: 'OVERVIEW' })).toBeVisible();
  await expect(page.getByRole('button', { name: /^COMMANDS/ })).toBeVisible();
  await expect(page.getByRole('button', { name: 'INFO' })).toBeVisible();

  await page.getByRole('button', { name: /^COMMANDS/ }).click();
  await expect(page.getByRole('button', { name: /^Clear \/tmp/ })).toBeVisible();
  await expect(page.getByRole('button', { name: /^Reboot/ })).toBeVisible();
});
