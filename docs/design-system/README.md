# Helm DS — Design System

The Helm dashboard ships with a small but disciplined design system. Everything below lives in `apps/dashboard/src/lib/`.

## Principles

1. **Density first.** Operators monitor hundreds of devices. Dense, scannable layouts beat polished cards with whitespace.
2. **Status is sacred.** Color, icon, and label always co-encode device state. Never color alone.
3. **Calm by default; alarm when warranted.** The UI is mostly neutral grey/blue. Red/amber are reserved for real anomalies.
4. **No hardcoded values.** All colors, spacing, typography, motion go through tokens. The lint catches hex literals in `.svelte` files.

## Tokens

CSS custom properties under `src/lib/tokens/`. Imported all together via `index.css`.

### `colors.css`

- **Neutrals** — `--color-bg-{base,surface,subtle,muted}`, `--color-border-{default,strong}`, `--color-text-{primary,secondary,tertiary,inverse}`.
- **Brand** — `--color-brand-{50,500,600,700}` (Helm Blue).
- **Semantic status** — `--color-status-{online,degraded,critical,offline,unknown}` and matching `*-bg`.
- **Data viz** — `--color-viz-{1..6}` for categorical series.
- **Metric thresholds** — `--color-metric-{ok,warn,crit}` used by `MetricGauge`.
- **Dark mode** — `[data-theme='dark']` overrides; `[data-theme='system']` + `prefers-color-scheme: dark` overrides automatically. Toggle via `ThemeSwitch`.

### `typography.css`

- `--font-sans` (Inter) for prose; `--font-mono` (JetBrains Mono) for hostnames, UUIDs, IPs, hashes, exit codes.
- Modular scale: `--text-{2xs,xs,sm,base,md,lg,xl,2xl}` paired with `--leading-*`.
- Weights: `--weight-{regular,medium,semibold}`.

### `spacing.css`

- 4-px grid: `--space-{0,1,2,3,4,5,6,8,10,12,16}`.
- Radii: `--radius-{sm,md,lg,full}`.
- Shadows: `--shadow-{xs,sm,md,lg}`.
- Motion: `--duration-{instant,fast,base,slow,tick}` + `--ease-{out,in-out,spring}`. All collapse to 0 under `prefers-reduced-motion`.
- Z-index ladder: `--z-{base,sticky,dropdown,overlay,modal,popover,toast,tooltip}`.

### `layout.css`

- Icon sizes: `--icon-{xs,sm,md,lg,xl}`.
- Breakpoints: `--bp-{sm,md,lg,xl,2xl}`.
- Density: `--row-height` etc. `[data-density='compact']` on `<body>` flips them.

## Primitives

All in `src/lib/components/`. Each exports a single Svelte 5 component.

