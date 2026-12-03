import { test, expect } from '@playwright/test';
import { login } from './helpers';

test('login redirects to fleet and renders the shell', async ({ page }) => {
  await login(page);

  await expect(page.getByRole('heading', { name: 'Fleet' })).toBeVisible();
  await expect(page.getByRole('link', { name: 'Alerts' }).first()).toBeVisible();
});

test('bad credentials surface the server error', async ({ page }) => {
  await page.goto('/login');
  await page.getByLabel('Email').fill('admin@helm.local');
  await page.getByLabel('Password').fill('wrong-password');
  await page.getByRole('button', { name: /continue/i }).click();

  // The login route surfaces the error message from the server.
  await expect(page.locator('p.error')).toBeVisible();
  await expect(page).toHaveURL(/\/login$/);
});
