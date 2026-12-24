/* Port of web/src/stores/motion.ts, web/src/utils/motionEffects.ts,
   theme View Transition reveal, and TreeWalker locale transition for design-h5. */

export const MOTION_PACE_PRESETS = {
  minimal: { textDuration: 150, layoutDuration: 130, pageDuration: 140, iconDuration: 110, themeDuration: 220, uiDuration: 130 },
  crisp: { textDuration: 230, layoutDuration: 180, pageDuration: 190, iconDuration: 150, themeDuration: 320, uiDuration: 180 },
  smooth: { textDuration: 360, layoutDuration: 260, pageDuration: 280, iconDuration: 200, themeDuration: 450, uiDuration: 240 },
  graceful: { textDuration: 520, layoutDuration: 380, pageDuration: 400, iconDuration: 280, themeDuration: 620, uiDuration: 340 },
  cinematic: { textDuration: 720, layoutDuration: 500, pageDuration: 520, iconDuration: 360, themeDuration: 780, uiDuration: 440 },
}

export const LAYOUT_EASINGS = {
  smooth: 'cubic-bezier(0.22, 1, 0.36, 1)',
  spring: 'cubic-bezier(0.34, 1.38, 0.64, 1)',
  glide: 'cubic-bezier(0.16, 1, 0.3, 1)',
  snappy: 'cubic-bezier(0.2, 0, 0, 1)',
  none: 'linear',
}

export const DEFAULT_MOTION = {
  pace: 'smooth',
  localeTextStyle: 'wipe',
  contentTextStyle: 'blur-morph',
  numberTextStyle: 'slide-roll',
  textDuration: MOTION_PACE_PRESETS.smooth.textDuration,
  layoutStyle: 'smooth',
  layoutEnabled: true,
  layoutDuration: MOTION_PACE_PRESETS.smooth.layoutDuration,
  pageStyle: 'slide-up',
  pageDuration: MOTION_PACE_PRESETS.smooth.pageDuration,
  iconStyle: 'rotate-scale',
  iconDuration: MOTION_PACE_PRESETS.smooth.iconDuration,
  themeStyle: 'circle-reveal',
  themeDuration: MOTION_PACE_PRESETS.smooth.themeDuration,
  uiStyle: 'slide-fade',
  uiDuration: MOTION_PACE_PRESETS.smooth.uiDuration,
}

const STORAGE_KEY = 'wl_ref_motion_v2'

export const motionState = loadMotion()

function loadMotion() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (!raw) return { ...DEFAULT_MOTION }
    return { ...DEFAULT_MOTION, ...JSON.parse(raw) }
  } catch {
    return { ...DEFAULT_MOTION }
  }
}

export function saveMotion() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(motionState))
  } catch { /* ignore storage restrictions */ }
}

export function getLayoutEasing() {
  return LAYOUT_EASINGS[motionState.layoutStyle] || LAYOUT_EASINGS.smooth
}

export function applyMotionCssVars() {
  const root = document.documentElement
  const layoutMs = motionState.layoutEnabled && motionState.layoutStyle !== 'none' ? motionState.layoutDuration : 1
  const pageEnterMs = motionState.pageStyle === 'none' ? 1 : motionState.pageDuration
  const pageLeaveMs = motionState.pageStyle === 'none' ? 1 : Math.max(80, Math.round(motionState.pageDuration * 0.6))
  const iconMs = motionState.iconStyle === 'none' ? 1 : motionState.iconDuration
  const themeMs = motionState.themeStyle === 'none' ? 1 : motionState.themeDuration
  const uiMs = motionState.uiStyle === 'none' ? 1 : motionState.uiDuration

  root.style.setProperty('--wl-dur-sidebar', `${layoutMs}ms`)
  root.style.setProperty('--wl-dur-layout', `${layoutMs}ms`)
  root.style.setProperty('--wl-ease-layout', getLayoutEasing())
  root.style.setProperty('--wl-dur-page-enter', `${pageEnterMs}ms`)
  root.style.setProperty('--wl-dur-page-leave', `${pageLeaveMs}ms`)
  root.style.setProperty('--wl-dur-icon', `${iconMs}ms`)
  root.style.setProperty('--wl-dur-theme-reveal', `${themeMs}ms`)
  root.style.setProperty('--wl-dur-theme-disc', `${Math.round(themeMs * 1.35)}ms`)
  root.style.setProperty('--wl-dur-ui', `${uiMs}ms`)

  root.dataset.pageMotion = motionState.pageStyle
  root.dataset.layoutMotion = motionState.layoutStyle
  root.dataset.iconMotion = motionState.iconStyle
  root.dataset.themeMotion = motionState.themeStyle
  root.dataset.uiMotion = motionState.uiStyle
}

export function prefersReducedMotion() {
  return typeof window !== 'undefined'
    && typeof window.matchMedia === 'function'
    && window.matchMedia('(prefers-reduced-motion: reduce)').matches
}

/* ============================================================================
   Theme Reveal View Transition
   ============================================================================ */
let vtRevision = 0

export function runThemeReveal(commit, origin, direction = 'expand') {
  const style = motionState.themeStyle
  if (prefersReducedMotion() || style === 'none') {
    commit()
    return
  }
  document.querySelectorAll('.wl-btn-ripple').forEach((el) => el.remove())
  const point = origin || { x: window.innerWidth - 40, y: 28 }
  const radius = Math.hypot(
    Math.max(point.x, window.innerWidth - point.x),
    Math.max(point.y, window.innerHeight - point.y),
  )

  if (typeof document.startViewTransition !== 'function') {
    commit()
    document.querySelectorAll('.wl-theme-disc').forEach((disc) => disc.remove())
    const disc = document.createElement('div')
    disc.className = `wl-theme-disc is-${style}`
    disc.setAttribute('aria-hidden', 'true')
    disc.style.setProperty('--disc-x', `${point.x}px`)
    disc.style.setProperty('--disc-y', `${point.y}px`)
    disc.style.setProperty('--disc-r', `${radius}px`)
    const timer = window.setTimeout(() => disc.remove(), Math.max(800, motionState.themeDuration + 400))
    disc.addEventListener('animationend', () => { clearTimeout(timer); disc.remove() }, { once: true })
    document.body.appendChild(disc)
    return
  }

  const current = ++vtRevision
  const root = document.documentElement
  root.style.setProperty('--wl-vt-x', `${point.x}px`)
  root.style.setProperty('--wl-vt-y', `${point.y}px`)
  root.style.setProperty('--wl-vt-cover', `${radius / 0.6}px`)
  root.dataset.vt = style === 'circle-reveal' ? direction : style

  const cleanup = () => {
    if (current !== vtRevision) return
    delete root.dataset.vt
    for (const name of ['--wl-vt-x', '--wl-vt-y', '--wl-vt-cover']) root.style.removeProperty(name)
  }

  try {
    document.startViewTransition(() => {
      if (current === vtRevision) commit()
    }).finished.catch(() => {}).finally(cleanup)
  } catch {
    commit()
    cleanup()
  }
}

/* ============================================================================
   FLIP Layout Transition Engine
   ============================================================================ */
