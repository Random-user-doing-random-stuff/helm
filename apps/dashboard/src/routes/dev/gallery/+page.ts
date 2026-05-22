import { error } from '@sveltejs/kit';
import { dev } from '$app/environment';

// Internal-only: gate behind dev mode so the gallery never reaches production.
export function load() {
  if (!dev) throw error(404, 'Not found');
  return {};
}
