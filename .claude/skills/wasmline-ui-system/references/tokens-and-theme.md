# Tokens, Dynamic Theme Engine & Typography

## 1. CSS Module Architecture

Maintain a single ordered CSS entry (`web/src/design/app.css`, synced into `design-h5/styles/design-system.css` by `design-h5/sync.py`):

1. `tokens.css` — `@font-face` + `:root` light defaults + `:root[data-tone="dark"]` overrides
2. `base.css` — box-sizing, `font-synthesis: none`, body radial background gradients, scrollbars, `:focus-visible`, inline `code`, rounded `.wl-icon` caps
3. `shell.css` — collapsible glass sidebar, sticky pill topbar, breadcrumbs, theme/locale/download controls, viewport scroll-edge fade veils
4. `layout.css` — page container, headers, 4-layer `.wl-card` / `.wl-panel`, grids, stacks, toolbars
5. `data.css` — KPI cards, shortcut cards, badges, sticky-header sortable paginated tables
6. `buttons.css` — tactile state layer (`::before`), click ripples, 6 button variants, spinner
7. `forms.css` — inputs, steppers, custom checkboxes, switches, check-cards, batch segmented toggle, glass selects, sliders, file dropzone
8. `navigation.css` — collapsible `WlVerticalTabs` rail & sliding indicator
9. `feedback.css` — dialogs, empty/error states, shimmer skeletons, chart containers, countdown toast, floating tooltip
10. `pages.css` — shared workflow blocks, KV grids, palette grid/studio, changelog notes, motion studio stages
11. `responsive.css` — 3 breakpoints (`1120px`, `900px`, `640px`)
12. `motion.css` — View Transition reveals, text ghost/particle layers, configurable `data-*-motion` transitions, `WlReveal`, `prefers-reduced-motion`

## 2. Token Role Map (`tokens.css`)

- **Core Material 3 color roles** (30 dynamic CSS variables updated by `CSS_VARS`):
  - Brand accents: `--wl-primary`, `--wl-on-primary`, `--wl-primary-container`, `--wl-on-primary-container` (same 4 roles for `secondary` and `tertiary`)
  - Neutrals & containers: `--wl-background`, `--wl-on-background`, `--wl-surface`, `--wl-on-surface`, `--wl-surface-variant`, `--wl-on-surface-variant`, `--wl-surface-container-{lowest,low,default,high,highest}`
  - Borders & inverse: `--wl-outline`, `--wl-outline-variant`, `--wl-inverse-surface`, `--wl-inverse-on-surface`, `--wl-inverse-primary`
  - Error: `--wl-error`, `--wl-on-error`, `--wl-error-container`, `--wl-on-error-container`
- **4-layer surface aliases** (remapped in `:root[data-tone="dark"]` so elevated surfaces lighten in dark mode):
  - Light: `--wl-card-bg: var(--wl-surface)`, `--wl-panel-bg: var(--wl-surface-container-low)`, `--wl-control-bg: var(--wl-surface)`
  - Dark: `--wl-card-bg: var(--wl-surface-container-low)`, `--wl-panel-bg: var(--wl-surface-container)`, `--wl-control-bg: var(--wl-surface)`
- **Semantic status tokens** (independent of theme palette): `--wl-{success,warning,info}-{bg,fg}` + error roles.
- **8 fixed categorical chart slots** (independent of theme palette and status roles, never cycled beyond 8):
  - Light: `#257de0`, `#f47230`, `#00b894`, `#f2a600`, `#ee7fac`, `#008a17`, `#6a4ce2`, `#ec4647`
  - Dark: `#338ced`, `#e76624`, `#00a888`, `#d28e05`, `#e24d8b`, `#0aac23`, `#9887ef`, `#eb6263`
- **Dark log terminal surface**: `--wl-log-{bg,fg,border,muted}`.

## 3. Dynamic 3-Seed Palette Engine (`palettes.ts` / `design-h5/scripts/palettes.js`)

- **13 built-in presets**: `teal` (`curated: true`, default, returns hand-tuned `BASE_LIGHT` / `BASE_DARK`), `monochrome` (`achromatic: true`), `green_apple`, `lavender`, `midnight_dusk`, `ocean`, `rose`, `sunset`, `forest`, `amber`, `arctic`, `plum`, `sand`, plus `custom` (3 user RGB seeds `[primary, secondary, tertiary]`).
- **Unified default palette with isolated storage**: both the main app and standalone reference (`design-h5`) default to `teal`, while `design-h5` uses isolated `localStorage` keys (`wl_ref_*`) so preview interactions never overwrite app preferences.
- **Derivation algorithm (`schemeFor`)**:
  1. Neutral tinting: linearly interpolate grayscale tone `[t, t, t]` toward `seeds[0]` by `3.5%` (`0%` when `achromatic: true`) across all neutral levels (`background`, 5 `surfaceContainer*` steps, `onSurface*`, `outline*`, `inverse*`).
  2. Contrast-safe accent search: starting from each seed RGB, iterate `step = 0..20` (`lerp` toward `#000000` in light mode or `#FFFFFF` in dark mode) and stop at the first color achieving WCAG relative-luminance contrast `>= 4.5` against both its target foreground (`#FFF`/`#000`) AND all 7 neutral surfaces (`background`, `surface`, `surfaceContainerLowest..Highest`).
  3. Container tinting: mix `seed` into `#FFFFFF` at `20%` (light) or `#000000` at `32%` (dark).
  4. Foreground auto-pick: pick whichever of `#FFFFFF` or `#000000` yields higher WCAG contrast on the resulting fill.
- **Runtime injection**: write `document.documentElement.dataset.palette`, `dataset.tone`, and every mapped `--wl-*` CSS variable in one synchronous batch (inside `startViewTransition` callback when animating).

## 4. Typography & Proportional Scaling (`stores/theme.ts`)

- **Font presets**:
  - `chillround` (default): `"ChillRound", ui-rounded, system-ui, -apple-system, "PingFang SC", "Noto Sans SC", sans-serif`
  - `system`, `rounded`, `mono`, and `custom` (sanitize `[;{}<>]`, quote multi-word names, append `"ChillRound", system-ui, sans-serif` fallback).
- **Synthetic weight rule**: apply `font-synthesis: none` globally (`base.css:6`) so browsers do not smear `ChillRound` glyphs with faux bold/italic; use explicit `line-height` clearance for descenders in inputs, tables, and KPI subtitles.
- **Proportional font scale** (clamped `13px..18px`, default `14px`):
  - `--wl-text-body`: `${bodyPx}px`
  - `--wl-text-sm`: `${Math.max(12, bodyPx - 1)}px`
  - `--wl-text-xs`: `${Math.max(11, bodyPx - 2)}px`
  - `--wl-text-section`: `${bodyPx + 2}px`
  - `--wl-text-page`: `${Math.min(34, bodyPx * 2)}px`
- **Numeric alignment**: apply `font-variant-numeric: tabular-nums` to `.wl-mono`, `code`, table cells, version badges, counts, and pagination buttons.
