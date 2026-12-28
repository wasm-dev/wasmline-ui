# 6-Channel Motion & Transition System

## 1. Runtime Configuration Dispatch (`stores/motion.ts`)

All motion parameters live in one reactive store and project onto `document.documentElement`:

- **5 global pace presets** (`MOTION_PACE_PRESETS`) + `custom`:
  - `minimal` (`150/130/140/110/220/130 ms`), `crisp` (`230/180/190/150/320/180 ms`), `smooth` default (`360/260/280/200/450/240 ms`), `graceful` (`520/380/400/280/620/340 ms`), `cinematic` (`720/500/520/360/780/440 ms`).
- **6 independent channels** written as CSS variables + `data-*-motion` root attributes:
  1. **Text** (`textDuration`, split styles for `locale` / `content` / `number` + optional global override): 11 styles (`wipe`, `dot-matrix`, `blur-morph`, `slide-roll`, `type-decode`, `wave-split`, `flip-3d`, `elastic-pop`, `glitch-shift`, `fade`, `none`).
  2. **Layout FLIP** (`--wl-dur-layout`, `--wl-dur-sidebar`, `--wl-ease-layout`, `data-layout-motion`): 5 easings (`smooth` `cubic-bezier(0.22,1,0.36,1)`, `spring` `cubic-bezier(0.34,1.38,0.64,1)`, `glide` `cubic-bezier(0.16,1,0.3,1)`, `snappy` `cubic-bezier(0.2,0,0,1)`, `none`).
  3. **Page route** (`--wl-dur-page-enter`, `--wl-dur-page-leave = max(80ms, round(enter * 0.6))`, `data-page-motion`): 8 modes (`slide-up`, `slide-left`, `scale`, `blur`, `flip`, `clip-wipe`, `fade`, `none`).
  4. **Icon swap** (`--wl-dur-icon`, `data-icon-motion`): 7 modes (`rotate-scale`, `bounce`, `flip`, `blur`, `slide-up`, `fade`, `none`).
  5. **Theme reveal** (`--wl-dur-theme-reveal`, `--wl-dur-theme-disc = round(theme * 1.35)`, `data-theme-motion`): 7 modes (`circle-reveal`, `diamond-reveal`, `curtain-wipe`, `diagonal-sweep`, `blur-dissolve`, `crossfade`, `none`).
  6. **UI panels** (`--wl-dur-ui`, `data-ui-motion`): 5 modes (`slide-fade`, `scale-pop`, `blur-rise`, `fade`, `none`).

## 2. Theme & Card Style Switch Reveal (`stores/theme.ts` + `motion.css`)

1. Remove any active `.wl-btn-ripple` elements before capturing snapshots so half-expanded ripples are never frozen into View Transition frames.
2. Compute click origin `(x, y)` and farthest viewport corner distance `radius`; set `--wl-vt-x`, `--wl-vt-y`, `--wl-vt-cover = radius / 0.6`. Both palette/tone switches (`setAppearance`) and optical glass material switches (`setCardStyle`, using `expand` for optical presets and `contract` when resetting to `default`) share `revealTransition`.
3. Set `root.dataset.vt` (`expand` / `contract` for `circle-reveal`, or style name). While `[data-vt]` is present, force `transition-duration: 0s !important; transition-delay: 0s !important;` on all descendants (`motion.css:4-7`) so CSS color transitions do not fight the snapshot reveal.
4. Animate `::view-transition-new(root)` using registered `@property --wl-vt-r` (`syntax: "<length>"`) inside a feathered `radial-gradient` mask (`60%` solid to `100%` transparent) for `circle-reveal`, or `clip-path` / `filter: blur()` for the other modes.
5. Track a monotonically increasing `transitionRevision` counter so overlapping clicks only clean up on the latest finished promise.
6. **Fallback**: when `document.startViewTransition` is absent, mount a fixed `.wl-theme-disc` overlay with `clip-path: circle()` and remove on `animationend` or timeout.

## 3. Unified Text Transition Engine (`motionEffects.ts`, `i18n.ts`, `WlTextTransition.vue`)

- **Two callers, one batch engine (`playTextTransitionBatch`)**:
  - Full-page locale switch (`i18n.ts`): walk viewport text nodes with `TreeWalker(SHOW_TEXT)` + `Range.getBoundingClientRect()` (cap 120 changed nodes, top-to-bottom stagger `0..85ms`). Measure final target rects BEFORE starting FLIP transforms so particles and ghosts land at exact destinations.
  - Component text/number updates (`WlTextTransition.vue`): animate local `content` or `number` changes and optionally FLIP the parent container.
- **Ghost + WAAPI rules**:
  - Clone old text into `.wl-locale-ghost` (fixed overlay layer or local container) matching computed font/color/line-height/alignment.
  - In `wipe` mode, detect visible boxes (`hasVisibleBox`: non-transparent background, border width > 0, or box-shadow) and fall back to opacity + soft blur on boxed elements so `clip-path` never slices borders or backgrounds.