const LAYOUT_SELECTOR = [
  '.wl-btn', '.wl-badge', '.wl-palette-trigger', '.wl-locale-trigger', '.wl-tone-toggle',
  '.wl-breadcrumb', '.wl-breadcrumb-group', '.wl-breadcrumb-sep', '.wl-breadcrumb-current',
  '.wl-page-header', '.wl-page-actions', '.wl-page-actions > *',
  '.wl-section-head', '.wl-section-head > *', '.wl-btn-row > *', '.wl-row > *', '.wl-spread > *',
  '.wl-batch-toggle', '.wl-kpi-card', '.wl-check-card', '.wl-card', '.wl-panel',
  '.wl-info-box', '.wl-motion-panel', '.wl-custom-palette-bar', '.wl-custom-color-chip',
  '.wl-palette-card', '.wl-field', '.wl-vtabs-tab', '.wl-vtabs-count',
].join(', ')

const WIDTH_ANIMATED_SELECTOR = [
  '.wl-btn', '.wl-badge', '.wl-palette-trigger', '.wl-check-card',
  '.wl-custom-color-chip', '.wl-batch-toggle',
].join(', ')

const HEIGHT_ANIMATED_SELECTOR = [
  '.wl-card', '.wl-panel', '.wl-motion-panel', '.wl-info-box', '.wl-custom-palette-bar',
].join(', ')

const DECODE_GLYPHS = '0123456789ABCDEFabcdef<>/_-·•◦▪▫'

function supportsIndividualTranslate() {
  return typeof CSS !== 'undefined' && typeof CSS.supports === 'function' && CSS.supports('translate', '1px 1px')
}

export function hasVisibleBox(style) {
  const bg = style.backgroundColor
  if (bg && bg !== 'transparent' && bg !== 'rgba(0, 0, 0, 0)') return true
  const borders = [style.borderTopWidth, style.borderRightWidth, style.borderBottomWidth, style.borderLeftWidth]
  if (borders.some((w) => parseFloat(w) > 0)) return true
  return Boolean(style.boxShadow && style.boxShadow !== 'none')
}

export function captureLayoutSnapshot(root) {
  const map = new Map()
  const scope = root || document.body
  if (!scope) return map
  const vw = window.innerWidth || 0
  const vh = window.innerHeight || 0
  for (const el of scope.querySelectorAll(LAYOUT_SELECTOR)) {
    if (el.closest('[hidden], .wl-locale-popover, .wl-palette-popover, .wl-tooltip-float, .wl-locale-ghost-layer')) continue
    const rect = el.getBoundingClientRect()
    if (rect.width < 1 || rect.height < 1) continue
    if (rect.bottom < -60 || rect.top > vh + 60 || rect.right < -60 || rect.left > vw + 60) continue
    map.set(el, rect)
  }
  return map
}

export function animateLayoutFlip(before, duration, options) {
  const animations = []
  if (!before.size || duration <= 1 || typeof HTMLElement.prototype.animate !== 'function') return animations
  const useTranslateProp = supportsIndividualTranslate()
  const deltas = new Map()

  for (const [el, oldRect] of before.entries()) {
    if (!el.isConnected) continue
    if (options?.root && !options.root.contains(el)) continue
    const nextRect = el.getBoundingClientRect()
    if (nextRect.width < 1 || nextRect.height < 1) continue
    const dx = oldRect.left - nextRect.left
    const dy = oldRect.top - nextRect.top
    const dw = nextRect.width - oldRect.width
    const dh = nextRect.height - oldRect.height
    if (Math.abs(dx) > 0.6 || Math.abs(dy) > 0.6 || Math.abs(dw) > 1.5 || Math.abs(dh) > 2) {
      deltas.set(el, { dx, dy, oldRect, nextRect })
    }
  }

  for (const [el, info] of deltas.entries()) {
    let parent = el.parentElement
    let ancestorDx = 0
    let ancestorDy = 0
    while (parent) {
      const parentDelta = deltas.get(parent)
      if (parentDelta && (Math.abs(parentDelta.dx) > 0.6 || Math.abs(parentDelta.dy) > 0.6)) {
        ancestorDx = parentDelta.dx
        ancestorDy = parentDelta.dy
        break
      }
      parent = parent.parentElement
    }

    const localDx = info.dx - ancestorDx
    const localDy = info.dy - ancestorDy
    const hasPosShift = Math.abs(localDx) > 0.6 || Math.abs(localDy) > 0.6
    const dw = Math.abs(info.nextRect.width - info.oldRect.width)
    const dh = Math.abs(info.nextRect.height - info.oldRect.height)
    const animateWidth = dw > 1.5 && dw < 360 && el.matches(WIDTH_ANIMATED_SELECTOR)
    const animateHeight = dh > 2 && dh < 480 && el.matches(HEIGHT_ANIMATED_SELECTOR)
    if (!hasPosShift && !animateWidth && !animateHeight) continue

    const fromFrame = {}
    const toFrame = {}
    if (hasPosShift) {
      if (useTranslateProp) {
        fromFrame.translate = `${localDx.toFixed(1)}px ${localDy.toFixed(1)}px`
        toFrame.translate = '0px 0px'
      } else {
        fromFrame.transform = `translate3d(${localDx.toFixed(1)}px, ${localDy.toFixed(1)}px, 0)`
        toFrame.transform = 'translate3d(0px, 0px, 0)'
      }
    }
    if (animateWidth) {
      fromFrame.width = `${info.oldRect.width.toFixed(1)}px`
      toFrame.width = `${info.nextRect.width.toFixed(1)}px`
    }
    if (animateHeight) {
      fromFrame.height = `${info.oldRect.height.toFixed(1)}px`
      toFrame.height = `${info.nextRect.height.toFixed(1)}px`
    }

    animations.push(el.animate([fromFrame, toFrame], {
      duration,
      easing: getLayoutEasing(),
      composite: !useTranslateProp && hasPosShift ? 'add' : 'replace',
    }))
  }
  return animations
}

/* ============================================================================
   Unified 11-Style Text Transition Engine (WAAPI + Canvas 2D dot-matrix)
   ============================================================================ */
function resolvePrimaryColor() {
  return window.getComputedStyle(document.documentElement).getPropertyValue('--wl-primary').trim() || '#0E7471'
}

function buildCanvasFont(style) {
  const fontStyle = style.fontStyle && style.fontStyle !== 'normal' ? `${style.fontStyle} ` : ''
  return `${fontStyle}${style.fontWeight || '400'} ${style.fontSize || '14px'} ${style.fontFamily || 'sans-serif'}`
}

function resolveLineHeight(style) {
  const fontSize = parseFloat(style.fontSize) || 14
  const parsed = parseFloat(style.lineHeight)
  return Number.isFinite(parsed) && parsed > 0 ? parsed : Math.round(fontSize * 1.38)
}

function wrapTextLines(ctx, text, maxWidth) {
  const cleaned = text.replace(/\s+/g, ' ').trim()
  if (!cleaned) return []
  if (maxWidth <= 0 || ctx.measureText(cleaned).width <= maxWidth + 2) return [cleaned]
  const lines = []
  let current = ''
  const tokens = cleaned.match(/(\S+\s*|.)/gu) || Array.from(cleaned)
  for (const token of tokens) {
    const candidate = current + token
    if (current && ctx.measureText(candidate.trimEnd()).width > maxWidth + 2) {
      lines.push(current.trimEnd())
      current = token.trimStart()
    } else {
      current = candidate
    }
  }
  if (current.trim()) lines.push(current.trimEnd())
  return lines.slice(0, 6)
}

