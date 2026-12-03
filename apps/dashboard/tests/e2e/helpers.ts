import { expect, type Locator, type Page } from '@playwright/test';

/** Sign in with the admin seeded by `helmctl bootstrap`. */
export async function login(page: Page) {
  await page.goto('/login');
  await page.getByLabel('Email').fill('admin@helm.local');
  await page.getByLabel('Password').fill('admin');
  await page.getByRole('button', { name: /continue/i }).click();
  await expect(page).toHaveURL('/');
}

/** The fleet devices grid (ARIA grid, not a <table>). */
export function devicesGrid(page: Page): Locator {
  return page.getByRole('grid', { name: 'Devices' });
}

/**
 * Wait for the fleet to finish loading and return the first device row,
 * or null when the fleet is empty.
 */
export async function firstDeviceRow(page: Page): Promise<Locator | null> {
  const grid = devicesGrid(page);
  await expect(grid.or(page.getByText('No devices yet'))).toBeVisible();
  if (!(await grid.isVisible())) return null;
  // Row 1 is the header row.
  return grid.getByRole('row').nth(1);
}
