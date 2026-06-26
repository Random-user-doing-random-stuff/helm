import { test, expect, type Page } from '@playwright/test';

async function login(page: Page) {
  await page.goto('/login');
  await page.getByLabel('Email').fill('admin@helm.local');
  await page.getByLabel('Password', { exact: false }).fill('admin');
  await page.getByRole('button', { name: /CONTINUE/i }).click();
  await expect(page).toHaveURL('/');
}

test('non-destructive command flows through ConfirmDialog and toasts success', async ({ page }) => {
  await login(page);

  // Same guard as device-detail.spec — needs at least one device.
  const firstRow = page.locator('.tr[role="row"]').first();
  if (!(await firstRow.isVisible().catch(() => false))) {
    test.skip(true, 'no devices in the fleet — run helmctl fake-fleet first');
  }

  await firstRow.click();
  await page.getByRole('button', { name: /COMMANDS/i }).click();
  // Scope to the quick-actions grid; the history list below can match too.
  await page.locator('.actions-grid').getByRole('button', { name: 'Clear /tmp' }).click();

  // ConfirmDialog opens.
  const dialog = page.getByRole('dialog');
  await expect(dialog).toBeVisible();
  await expect(dialog).toContainText('Clear /tmp');

  // Non-destructive: confirm is enabled without typing the hostname.
  await dialog.getByRole('button', { name: /Clear \/tmp/ }).click();

  // Success toast lands.
  await expect(page.getByText(/Clear \/tmp queued/i)).toBeVisible();
});

test('destructive command requires typing the hostname to enable confirm', async ({ page }) => {
  await login(page);

  const firstRow = page.locator('.tr[role="row"]').first();
  if (!(await firstRow.isVisible().catch(() => false))) {
    test.skip(true, 'no devices in the fleet — run helmctl fake-fleet first');
  }

  // Capture the hostname from the row's mono cell BEFORE clicking through.
  const hostname = (await firstRow.locator('.host-name').first().innerText()).trim();

  await firstRow.click();
  await page.getByRole('button', { name: /COMMANDS/i }).click();
  // Scope to the quick-actions grid; a "reboot …" history row also matches.
  await page.locator('.actions-grid').getByRole('button', { name: 'Reboot' }).click();

  const dialog = page.getByRole('dialog');
  await expect(dialog).toBeVisible();

  // Confirm button starts disabled — typeToConfirm gates it.
  const confirm = dialog.getByRole('button', { name: 'Reboot' });
  await expect(confirm).toBeDisabled();

  // Typing the wrong thing keeps it disabled.
  const input = dialog.locator('input').first();
  await input.fill('not-the-hostname');
  await expect(confirm).toBeDisabled();

  // Typing the hostname enables it.
  await input.fill(hostname);
  await expect(confirm).toBeEnabled();

  // We don't actually click confirm — we're not going to reboot a device
  // from an e2e test. The gating behaviour is what we want to verify.
});
