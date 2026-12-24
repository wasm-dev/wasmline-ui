# Shared Components, States & Accessibility Contracts

## 1. Component Inventory (29 Shared Exports)

Keep `web/src/components/ui/index.ts`, `design-h5/`, and `design-sync.json` synchronized across all 29 components:

| Category | Components |
| --- | --- |
| Actions (1) | `WlButton` (uses internal `WlButtonContent`) |
| Forms (10) | `WlInput`, `WlNumberInput`, `WlPasswordInput`, `WlSelect`, `WlCheckbox`, `WlCheckCard`, `WlCheckGroup`, `WlSwitch`, `WlSlider`, `WlFileDropzone` |
| Navigation & Layout (4) | `WlSidebar`, `WlVerticalTabs`, `WlPageHeader`, `WlReveal` |
| Data Display (6) | `WlBadge`, `WlKpiCard`, `WlTable`, `WlChart`, `WlChartCard`, `WlTextTransition` |
| Feedback & Icons (8) | `WlCommandPalette`, `WlDialog`, `WlConfirmDialog`, `WlEmptyState`, `WlErrorState`, `WlSkeleton`, `WlToast`, `WlIcon` |

## 2. Component Interaction & State Matrix Rules

- **`WlButton`**:
  - 6 variants (`primary`, `tonal`, `outlined`, `text`, `danger`, `icon`), 2 sizes (`md` 42px, `sm` 34px), renders `<RouterLink>` / `<a>` / `<button>`.
  - Hover/focus/press lighting lives on `::before` (`--wl-btn-state-color`), preserving primary top-gradient background without flashing.
  - Focus ring uses `:focus-visible` box-shadow (`--wl-btn-ring-color`), never mouse focus.
  - Disabled links set `aria-disabled="true"`, `tabindex="-1"`, and intercept clicks in capture phase.
- **Form inputs (`WlInput`, `WlNumberInput`, `WlPasswordInput`)**:
  - Wrap native `<input>` inside `.wl-input-wrap`; remove browser number spinners and search cancel glyphs.
  - Link validation errors via `aria-invalid="true"` + `aria-describedby` pointing to `role="alert"` `.wl-field-error`.
  - Provide prefix icon, clear, copy (with checkmark feedback + toast), password visibility (`aria-pressed`), and bounded `min/max/step` stepper actions.
- **`WlSelect`**:
  - `role="combobox"`, `aria-expanded`, `aria-controls`, `aria-activedescendant`, `aria-haspopup="listbox"`.
  - Auto-flips upward (`.is-dropup`) when viewport space below `< 220px` and space above is larger; computes `maxHeight` dynamically (`120..260px`) and remembers scroll offset.
  - Full keyboard control: `ArrowDown`, `ArrowUp`, `Home`, `End`, `Enter`, `Space`, `Escape` (returns focus to trigger), `Tab` (closes without trapping).
- **`WlCheckbox`, `WlCheckCard`, `WlCheckGroup`, `WlSwitch`, `WlSlider`, `WlFileDropzone`**:
  - Custom visuals with native ARIA roles (`checkbox` with `mixed` indeterminate, `switch`, `group`, `aria-pressed`).
  - `WlCheckGroup` exposes segmented batch toggle (`.wl-batch-toggle`) showing `is-all` / `is-none` / `is-partial` states + count pill.
  - `WlFileDropzone` handles drag highlight, file type/size validation errors, selected file metadata, and explicit clear button.
- **`WlTable`**:
  - Sticky header inside rounded scroll wrapper (`.wl-table-wrap`), optional search bar, sortable columns with rotating `.wl-sort-icon`, pagination + jump-to-page input, clickable rows (`tabindex="0"` + Enter/Space), `.is-refreshing` opacity cue, and distinct empty vs no-match states.
- **`WlBadge` & `WlKpiCard`**:
  - Never represent state by color alone; badges always pair color/dot with readable text.
  - Missing KPI values render `—`, never `0`.

## 3. Shared Accessibility & Overlay Infrastructure

- **Stacked Modal Focus (`useModalFocus.ts`)**:
  - Global `modalStack` array and reference-counted `scrollLocks` on `document.body.style.overflow`.
  - Only the topmost modal handles `Escape` and `Tab` / `Shift+Tab` focus wrapping.
  - On close, restores focus to the prior active element if still connected and not inside `[inert]`, otherwise focuses the next topmost modal panel.
  - Background shell sets `:inert` while mobile navigation drawer is open.
- **Sliding Selection Indicator (`useSelectionIndicator.ts`)**:
  - Measures active item relative to scroll container (`rect.top - containerRect.top + scrollTop`), updates on dependency change, `window.resize`, `ResizeObserver`, and a `250ms` post-transition settle timer.
- **Global Tooltip Delegation (`WlTooltipLayer.vue`)**:
  - Capture-phase document listeners handle: (1) explicit `data-wl-tooltip` (`placement`: `top|bottom|right`, `instant`, `truncated`, `mono`), (2) stray native `title` attributes (stashed to `data-wl-native-title` on hover and restored on exit), and (3) automatic ellipsis truncation detection (`scrollWidth > clientWidth + 1` with `text-overflow: ellipsis` or `overflow: hidden`).
  - Uses warm hover delay (`280ms` cold, `70ms` warm within `180ms`, `80ms` for keyboard `:focus-visible` or `instant`), skips touch pointers, and clamps/flips within viewport padding (`12px`).

## 4. Unified Chart Styling (`design/charts.ts`, `WlChart.vue`, `WlChartCard.vue`)

- **Runtime token bridge**: `chartTokens()` reads live `--wl-*` custom properties and `data-tone` from `document.documentElement`; `WlChart` re-renders on theme/palette/custom-seed changes, `document.fonts.ready`, container `ResizeObserver`, `prefers-reduced-motion`, and `forced-colors`.
- **Visual conventions**:
  - Single-series bar/line uses `--wl-primary`; multi-series and categorical marks use the 8 fixed `--wl-chart-series-1..8` slots.
  - Axisless, tickless styling with subtle solid split lines on value axes only; bar max width `22–24px`, rounded caps, subtle vertical/horizontal gradient fill, and track background on single-series bars.
  - Label ink contrast (`textOnFill`): compute relative luminance; return `#000000` only when `luminance > 0.35`, otherwise `#ffffff` with subtle text shadow (`rgba(0,0,0,0.28)`).
- **Security & accessibility**:
  - Force ECharts `tooltip.renderMode = 'richText'` so untrusted names/labels are never interpolated as HTML.
  - Enable `aria.enabled = true` and turn on `aria.decal` when `(forced-colors: active)` matches.
  - `WlChartCard` degrades single-item `bar`/`pie` data into a compact numeric panel and pairs every non-empty chart with a `WlReveal`-toggled accessible data table (`WlTable`).
