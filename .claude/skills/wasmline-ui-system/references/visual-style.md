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
- Shell dimensions: `--wl-sidebar-w: 248px`, `--wl-sidebar-w-collapsed: 76px`, `--wl-topbar-h: 58px`, `--wl-sidebar-gap: 14px`, `--wl-shell-offset: calc(var(--wl-sidebar-current-w) + 28px)`.

## 3. Elevation, Shadows & Glassmorphism

- **Ambient canvas**: `body` overlays two subtle fixed radial gradients tinted by `--wl-primary` (9%, top-right) and `--wl-tertiary` (7%, bottom-left).
- **5 shadow levels** (tuned separately for light and dark):
  - `--wl-shadow-card`: resting card & sidebar elevation
  - `--wl-shadow-card-hover`: interactive card hover elevation
  - `--wl-shadow-appbar`: hairline divider shadow
  - `--wl-shadow-float`: popovers, menus, tooltips, toasts
  - `--wl-shadow-dialog`: modal dialogs and mobile drawer
- **Strong glass surface (`.wl-glass-strong`)**:
  - `background: linear-gradient(155deg, var(--wl-glass-top), var(--wl-glass-bottom) 65%)`
  - `border: 1px solid color-mix(in srgb, var(--wl-outline-variant) 68%, var(--wl-glass-edge))`
  - `box-shadow: inset 0 1px 0 var(--wl-glass-shine), var(--wl-shadow-float)`
  - `backdrop-filter: blur(18px)`
- **Floating shell chrome**:
  - Left `.wl-sidebar`: fixed inset by `--wl-sidebar-gap` (`14px`) on top/left/bottom, `backdrop-filter: blur(20px)`, `border-radius: var(--wl-r-xl)`.
  - Collapsed sidebar group dividers: when `.wl-sidebar.is-collapsed`, collapse `.wl-sidebar-nav` gap from `16px` to `3px` (matching `.wl-sidebar-group` gap `3px`) so the space above and below every `1px` divider inside a `15px` header is symmetric (`10px` above = `10px` below). Target 2nd+ groups with `.wl-sidebar-group ~ .wl-sidebar-group` rather than `:first-of-type` (because `.wl-sidebar-indicator` is an earlier `<div>` sibling), and collapse the first group's header to `height: 0; margin-bottom: -3px` so no orphan divider appears above the first icon.
  - Sticky `.wl-topbar`: sticky at `top: var(--wl-sidebar-gap)`, full pill `border-radius: var(--wl-r-pill)`, `backdrop-filter: blur(18px)`.
  - Viewport scroll-edge fade veils: `.wl-scroll-fade-top` (fixed behind topbar, `z-index: 92`, fading `--wl-background` to `transparent`) and `.wl-scroll-fade-bottom` (toggled `.is-visible` when remaining scroll > `10px`). Both track `left: var(--wl-shell-offset)`.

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