function sampleGlyphPoints(scratch, scratchCtx, text, width, height, font, fontSize, lineHeight, textAlign, maxPoints) {
  const trimmed = text.trim()
  if (!trimmed || width < 2 || height < 2) return []
  const scale = fontSize < 16 ? 1.5 : 1.15
  const cw = Math.max(4, Math.min(720, Math.ceil((width + 4) * scale)))
  const ch = Math.max(4, Math.min(240, Math.ceil((height + 4) * scale)))
  if (scratch.width < cw) scratch.width = cw
  if (scratch.height < ch) scratch.height = ch

  scratchCtx.setTransform(1, 0, 0, 1, 0, 0)
  scratchCtx.clearRect(0, 0, cw, ch)
  scratchCtx.scale(scale, scale)
  scratchCtx.font = font
  scratchCtx.fillStyle = '#000000'
  scratchCtx.textBaseline = 'top'

  const lines = wrapTextLines(scratchCtx, trimmed, width)
  if (!lines.length) return []
  const startY = Math.max(0, (height - lines.length * lineHeight) * 0.35)
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    const metricsW = scratchCtx.measureText(line).width
    let drawX = 0
    if (textAlign === 'center') drawX = Math.max(0, (width - metricsW) / 2)
    else if (textAlign === 'right' || textAlign === 'end') drawX = Math.max(0, width - metricsW)
    scratchCtx.fillText(line, drawX, startY + i * lineHeight + Math.max(0, (lineHeight - fontSize) * 0.35))
  }

  let data
  try { data = scratchCtx.getImageData(0, 0, cw, ch).data } catch { return [] }
  const baseStep = Math.max(2, Math.round(scale * (fontSize >= 22 ? 2.4 : 1.75)))
  const raw = []
  for (let py = 0; py < ch; py += baseStep) {
    for (let px = 0; px < cw; px += baseStep) {
      if (data[(py * cw + px) * 4 + 3] >= 64) {
        const lx = px / scale
        raw.push({ x: lx, y: py / scale, wave: Math.min(1, Math.max(0, lx / Math.max(1, width))) })
      }
    }
  }
  if (raw.length <= maxPoints) return raw
  const sampled = []
  const stride = raw.length / maxPoints
  for (let i = 0; i < maxPoints; i++) sampled.push(raw[Math.floor(i * stride)])
  return sampled
}

function createSoftParticleSprite(color) {
  const sprite = document.createElement('canvas')
  const size = 28
  sprite.width = size
  sprite.height = size
  const sctx = sprite.getContext('2d')
  if (!sctx) return null
  const half = size / 2
  sctx.fillStyle = color
  for (const [alpha, ratio] of [[0.92, 0.24], [0.34, 0.52], [0.14, 0.82], [0.05, 1]]) {
    sctx.globalAlpha = alpha
    sctx.beginPath()
    sctx.arc(half, half, half * ratio, 0, Math.PI * 2)
    sctx.fill()
  }
  return sprite
}

function playDotMatrixParticles(regions, duration, options) {
  const fixed = options?.fixed ?? true
  const host = options?.container || document.body
  const hostRect = fixed
    ? { left: 0, top: 0, width: window.innerWidth || 1280, height: window.innerHeight || 720 }
    : host.getBoundingClientRect()
  const width = Math.max(1, Math.ceil(hostRect.width))
  const height = Math.max(1, Math.ceil(hostRect.height))
  const dpr = Math.min(window.devicePixelRatio || 1, 2)

  const canvas = document.createElement('canvas')
  canvas.className = fixed ? 'wl-locale-particle-canvas' : 'wl-locale-particle-canvas is-local'
  canvas.setAttribute('aria-hidden', 'true')
  canvas.width = Math.round(width * dpr)
  canvas.height = Math.round(height * dpr)
  canvas.style.width = `${width}px`
  canvas.style.height = `${height}px`
  host.appendChild(canvas)

  const ctx = canvas.getContext('2d')
  if (!ctx) return { cancel: () => canvas.remove() }
  const scratch = document.createElement('canvas')
  const scratchCtx = scratch.getContext('2d', { willReadFrequently: true })
  const accentColor = resolvePrimaryColor()
  const particles = []
  const maxParticles = fixed ? 2600 : 760
  const perRegionBudget = Math.max(36, Math.min(340, Math.floor(maxParticles / Math.max(1, regions.length))))
  const spriteCache = new Map()
  const getSprite = (color) => {
    if (!spriteCache.has(color)) spriteCache.set(color, createSoftParticleSprite(color))
    return spriteCache.get(color)
  }
  getSprite(accentColor)

  for (const region of regions) {
    if (particles.length >= maxParticles) break
    const ox = region.oldRect.left - hostRect.left
    const oy = region.oldRect.top - hostRect.top
    const ow = Math.max(6, region.oldRect.width)
    const oh = Math.max(6, region.oldRect.height)
    const nx = region.newRect.left - hostRect.left
    const ny = region.newRect.top - hostRect.top
    const nw = Math.max(6, region.newRect.width)
    const nh = Math.max(6, region.newRect.height)
    const budget = Math.min(perRegionBudget, maxParticles - particles.length)

    const oldPts = scratchCtx ? sampleGlyphPoints(scratch, scratchCtx, region.oldText, ow, oh, region.font, region.fontSize, region.lineHeight, region.textAlign, budget) : []
    const newPts = scratchCtx ? sampleGlyphPoints(scratch, scratchCtx, region.newText, nw, nh, region.font, region.fontSize, region.lineHeight, region.textAlign, budget) : []
    const sortByFlow = (a, b) => (a.x * 0.72 + a.y * 0.28) - (b.x * 0.72 + b.y * 0.28)
    oldPts.sort(sortByFlow)
    newPts.sort(sortByFlow)

    const color = region.color || '#192522'
    getSprite(color)
    const totalCount = Math.min(budget, Math.max(oldPts.length, newPts.length))
    const spreadBase = Math.max(7, Math.min(22, region.fontSize * 0.78))

    for (let i = 0; i < totalCount && particles.length < maxParticles; i++) {
      const hasOld = i < oldPts.length
      const hasNew = i < newPts.length
      const oldP = hasOld ? oldPts[i] : oldPts[Math.floor((i / Math.max(1, totalCount)) * oldPts.length)]
      const newP = hasNew ? newPts[i] : newPts[Math.floor((i / Math.max(1, totalCount)) * newPts.length)]
      const seed = Math.sin((i + 1) * 12.9898 + region.delay * 0.41 + (oldP?.x || newP?.x || 0) * 0.13) * 43758.5453
      const r1 = seed - Math.floor(seed)
      const r2 = Math.abs(Math.sin(seed * 2.17))
      const r3 = Math.abs(Math.cos(seed * 3.11))
      const angle = r1 * Math.PI * 2
      const dist = spreadBase * (0.45 + r2 * 0.95)
      const vx = Math.cos(angle) * dist + (r3 - 0.35) * spreadBase * 0.45
      const vy = Math.sin(angle) * dist * 0.78 - spreadBase * (0.18 + r2 * 0.35)

      if (hasOld && hasNew) {
        particles.push({ mode: 'morph', sx: ox + oldP.x, sy: oy + oldP.y, tx: nx + newP.x, ty: ny + newP.y, vx, vy, swirlX: -Math.sin(angle) * spreadBase * 0.32, swirlY: Math.cos(angle) * spreadBase * 0.25, r: Math.max(0.85, Math.min(1.65, region.fontSize * 0.068)) * (0.8 + r2 * 0.5), wave: oldP.wave, delay: region.delay, color, accent: r1 > 0.86 })
      } else if (hasOld) {
        particles.push({ mode: 'dissolve', sx: ox + oldP.x, sy: oy + oldP.y, tx: ox + oldP.x + vx * 1.45, ty: oy + oldP.y + vy * 1.35, vx: vx * 0.5, vy: vy * 0.5, swirlX: -Math.sin(angle) * spreadBase * 0.28, swirlY: Math.cos(angle) * spreadBase * 0.22, r: Math.max(0.8, Math.min(1.5, region.fontSize * 0.062)) * (0.75 + r2 * 0.45), wave: oldP.wave, delay: region.delay, color, accent: r1 > 0.82 })
      } else if (hasNew) {
        particles.push({ mode: 'emerge', sx: nx + newP.x - vx * 1.35, sy: ny + newP.y - vy * 1.25, tx: nx + newP.x, ty: ny + newP.y, vx: vx * 0.45, vy: vy * 0.45, swirlX: Math.sin(angle) * spreadBase * 0.24, swirlY: -Math.cos(angle) * spreadBase * 0.2, r: Math.max(0.8, Math.min(1.55, region.fontSize * 0.064)) * (0.75 + r2 * 0.45), wave: newP.wave, delay: region.delay, color, accent: r1 > 0.84 })
      }
    }
  }

  let rafId = 0
  let cancelled = false
  const start = performance.now()
  const maxDelay = regions.reduce((acc, item) => Math.max(acc, item.delay), 0)
  const waveSpan = Math.round(duration * 0.22)
  const totalTime = duration + maxDelay + waveSpan + 80

  function frame(now) {
    if (cancelled) return
    const elapsed = now - start
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
    ctx.clearRect(0, 0, width, height)
    for (const p of particles) {
      const localElapsed = elapsed - p.delay - p.wave * waveSpan
      if (localElapsed < 0 || localElapsed > duration) continue
      const u = Math.min(1, Math.max(0, localElapsed / duration))
      const ease = u < 0.5 ? 4 * u * u * u : 1 - Math.pow(-2 * u + 2, 3) / 2
      const scatter = Math.sin(u * Math.PI)
      const swirl = Math.sin(u * Math.PI * 2) * 0.5 * scatter
      const x = p.sx + (p.tx - p.sx) * ease + p.vx * scatter + p.swirlX * swirl
      const y = p.sy + (p.ty - p.sy) * ease + p.vy * scatter + p.swirlY * swirl
      let alpha = 0
      if (p.mode === 'morph') alpha = u < 0.14 ? u / 0.14 : u < 0.78 ? 1 : Math.max(0, (1 - u) / 0.22)
      else if (p.mode === 'dissolve') alpha = u < 0.14 ? u / 0.14 : Math.max(0, 1 - (u - 0.14) / 0.62)
      else alpha = u < 0.22 ? 0 : u < 0.62 ? (u - 0.22) / 0.4 : Math.max(0, (1 - u) / 0.38)
      if (alpha <= 0.01) continue
      const sprite = getSprite(p.accent ? accentColor : p.color)
      if (sprite) {
        const blurSpread = p.r * (2.5 + scatter * 3.8)
        ctx.globalAlpha = alpha * (0.68 + (1 - scatter) * 0.26)
        ctx.drawImage(sprite, x - blurSpread, y - blurSpread, blurSpread * 2, blurSpread * 2)
      }
    }
    if (elapsed < totalTime) rafId = window.requestAnimationFrame(frame)
    else canvas.remove()
  }
  rafId = window.requestAnimationFrame(frame)
  return {
    cancel: () => {
      cancelled = true
      if (rafId) window.cancelAnimationFrame(rafId)
      canvas.remove()
    },
  }
}

