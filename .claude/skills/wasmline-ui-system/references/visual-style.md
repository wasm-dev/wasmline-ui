# Visual Style, Surfaces, Geometry & Responsive Rules

## 1. Radius Scale (`tokens.css`)

Every radius value must map to a semantic role:

| Token | Value | Target elements |
| --- | --- | --- |
| `--wl-r-xs` | `10px` | Inline `code`, select options, small tags, icon action buttons, jump input |
| `--wl-r-sm` | `14px` | Inputs, select triggers, tabs, sidebar items, check cards, tooltips, KV cards |
| `--wl-r-md` | `18px` | Nested `.wl-panel`, KPI cards, shortcut cards, tables, dropzones, popovers, toasts |
| `--wl-r-lg` | `24px` | Main `.wl-card`, vertical-tabs rail, workflow summary |
| `--wl-r-xl` | `28px` | Floating `.wl-sidebar`, `.wl-dialog-panel` |
| `--wl-r-pill` | `999px` | `.wl-btn`, `.wl-badge`, `.wl-switch`, `.wl-topbar`, segmented batch toggle, progress tracks, scrollbar thumb |

## 2. Spacing & Control Heights

- Spacing scale (4px base): `--wl-sp-xs: 4px`, `--wl-sp-sm: 8px`, `--wl-sp-md: 12px`, `--wl-sp-lg: 16px`, `--wl-sp-xl: 24px`, `--wl-sp-2xl: 32px`.
- Layout gaps: `--wl-gap-page: 24px`, `--wl-gap-card: 16px`, `--wl-gap-form: 14px`, `--wl-gap-inline: 10px`.
- Control heights: `--wl-ctrl-h: 42px`, `--wl-ctrl-h-sm: 34px`.
- Shell dimensions: `--wl-sidebar-w: 248px`, `--wl-sidebar-w-collapsed: 70px`, `--wl-topbar-h: 58px`, `--wl-sidebar-gap: 14px`, `--wl-shell-offset: calc(var(--wl-sidebar-current-w) + 28px)`.

## 3. Elevation, Shadows & Optical Glass Surfaces

- **Ambient canvas**: `body` (and `.wl-scroll-fade-{top,bottom}`) overlays a 4-point fixed radial gradient (`--wl-backdrop-glow`) tinted by `--wl-primary`, `--wl-tertiary`, and `--wl-secondary` so `backdrop-filter` visibly refracts color even in the `default` card style. When an optical preset is active (`:root[data-card-style]:not([data-card-style="default"])`), `base.css` amplifies `--wl-backdrop-glow` intensity for stronger refraction cues.
- **5 shadow levels** (tuned separately for light and dark):
  - `--wl-shadow-card`: resting card & sidebar elevation (includes a `0.5px` contact ring so translucent light glass edges stay defined)
  - `--wl-shadow-card-hover`: interactive card hover elevation (pair with `var(--wl-card-inset)` on `.wl-kpi-card:hover` so the top rim highlight does not disappear)
  - `--wl-shadow-appbar`: hairline divider shadow
  - `--wl-shadow-float`: popovers, menus, tooltips, toasts
  - `--wl-shadow-dialog`: modal dialogs and mobile drawer
- **Default frosted glass (`data-card-style="default"`)**:
  - Applied uniformly to `.wl-card`, `.wl-kpi-card`, `.wl-vtabs-rail`, `.wl-workflow-summary`, `.wl-skeleton-kpi-card`, `.wl-reference-index` (`blur(24px) saturate(155%)`) and `.wl-sidebar`, `.wl-topbar` (`blur(26px) saturate(160%)`).
  - Surface tokens (`tokens.css`): top-lit translucent gradient (`--wl-card-bg` / `--wl-sidebar-bg` / `--wl-appbar`, 56%–74% opacity in light, 50%–68% in dark), translucent glass rim (`--wl-card-border`: `color-mix(in srgb, var(--wl-outline) 22%, rgba(255, 255, 255, 0.82))` in light, `rgba(255, 255, 255, 0.16)` in dark), and 4-edge specular bevel + inner glow (`--wl-card-inset`).
  - Reduced transparency fallback: `@media (prefers-reduced-transparency: reduce)` collapses `--wl-card-bg`, `--wl-sidebar-bg`, `--wl-appbar`, and `--wl-panel-bg` to opaque surface tokens.
