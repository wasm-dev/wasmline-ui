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
- **4-layer frosted surface aliases** (remapped in `:root[data-tone="dark"]` so elevated surfaces lighten in dark mode, with `@media (prefers-reduced-transparency: reduce)` solid fallbacks):
  - Light: `--wl-card-bg` / `--wl-sidebar-bg` (translucent 56%–68% top-lit gradient), `--wl-appbar` (60%–74% gradient), `--wl-card-border` (`color-mix` silver-white glass rim), `--wl-card-inset` (4-edge inner specular highlight), `--wl-panel-bg` (`color-mix` 46%), `--wl-control-bg: var(--wl-surface)`
  - Dark: `--wl-card-bg` / `--wl-sidebar-bg` (translucent 50%–64% top-lit gradient), `--wl-appbar` (56%–68% gradient), `--wl-card-border: rgba(255, 255, 255, 0.16)`, `--wl-card-inset` (subtle white inner bevel), `--wl-panel-bg` (`color-mix` 52%), `--wl-control-bg: var(--wl-surface-container-low)`
- **Semantic status tokens** (independent of theme palette): `--wl-{success,warning,info}-{bg,fg}` + error roles.
- **8 fixed categorical chart slots** (independent of theme palette and status roles, never cycled beyond 8):
  - Light: `#2b5ce6`, `#f07b3f`, `#10a881`, `#d99b26`, `#df6b9b`, `#168c3b`, `#6e56cf`, `#d9484b`
  - Dark: `#6d9bff`, `#f0864b`, `#28c49b`, `#e5b24c`, `#ec7ba9`, `#3ac266`, `#9f8df5`, `#f06d70`
- **Dark log terminal surface**: `--wl-log-{bg,fg,border,muted}`.

## 3. Dynamic 3-Seed Palette Engine & Optical Card Styles (`palettes.ts`, `cardStyles.ts`, `design-h5/scripts/`)

- **14 built-in presets**: `cobalt` (`curated: true`, default, hand-tuned Cobalt Slate `BASE_LIGHT` / `BASE_DARK`), `teal` (`curated: true`, hand-tuned `TEAL_LIGHT` / `TEAL_DARK`), `monochrome` (`achromatic: true`), `green_apple`, `lavender`, `midnight_dusk`, `ocean`, `rose`, `sunset`, `forest`, `amber`, `arctic`, `plum`, `sand`, plus `custom` (3 user RGB seeds `[primary, secondary, tertiary]`).
- **Unified default palette & card style with isolated storage**: both the main app and standalone reference (`design-h5`) default to `cobalt` palette + `default` frosted glass card style (`data-palette="cobalt"`, `data-card-style="default"`), while `design-h5` uses isolated `localStorage` keys (`wl_ref_*`) so preview interactions never overwrite app preferences.
- **Optical card styles (`cardStyles.ts` / `design-h5/scripts/card-styles.js`)**: `DEFAULT_CARD_STYLE` (`default`) + 9 light/dark-orthogonal `OPTICAL_CARD_STYLES` (`soft`, `frosted`, `liquid`, `reflective`, `blurred`, `mica`, `acrylic`, `prism`, `crystal`). Validate persisted IDs via `isCardStyleId()` and fall back to `default` for unknown/removed values; synchronize `document.documentElement.dataset.cardStyle` via `theme.setCardStyle(id, origin)` (using the View Transition reveal when an origin point is provided).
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