function createStyledGhost(text, rect, style, options) {
  const ghost = document.createElement('span')
  ghost.className = options?.local ? 'wl-locale-ghost is-local' : 'wl-locale-ghost'
  ghost.textContent = text
  const offsetX = options?.local && options.containerRect ? options.containerRect.left : 0
  const offsetY = options?.local && options.containerRect ? options.containerRect.top : 0
  const s = ghost.style
  s.left = `${rect.left - offsetX}px`
  s.top = `${rect.top - offsetY}px`
  s.width = `${Math.ceil(rect.width) + 2}px`
  s.height = `${Math.ceil(rect.height) + 2}px`
  s.fontFamily = style.fontFamily
  s.fontSize = style.fontSize
  s.fontWeight = style.fontWeight
  s.fontStyle = style.fontStyle
  s.lineHeight = style.lineHeight
  s.letterSpacing = style.letterSpacing
  s.color = style.color
  s.textTransform = style.textTransform
  s.textAlign = style.textAlign
  s.whiteSpace = style.whiteSpace
  s.direction = style.direction
  return ghost
}

function splitGraphemes(text) {
  if (typeof Intl !== 'undefined' && 'Segmenter' in Intl) {
    try {
      const seg = new Intl.Segmenter(undefined, { granularity: 'grapheme' })
      return Array.from(seg.segment(text), (item) => item.segment)
    } catch { /* fallback */ }
  }
  return Array.from(text)
}

function playTypeDecode(el, targetText, duration, delay) {
  const targetChars = splitGraphemes(targetText)
  if (!targetChars.length || el.children.length > 0) return () => {}
  let rafId = 0
  let cancelled = false
  const start = performance.now() + delay
  function step(now) {
    if (cancelled || !el.isConnected) return
    const elapsed = now - start
    if (elapsed < 0) { rafId = window.requestAnimationFrame(step); return }
    const progress = Math.min(1, elapsed / Math.max(120, duration))
    const settled = Math.floor(progress * targetChars.length)
    let out = ''
    for (let i = 0; i < targetChars.length; i++) {
      const ch = targetChars[i]
      if (i < settled || /\s/.test(ch)) out += ch
      else if (i < settled + 4) out += DECODE_GLYPHS[Math.floor((elapsed * 0.045 + i * 7.3) % DECODE_GLYPHS.length)]
      else out += '·'
    }
    el.textContent = out
    if (progress < 1) rafId = window.requestAnimationFrame(step)
    else el.textContent = targetText
  }
  rafId = window.requestAnimationFrame(step)
  return () => {
    cancelled = true
    if (rafId) window.cancelAnimationFrame(rafId)
    if (el.isConnected) el.textContent = targetText
  }
}