- **10-material optical glass system (`cardStyles.ts` / `design-h5/scripts/card-styles.js` / `layout.css` / `pages.css`)**:
  - Stored on `document.documentElement.dataset.cardStyle` (app storage key `wasmline_ui_card_style`; `design-h5` isolated key `wl_ref_card_style`) and animated via `theme.setCardStyle(id, origin)` View Transition reveal.
  - All presets target `:is(.wl-card, .wl-kpi-card, .wl-sidebar, .wl-topbar, .wl-vtabs-rail, .wl-workflow-summary, .wl-skeleton-kpi-card, .wl-reference-index)` uniformly and must remain **orthogonal to `data-tone="light" | "dark"`** (every material defines dedicated light and dark surface mixes without forcing dark ink/surfaces inside light mode):
    - `00 · default` (Default Frosted): `blur(24px) saturate(155%)`, balanced shell frost
    - `01 · soft` (Soft Glow): `blur(20px) saturate(155%) brightness(1.04)`, radial primary/tertiary luminescence
    - `02 · frosted` (Frosted): `blur(32px) saturate(120%)` + fine SVG fractal noise texture
    - `03 · liquid` (Liquid Glass): `blur(10px) saturate(210%) contrast(1.06)`, top specular arc + bottom primary refractive glow
    - `04 · reflective` (Reflective): `blur(16px) saturate(155%)`, diagonal specular sheen + crisp `1.5px` top edge
    - `05 · blurred` (Blurred): `blur(48px) saturate(108%)`, deep Gaussian neutral veil
    - `06 · mica` (Mica): `blur(64px) saturate(120%)`, high-opacity ambient theme bleed (86%–90%)
    - `07 · acrylic` (Acrylic): `blur(30px) saturate(195%) brightness(1.05)` + noise grain + luminous tint
    - `08 · prism` (Prism): `blur(18px) saturate(185%)`, `padding-box` / `border-box` chromatic cyan-violet-rose rim
    - `09 · crystal` (Crystal): `blur(12px) saturate(168%–172%) contrast(1.03–1.04)`, low-haze clarity + 4-side beveled edge highlights
  - **Preview studio (`CardStylePanel.vue` & `design-h5` Foundations)**: renders the default frosted bar (`.wl-card-style-default-bar`, styled with live `--wl-card-bg` / `--wl-card-border` / `--wl-card-inset`) above a 3×3 `.wl-card-style-grid` inside `.wl-card-style-stage` with 3 switchable backdrops (`aurora`, `sunset`, `grid`). Topbar also exposes a quick-switch menu (`ThemeControls.vue` / `topbar-card-style-trigger`).
- **Strong glass surface (`.wl-glass-strong`)**:
  - `background: linear-gradient(155deg, var(--wl-glass-top), var(--wl-glass-bottom) 65%)`
  - `border: 1px solid color-mix(in srgb, var(--wl-outline-variant) 62%, var(--wl-glass-edge))`
  - `box-shadow: inset 0 1px 0 var(--wl-glass-shine), var(--wl-shadow-float)`
  - `backdrop-filter: blur(22px) saturate(140%)`
- **Floating shell chrome**:
  - Left `.wl-sidebar`: fixed inset by `--wl-sidebar-gap` (`14px`) on top/left/bottom, `backdrop-filter: blur(26px) saturate(160%)`, `border-radius: var(--wl-r-xl)`.
  - Collapsed sidebar group dividers: when `.wl-sidebar.is-collapsed`, collapse `.wl-sidebar-nav` gap from `16px` to `3px` (matching `.wl-sidebar-group` gap `3px`) so the space above and below every `1px` divider inside a `15px` header is symmetric (`10px` above = `10px` below). Target 2nd+ groups with `.wl-sidebar-group ~ .wl-sidebar-group` rather than `:first-of-type` (because `.wl-sidebar-indicator` is an earlier `<div>` sibling), and collapse the first group's header to `height: 0; margin-bottom: -3px` so no orphan divider appears above the first icon.
  - Sticky `.wl-topbar`: sticky at `top: var(--wl-sidebar-gap)`, full pill `border-radius: var(--wl-r-pill)`, `backdrop-filter: blur(26px) saturate(160%)`.
  - Viewport scroll-edge fade veils: `.wl-scroll-fade-top` (fixed behind topbar, `z-index: 92`, fading `--wl-background` + `--wl-backdrop-glow` to `transparent`) and `.wl-scroll-fade-bottom` (toggled `.is-visible` when remaining scroll > `10px`). Both track `left: var(--wl-shell-offset)`.

## 4. Icons & Scrollbars

- **Icons**: single set (`lucide-vue-next` in Vue, matching rounded Lucide SVG paths in `design-h5/scripts/icons.js`). Enforce `stroke-linecap: round; stroke-linejoin: round;` on `.wl-icon, .wl-icon *`, default `stroke-width: 2.1`. Never hand-draw inconsistent custom icon styles.
- **Scrollbars**: `10px` track with `8px` vertical margin (`12px` inside rounded note containers to prevent corner clipping), pill-rounded thumb using `color-mix(in srgb, var(--wl-outline) 38%, transparent)` with `2px solid transparent` border and `background-clip: content-box`.

## 5. Responsive Breakpoints (`responsive.css`)

- **`<= 1120px`**: 4-column form/shortcut grids collapse to 2 columns; split 2-column layouts (`wl-builds-layout`, `wl-detail-split`) stack to 1 column.
- **`<= 900px`**:
  - `.wl-shell-main` drops `padding-left: 0`; scroll-fade veils shift to `left: 0`.
  - `.wl-sidebar` converts to off-canvas `276px` left drawer (`transform: translateX(calc(-100% - 24px))`, `.is-drawer-open` slides to `0`), always displaying full labels regardless of desktop collapsed preference; desktop footer collapse button hides and mobile close button appears.
  - `.wl-grid-{2,3,4}` collapse to 1 column; `.wl-kpi-grid-3` drops to 2 columns; `.wl-vtabs` rail narrows to `176px`.
- **`<= 640px`**:
  - `.wl-vtabs` converts to a `56px` icon-only left rail (never a top tab bar).
  - Topbar palette trigger hides text label & chevron (keeps color dots); breadcrumb hides group prefix.
  - Table pagination switches from numbered buttons to compact `page / total` readout.
  - Toast host spans full width (`left: 16px; right: 16px; bottom: 16px`).
