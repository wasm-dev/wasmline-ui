---
name: wasmline-ui-system
description: Design, build, refactor, or audit reusable UI components, CSS token layers, dynamic color/typography themes, visual surface styling, chart styling, and 6-channel motion/transition systems modeled on wasmline-ui and design-h5. Does NOT design or implement business pages, application routing, API calls, or business workflows.
---

# wasmline-ui Design System (Components, Theme, Style & Motion)

## Scope

Use this skill ONLY for design-system deliverables:

- CSS custom property tokens, modular stylesheets, 4-layer surface hierarchy, glassmorphism, radius/spacing/shadow scales, and responsive breakpoints.
- Dynamic color theme engines (seed-based palette derivation with WCAG contrast guarantees, light/dark tones, custom RGB) and proportional typography scaling.
- Shared reusable UI components, their interactive/accessibility states, modal focus stacks, sliding selection indicators, global tooltip delegation, and unified chart styling.
- Multi-channel runtime motion and transition systems (View Transition API theme reveals, WAAPI + Canvas 2D text transitions, ancestor-compensated FLIP layout transitions, directional tab height locking, component anti-jank rules, and `prefers-reduced-motion` degradation).
- Standalone design-system reference guides (`design-h5/` and `design-sync.json`).

## Out of Scope

Do NOT use this skill to:

- Design, mock up, or implement business views, application pages, user flows, or domain copy.
- Wire backend APIs, data fetching, authentication, or business state machines.
- Introduce a second third-party UI component library on top of the system tokens.

When a request asks for full business pages or product flows, hand off to `craft` / `craft-states` and keep this skill's tokens, components, and motion rules as the overriding visual contract.

## Authoritative Sources & References

Read only the reference file needed for the active task:

| Area | Reference | Code / Showcase Origin |
| --- | --- | --- |
| CSS module order, M3 tokens, dynamic `schemeFor` contrast engine, typography scaling, card style catalog | `references/tokens-and-theme.md` | `web/src/design/app.css`, `tokens.css`, `palettes.ts`, `cardStyles.ts`, `web/src/stores/theme.ts` |
| 4-layer surfaces, radius/shadow scales, default frosted & 9 optical glass styles, shell chrome, scroll fades, breakpoints | `references/visual-style.md` | `web/src/design/base.css`, `shell.css`, `layout.css`, `pages.css`, `responsive.css`, `CardStylePanel.vue` |
| All 29 shared components, states matrix, modal focus stack, tooltip delegation, chart rules | `references/components-and-states.md` | `web/src/components/ui/`, `useModalFocus.ts`, `useSelectionIndicator.ts`, `WlTooltipLayer.vue`, `design/charts.ts` |
| 6-channel motion store, View Transition reveals, 11 text styles, FLIP, anti-jank, reduced motion | `references/motion-and-transitions.md` | `web/src/stores/motion.ts`, `web/src/utils/motionEffects.ts`, `web/src/design/motion.css`, `web/src/i18n.ts` |

## Workflow

1. **Classify the target layer** before editing:
   - Token / Theme / Typography → read `references/tokens-and-theme.md`.
   - Visual surface / Layout primitive / Responsive CSS → read `references/visual-style.md`.
   - Component / Accessibility / Overlay / Chart → read `references/components-and-states.md`.
   - Animation / Transition / Micro-interaction → read `references/motion-and-transitions.md`.
2. **Preserve single CSS entry and token discipline**:
   - Keep `web/src/design/app.css` as the ordered module entry when editing the app CSS, or `design-h5/styles/design-system.css` synced via `python3 -I design-h5/sync.py` when editing `design-h5/`.
   - Never hardcode loose hex colors inside component styles; use `--wl-*` roles and `color-mix(in srgb, ...)`.
   - Keep status colors (`--wl-success-*`, `--wl-warning-*`, `--wl-info-*`, `--wl-error-*`) separate from the 8 fixed categorical chart slots (`--wl-chart-series-1..8`).
3. **Enforce interaction stability & accessibility**:
   - Interactive controls must define hover, active/pressed, `:focus-visible` (keyboard-only ring), disabled, and applicable loading/selected/error states without causing layout shift.
   - Overlays/dialogs/drawers must use a stacked modal focus manager (scroll lock counter, Escape closes top layer only, Tab loop, focus restore).
   - Every CSS transition/animation and JS WAAPI/Canvas/View-Transition effect must respect `prefers-reduced-motion: reduce`.
4. **Keep reference & sync records aligned**:
   - Every shared component export in `web/src/components/ui/index.ts` (currently 29 exports) must exist in `design-sync.json` and `design-h5/`.
   - Separate storage keys between the main app and standalone reference (`wl_ref_*`) so preview interactions never overwrite app preferences.

## Rules That Override Generic Design Defaults

Where generic design-system checklists (such as `craft-system` defaults) differ from this system, follow these rules:

- **4-layer surfaces + 5 shadow steps + optical glass card styles**: default shell surfaces (`.wl-card`, `.wl-kpi-card`, `.wl-sidebar`, `.wl-topbar`, `.wl-vtabs-rail`, `.wl-workflow-summary`, `.wl-skeleton-kpi-card`, `.wl-reference-index`) use refined frosted glass (`blur(24px–26px) saturate(155%–160%)`, top-lit gradient `--wl-card-bg`, translucent rim `--wl-card-border`, multi-edge `--wl-card-inset`, and `--wl-shadow-card`), with 9 light/dark-orthogonal optical glass presets switched via `root[data-card-style]`. Hover lifts with `--wl-shadow-card-hover`, popovers/tooltips use `.wl-glass-strong` (`blur(22px) saturate(140%)` + `--wl-glass-shine`), and dialogs use `--wl-shadow-dialog`. Keep optical materials orthogonal to light/dark `data-tone` (do not hardcode dark-only tinting into a card material preset).
- **Large rounded geometry + pills**: `10 / 14 / 18 / 24 / 28 / 999px`; buttons, badges, switches, and the sticky topbar use `--wl-r-pill`.
- **Custom styled controls**: checkboxes, switches, selects, sliders, and scrollbars are explicitly styled with `.wl-*` rules rather than left to default OS chrome.
- **Local rounded typography**: default to `ChillRound` with `font-synthesis: none` and `tabular-nums` for numbers/digests.
- **State-layer hover + ripple on buttons**: buttons use a `::before` state layer and click ripples, preserving primary top-gradient fills without flashing.
