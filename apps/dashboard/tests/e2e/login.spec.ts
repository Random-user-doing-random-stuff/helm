import { test, expect } from '@playwright/test';

test('login redirects to fleet and renders the sidebar', async ({ page }) => {
  await page.goto('/login');
  await page.getByLabel('Email').fill('admin@helm.local');
  await page.getByLabel('Password', { exact: false }).fill('admin');
  await page.getByRole('button', { name: /CONTINUE/i }).click();

  await expect(page).toHaveURL('/');
  await expect(page.getByRole('heading', { name: 'Fleet' })).toBeVisible();
  await expect(page.getByRole('link', { name: /Alerts/ })).toBeVisible();
});

test('bad credentials surface the server error', async ({ page }) => {
  await page.goto('/login');
  await page.getByLabel('Email').fill('admin@helm.local');
  await page.getByLabel('Password', { exact: false }).fill('wrong-password');
  await page.getByRole('button', { name: /CONTINUE/i }).click();

  // The login route surfaces the error message from the server.
  await expect(page.locator('p.error, .error').first()).toBeVisible();
  await expect(page).toHaveURL(/\/login$/);
});