| Component        | Use                                                                                                                                      |
| ---------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `Button`         | Actions. Variants: `primary`, `secondary`, `ghost`, `destructive`, `link`. Sizes `sm/md/lg`.                                             |
| `IconButton`     | Icon-only actions. Variants: `ghost`, `subtle`, `danger`. Always carries `label` (a11y).                                                 |
| `Badge`          | Status/metadata chips. Tones `neutral/brand/success/warn/danger/info`, variants `solid/subtle/outline`. `mono` flag for hashes/versions. |
| `StatusDot`      | Device state indicator. Auto-pulses on `critical`. Optional `label`.                                                                     |
| `MetricGauge`    | Horizontal usage bar with threshold colors. `kind` drives the unit + thresholds.                                                         |
| `Icon`           | Wraps `@lucide/svelte` icons; standardizes size to the icon scale token.                                                                 |
| `Input`          | Text/email/password/search/etc. Supports `leading`/`trailing` snippets, `invalid` state, `mono`.                                         |
| `Select`         | Native `<select>` styled to match `Input`.                                                                                               |
| `Checkbox`       | Native, accent color from brand.                                                                                                         |
| `Card`           | Section container with optional `title`/`subtitle`/`actions`/`padding`.                                                                  |
| `Modal`          | Centered dialog. ESC + backdrop click close. Has `title`/`body`/`footer` slots.                                                          |
| `Drawer`         | Side panel (right/bottom). Same close semantics as `Modal`.                                                                              |
| `Tabs`           | Accessible tablist with arrow-key navigation.                                                                                            |
| `Tooltip`        | Hover/focus reveal; auto-positions top/bottom/left/right.                                                                                |
| `Spinner`        | Loading indicator. Sizes `sm/md/lg`.                                                                                                     |
| `EmptyState`     | Centered "nothing here" message with optional icon + actions.                                                                            |
| `Kbd`            | Renders keyboard chord, e.g. `<Kbd keys={['Cmd','K']} />`.                                                                               |
| `Chart`          | uPlot wrapper for time-series. Auto-resizes; built-in `pct/temp/bytes/count/rate` units.                                                 |
| `Sparkline`      | Tiny inline SVG trend line; no deps.                                                                                                     |
| `KpiCard`        | Single big number with label + icon + tone. Clickable.                                                                                   |
| `ThemeSwitch`    | Segmented control for `light` / `dark` / `system`.                                                                                       |
| `ToastContainer` | Mount once at app root; consumes `toast` store.                                                                                          |
| `ConfirmDialog`  | Modal preset for destructive confirmations. Optional `typeToConfirm` gate.                                                               |
| `FilterBar`      | Search input + select chips + Clear. Used by list pages.                                                                                 |
| `Avatar`         | Circular user image / deterministic initials with hash-derived tone.                                                                     |
| `ProgressBar`    | Determinate or indeterminate progress (rollouts, uploads).                                                                               |
| `Banner`         | Inline page-level alert. Distinct from `Toast` (transient) and `Modal` (blocking).                                                       |
| `Stepper`        | Multi-step flow indicator (TOTP enrollment, install wizard).                                                                             |
| `FileUpload`     | Drag-and-drop or click-to-select. Returns picked `File[]`.                                                                               |
| `TimeRange`      | Preset chips (5m → 30d) + custom from/to picker.                                                                                         |
| `MultiSelect`    | Chip-style multi-value picker with filter.                                                                                               |
| `Combobox`       | Single-value search-and-select. Keyboard navigable.                                                                                      |
| `DataTable`      | Sortable columns + pagination. Cell content via snippet.                                                                                 |
| `Form`           | Submit + validation harness. Pair with `FormField` for layout.                                                                           |
| `FormField`      | Label + control + helper/error wrapper. Use inside `<Form>`.                                                                             |

## Stores

- `auth.svelte.ts` — JWT in localStorage; `auth.isAuthenticated`, `auth.setToken`.
- `live.svelte.ts` — WebSocket subscription; exposes `live.metrics`, `live.statuses`, `live.alerts`, `live.connected`.
- `theme.svelte.ts` — Persisted theme preference; applies `data-theme` on `<html>`.
- `toast.svelte.ts` — Queue with `toast.info/success/warn/error/critical`.

## Patterns

- **Fleet overview** (`/`): KPI cards, FilterBar, dense device table with click-through. KPI cards double as status filters.
- **Device detail** (`/devices/[id]`): Tabs for Metrics / Commands / Info. Charts auto-refresh on window change. Destructive commands require typing the hostname.
- **Alerts** (`/alerts`): Read-only list, severity & state via Badge.
- **Audit** (`/audit`): Append-only entries.
- **Settings** (`/settings`): Theme + density + sign-out.

## Voice

| Context            | Tone                                                                |
| ------------------ | ------------------------------------------------------------------- |
| Errors to the user | Factual, with the actual cause. "Cannot reach device. Error E4012." |
| Confirmation copy  | Direct. "This will reboot 12 production devices."                   |
| Empty states       | Helpful, with a next step.                                          |
| Toasts             | Past tense for done, present for queued. "Reboot queued."           |

## What's deliberately missing

- Form-level validation library — we don't have multi-field forms yet.
- Date/time pickers — agent windows are picked from a `Select` of presets.
- Color picker, file upload, rich-text — out of scope.
- A11y testing harness — to be added when we wire Playwright.