function playWaveSplit(el, targetText, duration, delay) {
  const anims = []
  if (el.children.length > 0 || !targetText.trim()) return { anims, restore: () => {} }
  const chars = splitGraphemes(targetText)
  if (chars.length > 72) return { anims, restore: () => {} }
  const fragment = document.createDocumentFragment()
  const spans = []
  for (const ch of chars) {
    const span = document.createElement('span')
    span.className = 'wl-wave-char'
    span.textContent = ch === ' ' ? '\u00A0' : ch
    fragment.appendChild(span)
    spans.push(span)
  }
  el.textContent = ''
  el.appendChild(fragment)
  const charDur = Math.max(160, Math.round(duration * 0.68))
  const totalStagger = Math.max(40, Math.round(duration * 0.42))
  const stepDelay = spans.length > 1 ? totalStagger / (spans.length - 1) : 0
  for (let i = 0; i < spans.length; i++) {
    anims.push(spans[i].animate(
      [
        { opacity: 0, transform: 'translateY(6px) scale(0.92)', filter: 'blur(2.5px)' },
        { opacity: 1, transform: 'translateY(-1px) scale(1.01)', filter: 'blur(0px)', offset: 0.72 },
        { opacity: 1, transform: 'translateY(0px) scale(1)', filter: 'blur(0px)' },
      ],
      { duration: charDur, delay: delay + Math.round(i * stepDelay), easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
    ))
  }
  let restored = false
  return {
    anims,
    restore: () => {
      if (restored) return
      restored = true
      if (el.isConnected) el.textContent = targetText
    },
  }
}

export function playTextTransitionBatch(items, style, duration, options) {
  const animations = []
  const extraCancels = []
  let maxEnd = 0
  if (style === 'none' || !items.length || prefersReducedMotion() || typeof HTMLElement.prototype.animate !== 'function') {
    return { cancel: () => {}, maxEnd: 0 }
  }
  const fixed = options?.fixed ?? true
  const host = options?.container || document.body
  const containerRect = fixed ? null : host.getBoundingClientRect()
  let ghostLayer = null
  const ensureGhostLayer = () => {
    if (!fixed) return host
    if (!ghostLayer) {
      ghostLayer = document.createElement('div')
      ghostLayer.className = 'wl-locale-ghost-layer'
      ghostLayer.setAttribute('aria-hidden', 'true')
      document.body.appendChild(ghostLayer)
    }
    return ghostLayer
  }
  const localGhosts = []
  const animatedEls = new Set()

  const addGhost = (item) => {
    const layer = ensureGhostLayer()
    const ghost = createStyledGhost(item.oldText, item.oldRect, item.style, { containerRect, local: !fixed })
    layer.appendChild(ghost)
    if (!fixed) localGhosts.push(ghost)
    return ghost
  }

  if (style === 'wipe') {
    const eraseDur = Math.max(120, Math.round(duration * 0.7))
    const boxRevealDur = Math.max(140, Math.round(duration * 0.85))
    const revealOffset = Math.round(duration * 0.12)
    for (const item of items) {
      const delay = item.delay ?? 0
      const ghost = addGhost(item)
      animations.push(ghost.animate([
        { opacity: 1, clipPath: 'inset(-2px 0% -2px 0%)', filter: 'blur(0px)', transform: 'translateX(0px)' },
        { opacity: 0.35, clipPath: 'inset(-2px 0% -2px 58%)', filter: 'blur(1.4px)', transform: 'translateX(4px)', offset: 0.6 },
        { opacity: 0, clipPath: 'inset(-2px 0% -2px 100%)', filter: 'blur(2.8px)', transform: 'translateX(7px)' },
      ], { duration: eraseDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' }))
      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        const box = item.hasBox ?? hasVisibleBox(item.style)
        const revealDur = box ? boxRevealDur : duration
        const frames = box
          ? [{ opacity: 0.25, filter: 'blur(1.8px)' }, { opacity: 1, filter: 'blur(0px)' }]
          : [
              { opacity: 0, clipPath: 'inset(-2px 100% -2px 0%)', filter: 'blur(2.4px)', transform: 'translateX(-5px)' },
              { opacity: 0.9, clipPath: 'inset(-2px 20% -2px 0%)', filter: 'blur(0.6px)', transform: 'translateX(-1px)', offset: 0.65 },
              { opacity: 1, clipPath: 'inset(-2px 0% -2px 0%)', filter: 'blur(0px)', transform: 'translateX(0px)' },
            ]
        animations.push(item.el.animate(frames, { duration: revealDur, delay: delay + revealOffset, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' }))
        maxEnd = Math.max(maxEnd, delay + revealOffset + revealDur)
      }
    }
  } else if (style === 'dot-matrix') {
    const particleRegions = []
    const dissolveDur = Math.max(100, Math.round(duration * 0.34))
    const coalesceDur = Math.max(140, Math.round(duration * 0.56))
    const coalesceDelay = Math.round(duration * 0.44)
    for (const item of items) {
      const delay = item.delay ?? 0
      particleRegions.push({
        oldText: item.oldText, newText: item.newText, oldRect: item.oldRect, newRect: item.newRect,
        font: buildCanvasFont(item.style), fontSize: parseFloat(item.style.fontSize) || 14,
        lineHeight: resolveLineHeight(item.style), textAlign: item.style.textAlign || 'left',
        color: item.style.color || '#192522', delay,
      })
      const ghost = addGhost(item)
      animations.push(ghost.animate([
        { opacity: 1, filter: 'blur(0px)' },
        { opacity: 0.32, filter: 'blur(2.4px)', offset: 0.55 },
        { opacity: 0, filter: 'blur(5.5px)' },
      ], { duration: dissolveDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' }))
      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        animations.push(item.el.animate([
          { opacity: 0, filter: 'blur(6px)' },
          { opacity: 0.62, filter: 'blur(1.8px)', offset: 0.58 },
          { opacity: 1, filter: 'blur(0px)' },
        ], { duration: coalesceDur, delay: delay + coalesceDelay, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' }))
      }
    }
    extraCancels.push(playDotMatrixParticles(particleRegions, duration, { container: host, fixed }).cancel)
    maxEnd = Math.max(maxEnd, duration + Math.round(duration * 0.24) + 90)
  } else if (style === 'type-decode') {
    for (const item of items) {
      const delay = item.delay ?? 0
      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        extraCancels.push(playTypeDecode(item.el, item.newText, duration, delay))
        animations.push(item.el.animate([{ opacity: 0.52, filter: 'blur(0.6px)' }, { opacity: 1, filter: 'blur(0px)' }], { duration: Math.max(120, Math.round(duration * 0.7)), delay, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' }))
        maxEnd = Math.max(maxEnd, delay + duration)
      }
    }
  } else if (style === 'wave-split') {
    const outDur = Math.max(100, Math.round(duration * 0.44))
    for (const item of items) {
      const delay = item.delay ?? 0
      const ghost = addGhost(item)
      animations.push(ghost.animate([{ opacity: 1, transform: 'translateY(0px)', filter: 'blur(0px)' }, { opacity: 0, transform: 'translateY(-6px)', filter: 'blur(2.2px)' }], { duration: outDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' }))
      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        const wave = playWaveSplit(item.el, item.newText, duration, delay + Math.round(duration * 0.08))
        if (wave.anims.length) { animations.push(...wave.anims); extraCancels.push(wave.restore) }
        else animations.push(item.el.animate([{ opacity: 0, transform: 'translateY(6px)', filter: 'blur(2px)' }, { opacity: 1, transform: 'translateY(0px)', filter: 'blur(0px)' }], { duration, delay: delay + Math.round(duration * 0.1), easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' }))
        maxEnd = Math.max(maxEnd, delay + duration + 100)
      }
    }
  } else {
    const presets = {
      'blur-morph': {
        outRatio: 0.62, inRatio: 0.78, inOffset: 0.2,
        outFrames: [{ opacity: 1, filter: 'blur(0px)', transform: 'scale(1)' }, { opacity: 0, filter: 'blur(8.5px)', transform: 'scale(1.035)' }],
        inFrames: [{ opacity: 0, filter: 'blur(8px)', transform: 'scale(0.965)' }, { opacity: 1, filter: 'blur(0px)', transform: 'scale(1)' }],
      },
      'slide-roll': {
        outRatio: 0.56, inRatio: 0.78, inOffset: 0.16,
        outFrames: (h) => [{ opacity: 1, transform: 'translateY(0px)', filter: 'blur(0px)' }, { opacity: 0, transform: `translateY(-${h}px)`, filter: 'blur(2px)' }],
        inFrames: (h) => [{ opacity: 0, transform: `translateY(${h}px)`, filter: 'blur(2px)' }, { opacity: 1, transform: 'translateY(0px)', filter: 'blur(0px)' }],
      },
      'flip-3d': {
        outRatio: 0.5, inRatio: 0.68, inOffset: 0.24,
        outFrames: [{ opacity: 1, transform: 'perspective(420px) rotateX(0deg)' }, { opacity: 0, transform: 'perspective(420px) rotateX(82deg)' }],
        inFrames: [{ opacity: 0, transform: 'perspective(420px) rotateX(-82deg)' }, { opacity: 1, transform: 'perspective(420px) rotateX(0deg)' }],
      },
      'elastic-pop': {
        outRatio: 0.45, inRatio: 0.85, inOffset: 0.14,
        outFrames: [{ opacity: 1, transform: 'scale(1)' }, { opacity: 0, transform: 'scale(0.84)' }],
        inFrames: [{ opacity: 0, transform: 'scale(0.82)' }, { opacity: 1, transform: 'scale(1.045)', offset: 0.68 }, { opacity: 1, transform: 'scale(1)' }],
      },
      'glitch-shift': {
        outRatio: 0.46, inRatio: 0.72, inOffset: 0.18,
        outFrames: [
          { opacity: 1, transform: 'translateX(0px) skewX(0deg)', clipPath: 'inset(0% 0% 0% 0%)' },
          { opacity: 0.72, transform: 'translateX(6px) skewX(-6deg)', clipPath: 'inset(10% 0% 42% 0%)', offset: 0.45 },
          { opacity: 0, transform: 'translateX(-8px) skewX(8deg)', clipPath: 'inset(48% 0% 10% 0%)' },
        ],
        inFrames: [
          { opacity: 0, transform: 'translateX(-7px) skewX(6deg)', filter: 'blur(1.6px)' },
          { opacity: 0.85, transform: 'translateX(3px) skewX(-2deg)', filter: 'blur(0.4px)', offset: 0.58 },
          { opacity: 1, transform: 'translateX(0px) skewX(0deg)', filter: 'blur(0px)' },
        ],
      },
      fade: {
        outRatio: 0.56, inRatio: 1, inOffset: 0.12,
        outFrames: [{ opacity: 1, filter: 'blur(0px)' }, { opacity: 0, filter: 'blur(1.2px)' }],
        inFrames: [{ opacity: 0, filter: 'blur(1.2px)' }, { opacity: 1, filter: 'blur(0px)' }],
      },
    }
    const spec = presets[style] || presets.fade
    const outDur = Math.max(100, Math.round(duration * spec.outRatio))
    const inDur = Math.max(130, Math.round(duration * spec.inRatio))
    const inDelay = Math.round(duration * spec.inOffset)
    for (const item of items) {
      const delay = item.delay ?? 0
      const shift = Math.max(10, Math.min(22, Math.round(item.oldRect.height * 0.65)))
      const ghost = addGhost(item)
      const outF = typeof spec.outFrames === 'function' ? spec.outFrames(shift) : spec.outFrames
      const inF = typeof spec.inFrames === 'function' ? spec.inFrames(shift) : spec.inFrames
      animations.push(ghost.animate(outF, { duration: outDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' }))
      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        animations.push(item.el.animate(inF, { duration: inDur, delay: delay + inDelay, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' }))
        maxEnd = Math.max(maxEnd, delay + inDelay + inDur)
      }
    }
  }

  let cleaned = false
  return {
    maxEnd,
    cancel: () => {
      if (cleaned) return
      cleaned = true
      for (const a of animations) { try { a.cancel() } catch {} }
      for (const fn of extraCancels) { try { fn() } catch {} }
      for (const g of localGhosts) g.remove()
      ghostLayer?.remove()
    },
  }
}

export function playTextTransitionOnElement(el, nextText, style, duration, options = {}) {
  const oldText = el.textContent || ''
  if (oldText === nextText) return () => {}
  if (prefersReducedMotion() || style === 'none' || document.documentElement.dataset.localeTransitioning === 'true') {
    el.textContent = nextText
    return () => {}
  }
  const oldRect = el.getBoundingClientRect()
  const computed = window.getComputedStyle(el)
  const flipScope = options.flipContainer || el.parentElement
  const layoutBefore = motionState.layoutEnabled && motionState.layoutStyle !== 'none' && flipScope
    ? captureLayoutSnapshot(flipScope)
    : new Map()

  el.textContent = nextText
  const newRect = el.getBoundingClientRect()
  const flipAnims = layoutBefore.size ? animateLayoutFlip(layoutBefore, motionState.layoutDuration, { root: flipScope }) : []
  const runner = playTextTransitionBatch([{
    el, oldText, newText: nextText, oldRect, newRect, style: computed, delay: 0, hasBox: false,
  }], style, duration, { container: options.container, fixed: options.fixed ?? true })

  const maxEnd = Math.max(runner.maxEnd, flipAnims.length ? motionState.layoutDuration : 0)
  const timer = window.setTimeout(() => {
    runner.cancel()
    for (const a of flipAnims) { try { a.cancel() } catch {} }
  }, maxEnd + 80)

  return () => {
    window.clearTimeout(timer)
    runner.cancel()
    for (const a of flipAnims) { try { a.cancel() } catch {} }
  }
}

/* ============================================================================
   Full-page Locale Transition (TreeWalker + FLIP)
   ============================================================================ */
let localeCancel = null
let localeTimer = 0

export function animateLocaleSwitch(commitLocaleDom) {
  if (localeTimer) { clearTimeout(localeTimer); localeTimer = 0 }
  localeCancel?.()
  localeCancel = null

  const style = motionState.localeTextStyle
  const runText = style !== 'none'
  const runLayout = motionState.layoutEnabled && motionState.layoutStyle !== 'none'
  if (prefersReducedMotion() || (!runText && !runLayout) || typeof HTMLElement.prototype.animate !== 'function') {
    commitLocaleDom()
    return
  }

  const snapshots = []
  if (runText && typeof document.createTreeWalker === 'function') {
    const range = document.createRange()
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
    const vw = window.innerWidth || 0
    const vh = window.innerHeight || 0
    let node = walker.nextNode()
    while (node) {
      const parent = node.parentElement
      const text = node.data
      if (text.trim() && parent && !parent.closest('script, style, svg, [hidden], .wl-locale-popover, .wl-palette-popover, .wl-tooltip-float, .wl-locale-ghost-layer')) {
        range.selectNodeContents(node)
        const rect = range.getBoundingClientRect()
        if (rect.width >= 1 && rect.height >= 1 && rect.bottom >= 0 && rect.top <= vh && rect.right >= 0 && rect.left <= vw) {
          const computed = window.getComputedStyle(parent)
          if (computed.visibility !== 'hidden' && parseFloat(computed.opacity || '1') > 0.05) {
            snapshots.push({ node, parent, oldText: text, oldParentText: parent.textContent || '', rect, style: computed })
          }
        }
      }
      node = walker.nextNode()
    }
  }

  const layoutBefore = runLayout ? captureLayoutSnapshot() : new Map()
  document.documentElement.dataset.localeTransitioning = 'true'
  commitLocaleDom()

  const textItems = []
  if (runText && snapshots.length) {
    const range = document.createRange()
    for (const entry of snapshots) {
      if (textItems.length >= 120) break
      const changed = entry.node.isConnected
        ? entry.node.data !== entry.oldText
        : entry.parent.isConnected && (entry.parent.textContent || '') !== entry.oldParentText
      if (!changed) continue
      const newText = entry.node.isConnected ? entry.node.data : (entry.parent.textContent || '')
      let newRect = entry.rect
      if (entry.node.isConnected) {
        range.selectNodeContents(entry.node)
        const r = range.getBoundingClientRect()
        if (r.width >= 1 && r.height >= 1) newRect = r
      } else if (entry.parent.isConnected) {
        newRect = entry.parent.getBoundingClientRect()
      }
      textItems.push({
        el: entry.parent,
        oldText: entry.oldText,
        newText,
        oldRect: entry.rect,
        newRect,
        style: entry.style,
        delay: Math.round(Math.min(Math.max(0, entry.rect.top) * 0.05, 85)),
        hasBox: hasVisibleBox(entry.style),
      })
    }
  }

  const flipAnims = runLayout && layoutBefore.size ? animateLayoutFlip(layoutBefore, motionState.layoutDuration) : []
  const runner = textItems.length ? playTextTransitionBatch(textItems, style, motionState.textDuration, { fixed: true }) : null
  const maxEnd = Math.max(flipAnims.length ? motionState.layoutDuration : 0, runner?.maxEnd || 0)

  localeCancel = () => {
    runner?.cancel()
    for (const a of flipAnims) { try { a.cancel() } catch {} }
    delete document.documentElement.dataset.localeTransitioning
  }

  if (maxEnd <= 0) {
    localeCancel()
    localeCancel = null
    return
  }

  localeTimer = window.setTimeout(() => {
    localeCancel?.()
    localeCancel = null
    localeTimer = 0
  }, maxEnd + 90)
}

/* ============================================================================
   Popover Open/Close Motion (matching web .wl-popover-* transitions)
   ============================================================================ */
const popoverAnims = new WeakMap()

export function openPopoverAnimated(pop) {
  if (!pop) return
  popoverAnims.get(pop)?.cancel()
  popoverAnims.delete(pop)
  pop.hidden = false
  if (prefersReducedMotion() || motionState.uiStyle === 'none' || typeof pop.animate !== 'function') return
  const dropUp = pop.classList.contains('is-dropup')
  const yStart = dropUp ? 6 : -6
  const anim = pop.animate(
    [
      { opacity: 0, transform: `translateY(${yStart}px) scale(0.96)` },
      { opacity: 1, transform: 'translateY(0px) scale(1)' },
    ],
    {
      duration: Math.min(240, Math.max(130, motionState.uiDuration)),
      easing: getLayoutEasing(),
    },
  )
  popoverAnims.set(pop, anim)
  anim.onfinish = () => { if (popoverAnims.get(pop) === anim) popoverAnims.delete(pop) }
}

export function closePopoverAnimated(pop) {
  if (!pop || pop.hidden) return
  popoverAnims.get(pop)?.cancel()
  popoverAnims.delete(pop)
  if (prefersReducedMotion() || motionState.uiStyle === 'none' || typeof pop.animate !== 'function') {
    pop.hidden = true
    return
  }
  const dropUp = pop.classList.contains('is-dropup')
  const yEnd = dropUp ? 6 : -6
  const anim = pop.animate(
    [
      { opacity: 1, transform: 'translateY(0px) scale(1)' },
      { opacity: 0, transform: `translateY(${yEnd}px) scale(0.96)` },
    ],
    {
      duration: Math.min(180, Math.max(100, Math.round(motionState.uiDuration * 0.72))),
      easing: 'cubic-bezier(0.4, 0, 0.2, 1)',
      fill: 'forwards',
    },
  )
  popoverAnims.set(pop, anim)
  anim.onfinish = () => {
    if (popoverAnims.get(pop) === anim) {
      popoverAnims.delete(pop)
      pop.hidden = true
    }
    anim.cancel()
  }
}

/* ============================================================================
   Input Per-Character Typing, Clear, Stepper Roll & Password Toggle Motion
   (port of web/src/utils/inputMotion.ts)
   ============================================================================ */
let inputMeasureCanvas = null
let inputMeasureCtx = null

function getInputMeasureCtx() {
  if (!inputMeasureCanvas) {
    inputMeasureCanvas = document.createElement('canvas')
    try { inputMeasureCtx = inputMeasureCanvas.getContext('2d') } catch { inputMeasureCtx = null }
  }
  return inputMeasureCtx
}

function canAnimateInput() {
  return !prefersReducedMotion() && motionState.uiStyle !== 'none' && typeof HTMLElement.prototype.animate === 'function'
}

function measureInputWidth(text, style) {
  if (!text) return 0
  const ctx = getInputMeasureCtx()
  const ls = parseFloat(style.letterSpacing) || 0
  const chars = Array.from(text)
  if (!ctx) return chars.length * ((parseFloat(style.fontSize) || 13) * 0.58 + ls)
  const fs = style.fontStyle && style.fontStyle !== 'normal' ? `${style.fontStyle} ` : ''
  ctx.font = `${fs}${style.fontWeight || '400'} ${style.fontSize || '13px'} ${style.fontFamily || 'sans-serif'}`
  return ctx.measureText(text).width + Math.max(0, chars.length - 1) * ls
}

function resolveInputWrapBg(inputEl) {
  const wrap = inputEl.closest('.wl-input-wrap')
  if (wrap) {
    const bg = window.getComputedStyle(wrap).backgroundColor
    if (bg && bg !== 'transparent' && bg !== 'rgba(0, 0, 0, 0)') return bg
  }
  return 'var(--wl-control-bg)'
}

function copyInputTypeStyle(el, style) {
  el.style.fontFamily = style.fontFamily
  el.style.fontSize = style.fontSize
  el.style.fontWeight = style.fontWeight
  el.style.fontStyle = style.fontStyle
  el.style.letterSpacing = style.letterSpacing
  el.style.lineHeight = style.lineHeight
  el.style.fontVariantNumeric = style.fontVariantNumeric || 'tabular-nums'
  el.style.color = style.color
}

export function animateInputEdit(inputEl, fxLayer, prevRaw, nextRaw, options) {
  if (!inputEl || !fxLayer || prevRaw === nextRaw || !canAnimateInput()) return
  const masked = Boolean(options?.masked)
  const prevChars = Array.from(prevRaw)
  const nextChars = Array.from(nextRaw)
  let prefixLen = 0
  const minLen = Math.min(prevChars.length, nextChars.length)
  while (prefixLen < minLen && prevChars[prefixLen] === nextChars[prefixLen]) prefixLen++
  let prevEnd = prevChars.length
  let nextEnd = nextChars.length
  while (prevEnd > prefixLen && nextEnd > prefixLen && prevChars[prevEnd - 1] === nextChars[nextEnd - 1]) {
    prevEnd--
    nextEnd--
  }
  const deletedChars = prevChars.slice(prefixLen, prevEnd)
  const insertedChars = nextChars.slice(prefixLen, nextEnd)
  if (!deletedChars.length && !insertedChars.length) return

  const style = window.getComputedStyle(inputEl)
  const padLeft = parseFloat(style.paddingLeft) || 0
  const scrollLeft = inputEl.scrollLeft || 0
  const viewWidth = inputEl.clientWidth || 0
  const bgColor = resolveInputWrapBg(inputEl)
  const baseDur = Math.min(185, Math.max(110, Math.round(motionState.uiDuration * 0.72)))

  while (fxLayer.childElementCount > 24) fxLayer.firstElementChild?.remove()

  const prefixText = masked ? '•'.repeat(prefixLen) : nextChars.slice(0, prefixLen).join('')
  const baseX = padLeft + measureInputWidth(prefixText, style) - scrollLeft

  if (deletedChars.length > 0) {
    if (deletedChars.length <= 8) {
      let cursorX = baseX
      const delDur = Math.min(170, Math.max(105, Math.round(baseDur * 0.92)))
      deletedChars.forEach((ch, idx) => {
        const displayCh = masked ? '•' : ch
        const chW = measureInputWidth(displayCh, style)
        if (cursorX + chW >= -8 && cursorX <= viewWidth + 8) {
          const span = document.createElement('span')
          span.className = 'wl-input-fx-char'
          span.textContent = displayCh
          copyInputTypeStyle(span, style)
          span.style.left = `${cursorX}px`
          fxLayer.appendChild(span)
          const anim = span.animate(
            [
              { opacity: 0.92, transform: 'translateY(-50%) scale(1)', filter: 'blur(0px)' },
              { opacity: 0, transform: 'translateY(calc(-50% - 7px)) scale(0.76)', filter: 'blur(1.8px)' },
            ],
            { duration: delDur, delay: idx * 14, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
          )
          anim.onfinish = () => span.remove()
          anim.oncancel = () => span.remove()
        }
        cursorX += chW
      })
    } else {
      const span = document.createElement('span')
      span.className = 'wl-input-fx-ghost'
      span.textContent = masked ? '•'.repeat(deletedChars.length) : deletedChars.join('')
      copyInputTypeStyle(span, style)
      span.style.left = `${Math.max(0, baseX)}px`
      fxLayer.appendChild(span)
      const anim = span.animate(
        [
          { opacity: 0.85, transform: 'translateY(-50%)', filter: 'blur(0px)' },
          { opacity: 0, transform: 'translateY(calc(-50% - 6px))', filter: 'blur(2px)' },
        ],
        { duration: Math.min(190, Math.max(120, baseDur)), easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
      )
      anim.onfinish = () => span.remove()
      anim.oncancel = () => span.remove()
    }
  }

  if (insertedChars.length > 0 && insertedChars.length <= 12) {
    let cursorX = baseX
    insertedChars.forEach((ch, idx) => {
      const displayCh = masked ? '•' : ch
      const chW = measureInputWidth(displayCh, style)
      if (cursorX + chW >= 0 && cursorX <= viewWidth + 4) {
        const cover = document.createElement('span')
        cover.className = 'wl-input-fx-cover'
        cover.style.left = `${Math.max(0, cursorX - 0.5)}px`
        cover.style.width = `${Math.ceil(chW) + 1.5}px`
        cover.style.background = bgColor

        const span = document.createElement('span')
        span.className = 'wl-input-fx-char'
        span.textContent = displayCh
        copyInputTypeStyle(span, style)
        span.style.left = `${cursorX}px`

        fxLayer.appendChild(cover)
        fxLayer.appendChild(span)

        const anim = span.animate(
          [
            { opacity: 0, transform: 'translateY(calc(-50% + 5px)) scale(0.8)', filter: 'blur(1.2px)' },
            { opacity: 1, transform: 'translateY(calc(-50% - 0.8px)) scale(1.03)', filter: 'blur(0px)', offset: 0.72 },
            { opacity: 1, transform: 'translateY(-50%) scale(1)', filter: 'blur(0px)' },
          ],
          { duration: baseDur, delay: idx * 18, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
        )
        const cleanup = () => { cover.remove(); span.remove() }
        anim.onfinish = cleanup
        anim.oncancel = cleanup
      }
      cursorX += chW
    })
  }
}

export function animateInputClear(inputEl, fxLayer, prevRaw, options) {
  if (!inputEl || !fxLayer || !prevRaw || !canAnimateInput()) return
  const style = window.getComputedStyle(inputEl)
  const padLeft = parseFloat(style.paddingLeft) || 0
  const scrollLeft = inputEl.scrollLeft || 0
  const dur = Math.min(240, Math.max(140, Math.round(motionState.uiDuration * 0.92)))
  fxLayer.innerHTML = ''
  const ghost = document.createElement('span')
  ghost.className = 'wl-input-fx-ghost'
  ghost.textContent = options?.masked ? '•'.repeat(Array.from(prevRaw).length) : prevRaw
  copyInputTypeStyle(ghost, style)
  ghost.style.left = `${padLeft - scrollLeft}px`
  fxLayer.appendChild(ghost)
  const anim = ghost.animate(
    [
      { opacity: 1, transform: 'translateY(-50%) translateX(0px)', filter: 'blur(0px)', clipPath: 'inset(-2px 0% -2px 0%)' },
      { opacity: 0.45, transform: 'translateY(-50%) translateX(-5px)', filter: 'blur(1.4px)', clipPath: 'inset(-2px 55% -2px 0%)', offset: 0.58 },
      { opacity: 0, transform: 'translateY(-50%) translateX(-10px)', filter: 'blur(2.6px)', clipPath: 'inset(-2px 100% -2px 0%)' },
    ],
    { duration: dur, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
  )
  anim.onfinish = () => ghost.remove()
  anim.oncancel = () => ghost.remove()
}

export function animateInputStep(inputEl, fxLayer, prevRaw, nextRaw, direction) {
  if (!inputEl || !fxLayer || prevRaw === nextRaw || !canAnimateInput()) return
  const style = window.getComputedStyle(inputEl)
  const padLeft = parseFloat(style.paddingLeft) || 0
  const bgColor = resolveInputWrapBg(inputEl)
  const dur = Math.min(230, Math.max(135, Math.round(motionState.uiDuration * 0.88)))
  const shift = 11

  fxLayer.innerHTML = ''
  const cover = document.createElement('span')
  cover.className = 'wl-input-fx-cover'
  cover.style.left = '0px'
  cover.style.right = '0px'
  cover.style.background = bgColor

  const oldGhost = document.createElement('span')
  oldGhost.className = 'wl-input-fx-ghost'
  oldGhost.textContent = prevRaw
  copyInputTypeStyle(oldGhost, style)
  oldGhost.style.left = `${padLeft}px`

  const newGhost = document.createElement('span')
  newGhost.className = 'wl-input-fx-ghost'
  newGhost.textContent = nextRaw
  copyInputTypeStyle(newGhost, style)
  newGhost.style.left = `${padLeft}px`

  fxLayer.appendChild(cover)
  fxLayer.appendChild(oldGhost)
  fxLayer.appendChild(newGhost)

  const outOffset = direction > 0 ? -shift : shift
  const inOffset = direction > 0 ? shift : -shift

  oldGhost.animate(
    [
      { opacity: 1, transform: 'translateY(-50%)', filter: 'blur(0px)' },
      { opacity: 0, transform: `translateY(calc(-50% + ${outOffset}px))`, filter: 'blur(1.8px)' },
    ],
    { duration: Math.round(dur * 0.72), easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
  )

  const inAnim = newGhost.animate(
    [
      { opacity: 0, transform: `translateY(calc(-50% + ${inOffset}px))`, filter: 'blur(1.8px)' },
      { opacity: 1, transform: 'translateY(-50%)', filter: 'blur(0px)' },
    ],
    { duration: dur, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'forwards' },
  )
  const cleanup = () => { cover.remove(); oldGhost.remove(); newGhost.remove() }
  inAnim.onfinish = cleanup
  inAnim.oncancel = cleanup
}

export function animatePasswordToggle(inputEl, toVisible) {
  if (!inputEl || !inputEl.value || !canAnimateInput()) return
  const dur = Math.min(240, Math.max(140, Math.round(motionState.iconDuration * 1.05)))
  const yStart = toVisible ? 3 : -3
  inputEl.animate(
    [
      { opacity: 0.28, filter: 'blur(3.2px)', transform: `translateY(${yStart}px)` },
      { opacity: 1, filter: 'blur(0px)', transform: 'translateY(0px)' },
    ],
    { duration: dur, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' },
  )
}