- **Canvas 2D `dot-matrix` particle engine**:
  - Render old and new text onto a scratch canvas, sample `alpha >= 64` glyph pixels, spatially sort by `x * 0.72 + y * 0.28`, pair into `morph` / `dissolve` / `emerge` particles, cap total particles (`2600` global / `760` local), and draw pre-rendered soft disc sprites (`createSoftParticleSprite`) in `requestAnimationFrame`.
- **Character modes**:
  - `type-decode` and `wave-split` use `Intl.Segmenter(..., { granularity: 'grapheme' })` and guard `el.children.length === 0` so child icons/DOM are never destroyed; `wave-split` falls back to whole-element fade above 72 graphemes and restores plain `textContent` on finish/cancel.
- **Mutual exclusion lock**: during locale transitions, set `document.documentElement.dataset.localeTransitioning = 'true'`; `WlTextTransition` and `WlButtonContent` check this flag and skip local animations.

## 4. Ancestor-Compensated FLIP Layout Engine (`motionEffects.ts`)

1. `captureLayoutSnapshot(root)` records viewport `DOMRect`s for `LAYOUT_SELECTOR` nodes (excluding hidden/popover/tooltip/ghost layers).
2. After DOM commit, `animateLayoutFlip(before, duration)` computes `(dx, dy, dw, dh)` for connected elements.
3. **Prevent nested double-shift**: walk up `el.parentElement` to find the nearest ancestor in `deltas` with non-zero position shift and subtract `(ancestorDx, ancestorDy)` from `(dx, dy)`.
4. **Prevent transform clobbering**: prefer individual CSS `translate` property (`CSS.supports('translate', '1px 1px')`) so hover/active `transform: scale()` stays intact; fall back to `transform: translate3d(...)` with WAAPI `composite: 'add'`.
5. **Selective dimension animation**: animate `width` only on `WIDTH_ANIMATED_SELECTOR` (`1.5 < dw < 360px`) and `height` only on `HEIGHT_ANIMATED_SELECTOR` (`2 < dh < 480px`).

## 5. Component Anti-Jank Patterns

- **Button loading stability (`WlButton.vue` + `WlButtonContent.vue`)**:
  - On `loading: true`, measure and lock inline `minWidth`; hold spinner for at least `minLoadingMs` (`720ms`, `0` under reduced motion) to prevent <50ms flicker.
  - Wrap `.wl-spinner` inside a non-animated `.wl-btn-spinner-wrap` and set `<Transition name="wl-btn-icon-swap" mode="out-in" type="transition">` so Vue never waits on the infinite `wl-spin` animation.
  - On label text changes, animate button width (`fromW -> toW` when `2 < diff < 280px`) and subtle label rise via WAAPI (skipped during `localeTransitioning`).
- **Tab container height lock (`WlVerticalTabs.vue`, `UpdateDialog.vue`)**:
  - Determine slide direction from old vs new tab index (`wl-vtab-down/up`, `wl-htab-next/prev`).
  - In `@before-leave`, lock container height (`minHeight` or `height` + `overflow: hidden`); in `@enter`, measure incoming pane height, force reflow (`void container.offsetHeight`), and assign target height; in `@after-enter` / cancel hooks, clear inline height.
- **CSS Grid reveal (`WlReveal.vue`)**:
  - Animate `display: grid; grid-template-rows: 0fr -> 1fr` with `.wl-reveal-inner { overflow: hidden; min-height: 0; }`, pairing `aria-hidden` and `inert` when closed.
- **Slider click-glide vs drag (`WlSlider.vue`)**:
  - Keep `.is-dragging` false on `pointerdown` so single clicks glide smoothly using `--wl-dur-layout`; set `.is-dragging` only after `|clientX - startX| > 4px` to remove width/left transition lag during drag.
- **Batch check wave (`WlCheckGroup.vue`)**:
  - On Select All / Clear All, apply staggered `transitionDelay: min(index * 24ms, 150ms)` for `340ms` alongside the sliding `.wl-batch-toggle-thumb`.
- **Toast countdown (`WlToast.vue` + `stores/toast.ts`)**:
  - Drive `.wl-toast-progress-fill` via `requestAnimationFrame` `scaleX(progress)`; pause and reset progress to `1` on `mouseenter` / `focusin`, and restart countdown on `mouseleave` / `focusout`.

## 6. Reduced Motion Degradation (`motion.css:585-647`)

Always pair CSS and JS guards:

- CSS `@media (prefers-reduced-motion: reduce)`: set `scroll-behavior: auto`, hide `.wl-theme-disc` and `.wl-btn-ripples`, disable `.wl-list-in` and `.wl-skeleton-bar` animations, zero out `transform` / `filter` / `clip-path` on transition enter/leave and hover lifts (including `.wl-glass-card` and `.wl-card-style-default-bar`), and clamp `transition-duration` and `animation-duration` to `0.01ms !important` with `animation-iteration-count: 1 !important`.
- JS `prefersReducedMotion()`: bypass View Transition, WAAPI text/FLIP/button label animations, Canvas particles, click ripples, ECharts `animation`, and button `minLoadingMs` hold.
