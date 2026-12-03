import { test, expect } from '@playwright/test';
import { firstDeviceRow, login } from './helpers';

test('non-destructive command flows through ConfirmDialog and toasts success', async ({ page }) => {
  await login(page);

  const row = await firstDeviceRow(page);
  test.skip(!row, 'no devices in the fleet — run helmctl fake-fleet first');

  await row!.click();
  await page.getByRole('button', { name: /^COMMANDS/ }).click();
  await page.getByRole('button', { name: /^Clear \/tmp/ }).click();

  const dialog = page.getByRole('dialog');
  await expect(dialog).toBeVisible();
  await expect(dialog).toContainText('Clear /tmp');

  // Non-destructive: confirm is enabled without typing the hostname.
  await dialog.getByRole('button', { name: 'Clear /tmp', exact: true }).click();

  await expect(page.getByText(/Clear \/tmp queued/i)).toBeVisible();
});

test('destructive command requires typing the hostname to enable confirm', async ({ page }) => {
  await login(page);

  const row = await firstDeviceRow(page);
  test.skip(!row, 'no devices in the fleet — run helmctl fake-fleet first');

  // Capture the hostname from the row BEFORE clicking through.
  const hostname = (await row!.locator('.host-name').innerText()).trim();

  await row!.click();
  await page.getByRole('button', { name: /^COMMANDS/ }).click();
  await page.getByRole('button', { name: /^Reboot/ }).click();

  const dialog = page.getByRole('dialog');
  await expect(dialog).toBeVisible();

  const confirm = dialog.getByRole('button', { name: 'Reboot', exact: true });
  await expect(confirm).toBeDisabled();

  const input = dialog.locator('input').first();
  await input.fill('not-the-hostname');
  await expect(confirm).toBeDisabled();

  await input.fill(hostname);
  await expect(confirm).toBeEnabled();

  // Don't actually reboot — the gating behaviour is what we verify.
});
