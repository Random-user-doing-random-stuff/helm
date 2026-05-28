// See https://kit.svelte.dev/docs/types#app
declare global {
  namespace App {
    // interface Error {}
    // interface Locals {}
    // interface PageData {}
    // interface Platform {}
  }

  /**
   * Compile-time substituted via Vite `define` in vite.config.ts. Sourced
   * from package.json#version so the rail footer stamp tracks releases.
   */
  const __APP_VERSION__: string;
}

export {};
