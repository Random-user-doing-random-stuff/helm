// Pull jest-dom's matcher type augmentation (toBeInTheDocument,
// toHaveAttribute, …) into the svelte-check / tsc program so it sees those
// matchers on vitest's `expect`. The *runtime* registration lives in
// vitest.setup.ts — but that file sits at the project root, outside the
// `src/**` include, so its augmentation never reached the type-checker. Living
// in src/ keeps this declaration in the program.
import '@testing-library/jest-dom/vitest';
