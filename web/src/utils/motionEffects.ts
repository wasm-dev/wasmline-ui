import { getLayoutEasing, type TextMotionStyle } from '../stores/motion'

export interface TextTransitionItem {
  el: HTMLElement
  oldText: string
  newText: string
  oldRect: DOMRect
  newRect: DOMRect
  style: CSSStyleDeclaration
  delay?: number
  hasBox?: boolean
}

export interface ParticleRegion {
  oldText: string
  newText: string
  oldRect: DOMRect
  newRect: DOMRect
  font: string
  fontSize: number
  lineHeight: number
  textAlign: string
  color: string
  delay: number
}

interface GlyphSamplePoint {
  x: number
  y: number
  wave: number
}

interface GlyphParticle {
  mode: 'morph' | 'dissolve' | 'emerge'
  sx: number
  sy: number
  tx: number
  ty: number
  vx: number
  vy: number
  swirlX: number
  swirlY: number
  r: number
  wave: number
  delay: number
  color: string
  accent: boolean
}

const LAYOUT_SELECTOR = [
  '.wl-btn',
  '.wl-badge',
  '.wl-palette-trigger',
  '.wl-update-trigger',
  '.wl-locale-trigger',
  '.wl-tone-toggle',
  '.wl-about-trigger',
  '.wl-breadcrumb',
  '.wl-breadcrumb-group',
  '.wl-breadcrumb-parent',
  '.wl-breadcrumb-sep',
  '.wl-breadcrumb-current',
  '.wl-page-header',
  '.wl-page-actions',
  '.wl-page-actions > *',
  '.wl-section-head',
  '.wl-section-head > *',
  '.wl-form-section',
  '.wl-form-actions',
  '.wl-form-actions > *',
  '.wl-toolbar',
  '.wl-toolbar > *',
  '.wl-filter-bar > *',
  '.wl-btn-row > *',
  '.wl-row > *',
  '.wl-spread > *',
  '.wl-batch-toggle',
  '.wl-workflow-summary',
  '.wl-workflow-step',
  '.wl-kpi-card',
  '.wl-shortcut-card',
  '.wl-check-card',
  '.wl-card',
  '.wl-panel',
  '.wl-info-box',
  '.wl-cleanup-item',
  '.wl-motion-panel',
  '.wl-custom-palette-bar',
  '.wl-custom-color-chip',
  '.wl-palette-card',
  '.wl-field',
  '.wl-kv dt',
  '.wl-kv dd',
  '.wl-vtabs-tab',
  '.wl-vtabs-count',
].join(', ')

const WIDTH_ANIMATED_SELECTOR = [
  '.wl-btn',
  '.wl-badge',
  '.wl-palette-trigger',
  '.wl-update-trigger',
  '.wl-check-card',
  '.wl-workflow-step',
  '.wl-custom-color-chip',
  '.wl-batch-toggle',
].join(', ')

const HEIGHT_ANIMATED_SELECTOR = [
  '.wl-card',
  '.wl-panel',
  '.wl-form-section',
  '.wl-motion-panel',
  '.wl-info-box',
  '.wl-cleanup-item',
  '.wl-custom-palette-bar',
  '.wl-workflow-summary',
].join(', ')

const DECODE_GLYPHS = '0123456789ABCDEFabcdef<>/_-·•◦▪▫'

function supportsIndividualTranslate(): boolean {
  return typeof CSS !== 'undefined' && typeof CSS.supports === 'function' && CSS.supports('translate', '1px 1px')
}

export function prefersReducedMotion(): boolean {
  return typeof window !== 'undefined'
    && typeof window.matchMedia === 'function'
    && window.matchMedia('(prefers-reduced-motion: reduce)').matches
}

export function hasVisibleBox(style: CSSStyleDeclaration): boolean {
  const bg = style.backgroundColor
  if (bg && bg !== 'transparent' && bg !== 'rgba(0, 0, 0, 0)') return true
  const borders = [style.borderTopWidth, style.borderRightWidth, style.borderBottomWidth, style.borderLeftWidth]
  if (borders.some((width) => parseFloat(width) > 0)) return true
  if (style.boxShadow && style.boxShadow !== 'none') return true
  return false
}

export function captureLayoutSnapshot(root?: HTMLElement | null): Map<HTMLElement, DOMRect> {
  const map = new Map<HTMLElement, DOMRect>()
  if (typeof document === 'undefined' || typeof window === 'undefined') return map
  const scope = root || document.getElementById('app') || document.body
  if (!scope) return map
  const vw = window.innerWidth || 0
  const vh = window.innerHeight || 0
  const nodes = scope.querySelectorAll<HTMLElement>(LAYOUT_SELECTOR)
  for (const el of nodes) {
    if (el.closest('[hidden], .wl-locale-popover, .wl-palette-popover, .wl-tooltip-float, .wl-locale-ghost-layer')) continue
    const rect = el.getBoundingClientRect()
    if (rect.width < 1 || rect.height < 1) continue
    if (rect.bottom < -60 || rect.top > vh + 60 || rect.right < -60 || rect.left > vw + 60) continue
    map.set(el, rect)
  }
  return map
}

export function animateLayoutFlip(
  before: Map<HTMLElement, DOMRect>,
  duration: number,
  options?: { root?: HTMLElement | null },
): Animation[] {
  const animations: Animation[] = []
  if (!before.size || duration <= 1 || typeof HTMLElement === 'undefined' || typeof HTMLElement.prototype.animate !== 'function') {
    return animations
  }

  const useTranslateProp = supportsIndividualTranslate()
  const deltas = new Map<HTMLElement, { dx: number; dy: number; oldRect: DOMRect; nextRect: DOMRect }>()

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
    // Subtract nearest animated ancestor position delta so nested children never double-shift.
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

    const fromFrame: Keyframe = {}
    const toFrame: Keyframe = {}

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

    const anim = el.animate([fromFrame, toFrame], {
      duration,
      easing: getLayoutEasing(),
      composite: !useTranslateProp && hasPosShift ? 'add' : 'replace',
    })
    animations.push(anim)
  }

  return animations
}

function resolvePrimaryColor(): string {
  if (typeof window === 'undefined' || typeof document === 'undefined') return '#0E7471'
  return window.getComputedStyle(document.documentElement).getPropertyValue('--wl-primary').trim() || '#0E7471'
}

function buildCanvasFont(style: CSSStyleDeclaration): string {
  const fontStyle = style.fontStyle && style.fontStyle !== 'normal' ? `${style.fontStyle} ` : ''
  const fontWeight = style.fontWeight || '400'
  const fontSize = style.fontSize || '14px'
  const fontFamily = style.fontFamily || 'sans-serif'
  return `${fontStyle}${fontWeight} ${fontSize} ${fontFamily}`
}

function resolveLineHeight(style: CSSStyleDeclaration): number {
  const fontSize = parseFloat(style.fontSize) || 14
  const parsed = parseFloat(style.lineHeight)
  return Number.isFinite(parsed) && parsed > 0 ? parsed : Math.round(fontSize * 1.38)
}

function wrapTextLines(ctx: CanvasRenderingContext2D, text: string, maxWidth: number): string[] {
  const cleaned = text.replace(/\s+/g, ' ').trim()
  if (!cleaned) return []
  if (maxWidth <= 0 || ctx.measureText(cleaned).width <= maxWidth + 2) {
    return [cleaned]
  }
  const lines: string[] = []
  let current = ''
  // Split cleanly on whitespace or CJK boundaries.
  const tokens = cleaned.match(/(\S+\s*|.)/gu) || Array.from(cleaned)
  for (const token of tokens) {
    const candidate = current + token
    if (current && ctx.measureText(candidate.trimEnd()).width > maxWidth + 2) {
      lines.push(current.trimEnd())
      current = token.trimStart()
      // Handle single very long word by char wrapping.
      if (ctx.measureText(current).width > maxWidth + 2) {
        let piece = ''
        for (const ch of Array.from(current)) {
          if (piece && ctx.measureText(piece + ch).width > maxWidth + 2) {
            lines.push(piece)
            piece = ch
          } else {
            piece += ch
          }
        }
        current = piece
      }
    } else {
      current = candidate
    }
  }
  if (current.trim()) lines.push(current.trimEnd())
  return lines.slice(0, 6)
}

function sampleGlyphPoints(
  scratch: HTMLCanvasElement,
  scratchCtx: CanvasRenderingContext2D,
  text: string,
  width: number,
  height: number,
  font: string,
  fontSize: number,
  lineHeight: number,
  textAlign: string,
  maxPoints: number,
): GlyphSamplePoint[] {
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

  const totalTextHeight = lines.length * lineHeight
  const startY = Math.max(0, (height - totalTextHeight) * 0.35)

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    const metricsW = scratchCtx.measureText(line).width
    let drawX = 0
    if (textAlign === 'center') drawX = Math.max(0, (width - metricsW) / 2)
    else if (textAlign === 'right' || textAlign === 'end') drawX = Math.max(0, width - metricsW)
    const drawY = startY + i * lineHeight + Math.max(0, (lineHeight - fontSize) * 0.35)
    scratchCtx.fillText(line, drawX, drawY)
  }

  let data: Uint8ClampedArray
  try {
    data = scratchCtx.getImageData(0, 0, cw, ch).data
  } catch {
    return []
  }

  // First pass with fine step, then downsample evenly to maxPoints so strokes stay evenly outlined.
  const baseStep = Math.max(2, Math.round(scale * (fontSize >= 22 ? 2.4 : 1.75)))
  const raw: GlyphSamplePoint[] = []
  for (let py = 0; py < ch; py += baseStep) {
    for (let px = 0; px < cw; px += baseStep) {
      const alpha = data[(py * cw + px) * 4 + 3]
      if (alpha >= 64) {
        const lx = px / scale
        const ly = py / scale
        raw.push({
          x: lx,
          y: ly,
          wave: Math.min(1, Math.max(0, lx / Math.max(1, width))),
        })
      }
    }
  }

  if (raw.length <= maxPoints) return raw

  const sampled: GlyphSamplePoint[] = []
  const stride = raw.length / maxPoints
  for (let i = 0; i < maxPoints; i++) {
    sampled.push(raw[Math.floor(i * stride)])
  }
  return sampled
}

function fallbackLatticePoints(width: number, height: number, count: number): GlyphSamplePoint[] {
  const pts: GlyphSamplePoint[] = []
  const cols = Math.max(3, Math.round(Math.sqrt(count * (width / Math.max(1, height)))))
  const rows = Math.max(2, Math.ceil(count / cols))
  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      if (pts.length >= count) break
      const x = ((c + 0.5) / cols) * width
      const y = ((r + 0.5) / rows) * height
      pts.push({ x, y, wave: x / Math.max(1, width) })
    }
  }
  return pts
}

function createSoftParticleSprite(color: string): HTMLCanvasElement | null {
  if (typeof document === 'undefined') return null
  const sprite = document.createElement('canvas')
  const size = 28
  sprite.width = size
  sprite.height = size
  const sctx = typeof sprite.getContext === 'function' ? sprite.getContext('2d') : null
  if (!sctx) return null
  const half = size / 2
  // Layered soft discs preserve any CSS color string cleanly without RGB parsing.
  sctx.clearRect(0, 0, size, size)
  sctx.globalAlpha = 0.92
  sctx.fillStyle = color
  sctx.beginPath()
  sctx.arc(half, half, half * 0.24, 0, Math.PI * 2)
  sctx.fill()

  sctx.globalAlpha = 0.34
  sctx.beginPath()
  sctx.arc(half, half, half * 0.52, 0, Math.PI * 2)
  sctx.fill()

  sctx.globalAlpha = 0.14
  sctx.beginPath()
  sctx.arc(half, half, half * 0.82, 0, Math.PI * 2)
  sctx.fill()

  sctx.globalAlpha = 0.05
  sctx.beginPath()
  sctx.arc(half, half, half, 0, Math.PI * 2)
  sctx.fill()

  return sprite
}

export function playDotMatrixParticles(
  regions: ParticleRegion[],
  duration: number,
  options?: { container?: HTMLElement | null; fixed?: boolean },
): { cancel: () => void; canvas: HTMLCanvasElement | null } {
  if (typeof document === 'undefined' || typeof window === 'undefined' || !regions.length) {
    return { cancel: () => {}, canvas: null }
  }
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

  const ctx = typeof canvas.getContext === 'function' ? canvas.getContext('2d') : null
  if (!ctx) {
    return {
      canvas,
      cancel: () => { canvas.remove() },
    }
  }

  const scratch = document.createElement('canvas')
  const scratchCtx = typeof scratch.getContext === 'function' ? scratch.getContext('2d', { willReadFrequently: true }) : null

  const accentColor = resolvePrimaryColor()
  const particles: GlyphParticle[] = []
  const maxParticles = fixed ? 2600 : 760
  const perRegionBudget = Math.max(36, Math.min(340, Math.floor(maxParticles / Math.max(1, regions.length))))

  const spriteCache = new Map<string, HTMLCanvasElement | null>()
  const getSprite = (color: string) => {
    if (!spriteCache.has(color)) spriteCache.set(color, createSoftParticleSprite(color))
    return spriteCache.get(color) || null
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
    let oldPts: GlyphSamplePoint[] = []
    let newPts: GlyphSamplePoint[] = []

    if (scratchCtx) {
      oldPts = sampleGlyphPoints(scratch, scratchCtx, region.oldText, ow, oh, region.font, region.fontSize, region.lineHeight, region.textAlign, budget)
      newPts = sampleGlyphPoints(scratch, scratchCtx, region.newText, nw, nh, region.font, region.fontSize, region.lineHeight, region.textAlign, budget)
    }

    if (!oldPts.length && region.oldText.trim()) oldPts = fallbackLatticePoints(ow, oh, Math.min(28, budget))
    if (!newPts.length && region.newText.trim()) newPts = fallbackLatticePoints(nw, nh, Math.min(28, budget))

    // Spatial sort so nearby strokes smoothly flow into nearby strokes of the target text.
    const sortByFlow = (a: GlyphSamplePoint, b: GlyphSamplePoint) => (a.x * 0.72 + a.y * 0.28) - (b.x * 0.72 + b.y * 0.28)
    oldPts.sort(sortByFlow)
    newPts.sort(sortByFlow)

    const color = region.color || '#192522'
    getSprite(color)

    const totalCount = Math.min(budget, Math.max(oldPts.length, newPts.length))
    const spreadBase = Math.max(7, Math.min(22, region.fontSize * 0.78))

    for (let i = 0; i < totalCount; i++) {
      if (particles.length >= maxParticles) break
      const hasOld = i < oldPts.length
      const hasNew = i < newPts.length
      const oldP = hasOld ? oldPts[i] : oldPts[Math.floor((i / Math.max(1, totalCount)) * oldPts.length)]
      const newP = hasNew ? newPts[i] : newPts[Math.floor((i / Math.max(1, totalCount)) * newPts.length)]

      const seed = Math.sin((i + 1) * 12.9898 + region.delay * 0.41 + (oldP?.x || newP?.x || 0) * 0.13) * 43758.5453
      const r1 = seed - Math.floor(seed)
      const r2 = Math.abs(Math.sin(seed * 2.17))
      const r3 = Math.abs(Math.cos(seed * 3.11))

      // Organic curl-like scatter vector: outward burst + gentle upward breeze.
      const angle = r1 * Math.PI * 2
      const dist = spreadBase * (0.45 + r2 * 0.95)
      const vx = Math.cos(angle) * dist + (r3 - 0.35) * spreadBase * 0.45
      const vy = Math.sin(angle) * dist * 0.78 - spreadBase * (0.18 + r2 * 0.35)

      if (hasOld && hasNew) {
        particles.push({
          mode: 'morph',
          sx: ox + oldP.x,
          sy: oy + oldP.y,
          tx: nx + newP.x,
          ty: ny + newP.y,
          vx,
          vy,
          swirlX: -Math.sin(angle) * spreadBase * 0.32,
          swirlY: Math.cos(angle) * spreadBase * 0.25,
          r: Math.max(0.85, Math.min(1.65, region.fontSize * 0.068)) * (0.8 + r2 * 0.5),
          wave: oldP.wave,
          delay: region.delay,
          color,
          accent: r1 > 0.86,
        })
      } else if (hasOld) {
        particles.push({
          mode: 'dissolve',
          sx: ox + oldP.x,
          sy: oy + oldP.y,
          tx: ox + oldP.x + vx * 1.45,
          ty: oy + oldP.y + vy * 1.35,
          vx: vx * 0.5,
          vy: vy * 0.5,
          swirlX: -Math.sin(angle) * spreadBase * 0.28,
          swirlY: Math.cos(angle) * spreadBase * 0.22,
          r: Math.max(0.8, Math.min(1.5, region.fontSize * 0.062)) * (0.75 + r2 * 0.45),
          wave: oldP.wave,
          delay: region.delay,
          color,
          accent: r1 > 0.82,
        })
      } else if (hasNew) {
        particles.push({
          mode: 'emerge',
          sx: nx + newP.x - vx * 1.35,
          sy: ny + newP.y - vy * 1.25,
          tx: nx + newP.x,
          ty: ny + newP.y,
          vx: vx * 0.45,
          vy: vy * 0.45,
          swirlX: Math.sin(angle) * spreadBase * 0.24,
          swirlY: -Math.cos(angle) * spreadBase * 0.2,
          r: Math.max(0.8, Math.min(1.55, region.fontSize * 0.064)) * (0.75 + r2 * 0.45),
          wave: newP.wave,
          delay: region.delay,
          color,
          accent: r1 > 0.84,
        })
      }
    }
  }

  let rafId = 0
  let cancelled = false
  const start = performance.now()
  const maxDelay = regions.reduce((acc, item) => Math.max(acc, item.delay), 0)
  const waveSpan = Math.round(duration * 0.22)
  const totalTime = duration + maxDelay + waveSpan + 80

  function frame(now: number) {
    if (cancelled) return
    const elapsed = now - start
    ctx!.setTransform(dpr, 0, 0, dpr, 0, 0)
    ctx!.clearRect(0, 0, width, height)

    for (const p of particles) {
      const localElapsed = elapsed - p.delay - p.wave * waveSpan
      if (localElapsed < 0 || localElapsed > duration) continue
      const u = Math.min(1, Math.max(0, localElapsed / duration))

      // Smooth cubic ease for travel + organic bell curve for burst/blur diffusion
      const ease = u < 0.5 ? 4 * u * u * u : 1 - Math.pow(-2 * u + 2, 3) / 2
      const scatter = Math.sin(u * Math.PI)
      const swirl = Math.sin(u * Math.PI * 2) * 0.5 * scatter

      const x = p.sx + (p.tx - p.sx) * ease + p.vx * scatter + p.swirlX * swirl
      const y = p.sy + (p.ty - p.sy) * ease + p.vy * scatter + p.swirlY * swirl

      let alpha = 0
      if (p.mode === 'morph') {
        if (u < 0.14) alpha = u / 0.14
        else if (u < 0.78) alpha = 1
        else alpha = Math.max(0, (1 - u) / 0.22)
      } else if (p.mode === 'dissolve') {
        if (u < 0.14) alpha = u / 0.14
        else alpha = Math.max(0, 1 - (u - 0.14) / 0.62)
      } else {
        if (u < 0.22) alpha = 0
        else if (u < 0.62) alpha = (u - 0.22) / 0.4
        else alpha = Math.max(0, (1 - u) / 0.38)
      }

      if (alpha <= 0.01) continue

      const fillColor = p.accent ? accentColor : p.color
      const sprite = getSprite(fillColor)

      // Mid-flight blur expansion: crisp glyph grain -> diffused Gaussian cloud -> tight landing grain
      if (sprite) {
        const blurSpread = p.r * (2.5 + scatter * 3.8)
        const drawSize = blurSpread * 2
        ctx!.globalAlpha = alpha * (0.68 + (1 - scatter) * 0.26)
        ctx!.drawImage(sprite, x - blurSpread, y - blurSpread, drawSize, drawSize)
      } else {
        ctx!.globalAlpha = alpha * 0.85
        ctx!.fillStyle = fillColor
        ctx!.beginPath()
        ctx!.arc(x, y, Math.max(0.8, p.r * (1 + scatter * 0.8)), 0, Math.PI * 2)
        ctx!.fill()
      }
    }

    if (elapsed < totalTime) {
      rafId = window.requestAnimationFrame(frame)
    } else {
      canvas.remove()
    }
  }

  rafId = window.requestAnimationFrame(frame)

  return {
    canvas,
    cancel: () => {
      cancelled = true
      if (rafId) window.cancelAnimationFrame(rafId)
      canvas.remove()
    },
  }
}

function createStyledGhost(
  text: string,
  rect: DOMRect,
  style: CSSStyleDeclaration,
  options?: { containerRect?: DOMRect | null; local?: boolean },
): HTMLSpanElement {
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

function splitGraphemes(text: string): string[] {
  if (typeof Intl !== 'undefined' && 'Segmenter' in Intl) {
    try {
      const seg = new (Intl as unknown as { Segmenter: new (loc?: string, opts?: { granularity: string }) => { segment: (s: string) => Iterable<{ segment: string }> } }).Segmenter(undefined, { granularity: 'grapheme' })
      return Array.from(seg.segment(text), (item) => item.segment)
    } catch { /* fallback */ }
  }
  return Array.from(text)
}

function playTypeDecode(el: HTMLElement, targetText: string, duration: number, delay: number): () => void {
  const targetChars = splitGraphemes(targetText)
  if (!targetChars.length) return () => {}

  // Only operate directly on pure text-only elements so we never destroy child icons/DOM.
  if (el.children.length > 0) return () => {}

  let rafId = 0
  let cancelled = false
  const start = performance.now() + delay

  function step(now: number) {
    if (cancelled || !el.isConnected) return
    const elapsed = now - start
    if (elapsed < 0) {
      rafId = window.requestAnimationFrame(step)
      return
    }
    const progress = Math.min(1, elapsed / Math.max(120, duration))
    const settledCount = Math.floor(progress * targetChars.length)
    let out = ''
    for (let i = 0; i < targetChars.length; i++) {
      const ch = targetChars[i]
      if (i < settledCount || /\s/.test(ch)) {
        out += ch
      } else if (i < settledCount + 4) {
        const idx = Math.floor((elapsed * 0.045 + i * 7.3) % DECODE_GLYPHS.length)
        out += DECODE_GLYPHS[idx]
      } else {
        out += ch === ' ' ? ' ' : '·'
      }
    }
    el.textContent = out

    if (progress < 1) {
      rafId = window.requestAnimationFrame(step)
    } else {
      el.textContent = targetText
    }
  }

  rafId = window.requestAnimationFrame(step)
  return () => {
    cancelled = true
    if (rafId) window.cancelAnimationFrame(rafId)
    if (el.isConnected) el.textContent = targetText
  }
}

function playWaveSplit(el: HTMLElement, targetText: string, duration: number, delay: number): { anims: Animation[]; restore: () => void } {
  const anims: Animation[] = []
  if (el.children.length > 0 || !targetText.trim()) {
    return { anims, restore: () => {} }
  }
  const chars = splitGraphemes(targetText)
  if (chars.length > 72) {
    return { anims, restore: () => {} }
  }

  const fragment = document.createDocumentFragment()
  const spans: HTMLSpanElement[] = []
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
    const span = spans[i]
    if (typeof span.animate === 'function') {
      anims.push(span.animate(
        [
          { opacity: 0, transform: 'translateY(6px) scale(0.92)', filter: 'blur(2.5px)' },
          { opacity: 1, transform: 'translateY(-1px) scale(1.01)', filter: 'blur(0px)', offset: 0.72 },
          { opacity: 1, transform: 'translateY(0px) scale(1)', filter: 'blur(0px)' },
        ],
        {
          duration: charDur,
          delay: delay + Math.round(i * stepDelay),
          easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
          fill: 'backwards',
        },
      ))
    }
  }

  let restored = false
  const restore = () => {
    if (restored) return
    restored = true
    if (el.isConnected) el.textContent = targetText
  }
  return { anims, restore }
}

export interface TextBatchRunner {
  cancel: () => void
  maxEnd: number
  animations: Animation[]
  ghostLayer: HTMLDivElement | null
}

/**
 * Unified text transition engine used by BOTH full-page locale switching
 * and general text/content transitions across components.
 */
export function playTextTransitionBatch(
  items: TextTransitionItem[],
  style: TextMotionStyle,
  duration: number,
  options?: { container?: HTMLElement | null; fixed?: boolean },
): TextBatchRunner {
  const animations: Animation[] = []
  const extraCancels: Array<() => void> = []
  let maxEnd = 0

  if (style === 'none' || !items.length || typeof document === 'undefined' || typeof HTMLElement === 'undefined' || typeof HTMLElement.prototype.animate !== 'function') {
    return { cancel: () => {}, maxEnd: 0, animations, ghostLayer: null }
  }

  const fixed = options?.fixed ?? true
  const host = options?.container || document.body
  const containerRect = fixed ? null : host.getBoundingClientRect()

  let ghostLayer: HTMLDivElement | null = null
  const ensureGhostLayer = (): HTMLElement => {
    if (!fixed) return host
    if (!ghostLayer) {
      ghostLayer = document.createElement('div')
      ghostLayer.className = 'wl-locale-ghost-layer'
      ghostLayer.setAttribute('aria-hidden', 'true')
      document.body.appendChild(ghostLayer)
    }
    return ghostLayer
  }

  const localGhosts: HTMLSpanElement[] = []
  const animatedEls = new Set<HTMLElement>()

  if (style === 'wipe') {
    const layer = ensureGhostLayer()
    const eraseDur = Math.max(120, Math.round(duration * 0.7))
    const boxRevealDur = Math.max(140, Math.round(duration * 0.85))
    const revealOffset = Math.round(duration * 0.12)

    for (const item of items) {
      const delay = item.delay ?? 0
      const ghost = createStyledGhost(item.oldText, item.oldRect, item.style, { containerRect, local: !fixed })
      layer.appendChild(ghost)
      if (!fixed) localGhosts.push(ghost)

      if (typeof ghost.animate === 'function') {
        animations.push(ghost.animate(
          [
            { opacity: 1, clipPath: 'inset(-2px 0% -2px 0%)', filter: 'blur(0px)', transform: 'translateX(0px)' },
            { opacity: 0.35, clipPath: 'inset(-2px 0% -2px 58%)', filter: 'blur(1.4px)', transform: 'translateX(4px)', offset: 0.6 },
            { opacity: 0, clipPath: 'inset(-2px 0% -2px 100%)', filter: 'blur(2.8px)', transform: 'translateX(7px)' },
          ],
          { duration: eraseDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
        ))
      }

      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        const revealDelay = delay + revealOffset
        const box = item.hasBox ?? hasVisibleBox(item.style)
        const revealDur = box ? boxRevealDur : duration
        const keyframes = box
          ? [
              { opacity: 0.25, filter: 'blur(1.8px)' },
              { opacity: 1, filter: 'blur(0px)' },
            ]
          : [
              { opacity: 0, clipPath: 'inset(-2px 100% -2px 0%)', filter: 'blur(2.4px)', transform: 'translateX(-5px)' },
              { opacity: 0.9, clipPath: 'inset(-2px 20% -2px 0%)', filter: 'blur(0.6px)', transform: 'translateX(-1px)', offset: 0.65 },
              { opacity: 1, clipPath: 'inset(-2px 0% -2px 0%)', filter: 'blur(0px)', transform: 'translateX(0px)' },
            ]
        animations.push(item.el.animate(keyframes, {
          duration: revealDur,
          delay: revealDelay,
          easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
          fill: 'backwards',
        }))
        maxEnd = Math.max(maxEnd, revealDelay + revealDur)
      } else {
        maxEnd = Math.max(maxEnd, delay + eraseDur)
      }
    }
  } else if (style === 'dot-matrix') {
    const layer = ensureGhostLayer()
    const particleRegions: ParticleRegion[] = []
    const dissolveDur = Math.max(100, Math.round(duration * 0.34))
    const coalesceDur = Math.max(140, Math.round(duration * 0.56))
    const coalesceDelay = Math.round(duration * 0.44)

    for (const item of items) {
      const delay = item.delay ?? 0
      particleRegions.push({
        oldText: item.oldText,
        newText: item.newText,
        oldRect: item.oldRect,
        newRect: item.newRect,
        font: buildCanvasFont(item.style),
        fontSize: parseFloat(item.style.fontSize) || 14,
        lineHeight: resolveLineHeight(item.style),
        textAlign: item.style.textAlign || 'left',
        color: item.style.color || '#192522',
        delay,
      })

      const ghost = createStyledGhost(item.oldText, item.oldRect, item.style, { containerRect, local: !fixed })
      layer.appendChild(ghost)
      if (!fixed) localGhosts.push(ghost)

      if (typeof ghost.animate === 'function') {
        animations.push(ghost.animate(
          [
            { opacity: 1, filter: 'blur(0px)' },
            { opacity: 0.32, filter: 'blur(2.4px)', offset: 0.55 },
            { opacity: 0, filter: 'blur(5.5px)' },
          ],
          { duration: dissolveDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
        ))
      }

      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        const revealDelay = delay + coalesceDelay
        animations.push(item.el.animate(
          [
            { opacity: 0, filter: 'blur(6px)' },
            { opacity: 0.62, filter: 'blur(1.8px)', offset: 0.58 },
            { opacity: 1, filter: 'blur(0px)' },
          ],
          {
            duration: coalesceDur,
            delay: revealDelay,
            easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
            fill: 'backwards',
          },
        ))
        maxEnd = Math.max(maxEnd, revealDelay + coalesceDur)
      } else {
        maxEnd = Math.max(maxEnd, delay + duration)
      }
    }

    const runner = playDotMatrixParticles(particleRegions, duration, { container: host, fixed })
    extraCancels.push(runner.cancel)
    maxEnd = Math.max(maxEnd, duration + Math.round(duration * 0.24) + 90)
  } else if (style === 'blur-morph') {
    const layer = ensureGhostLayer()
    const outDur = Math.max(120, Math.round(duration * 0.62))
    const inDur = Math.max(140, Math.round(duration * 0.78))
    const inDelay = Math.round(duration * 0.2)

    for (const item of items) {
      const delay = item.delay ?? 0
      const ghost = createStyledGhost(item.oldText, item.oldRect, item.style, { containerRect, local: !fixed })
      layer.appendChild(ghost)
      if (!fixed) localGhosts.push(ghost)

      if (typeof ghost.animate === 'function') {
        animations.push(ghost.animate(
          [
            { opacity: 1, filter: 'blur(0px)', transform: 'scale(1)' },
            { opacity: 0, filter: 'blur(8.5px)', transform: 'scale(1.035)' },
          ],
          { duration: outDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
        ))
      }

      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        animations.push(item.el.animate(
          [
            { opacity: 0, filter: 'blur(8px)', transform: 'scale(0.965)' },
            { opacity: 1, filter: 'blur(0px)', transform: 'scale(1)' },
          ],
          { duration: inDur, delay: delay + inDelay, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
        ))
        maxEnd = Math.max(maxEnd, delay + inDelay + inDur)
      } else {
        maxEnd = Math.max(maxEnd, delay + outDur)
      }
    }
  } else if (style === 'slide-roll') {
    const layer = ensureGhostLayer()
    const outDur = Math.max(110, Math.round(duration * 0.56))
    const inDur = Math.max(140, Math.round(duration * 0.78))
    const inDelay = Math.round(duration * 0.16)

    for (const item of items) {
      const delay = item.delay ?? 0
      const shift = Math.max(10, Math.min(22, Math.round(item.oldRect.height * 0.65)))
      const ghost = createStyledGhost(item.oldText, item.oldRect, item.style, { containerRect, local: !fixed })
      layer.appendChild(ghost)
      if (!fixed) localGhosts.push(ghost)

      if (typeof ghost.animate === 'function') {
        animations.push(ghost.animate(
          [
            { opacity: 1, transform: 'translateY(0px)', filter: 'blur(0px)' },
            { opacity: 0, transform: `translateY(-${shift}px)`, filter: 'blur(2px)' },
          ],
          { duration: outDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
        ))
      }

      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        animations.push(item.el.animate(
          [
            { opacity: 0, transform: `translateY(${shift}px)`, filter: 'blur(2px)' },
            { opacity: 1, transform: 'translateY(0px)', filter: 'blur(0px)' },
          ],
          { duration: inDur, delay: delay + inDelay, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
        ))
        maxEnd = Math.max(maxEnd, delay + inDelay + inDur)
      } else {
        maxEnd = Math.max(maxEnd, delay + outDur)
      }
    }
  } else if (style === 'type-decode') {
    for (const item of items) {
      const delay = item.delay ?? 0
      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        const stopDecode = playTypeDecode(item.el, item.newText, duration, delay)
        extraCancels.push(stopDecode)
        animations.push(item.el.animate(
          [
            { opacity: 0.52, filter: 'blur(0.6px)' },
            { opacity: 1, filter: 'blur(0px)' },
          ],
          { duration: Math.max(120, Math.round(duration * 0.7)), delay, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
        ))
        maxEnd = Math.max(maxEnd, delay + duration)
      }
    }
  } else if (style === 'wave-split') {
    const layer = ensureGhostLayer()
    const outDur = Math.max(100, Math.round(duration * 0.44))

    for (const item of items) {
      const delay = item.delay ?? 0
      const ghost = createStyledGhost(item.oldText, item.oldRect, item.style, { containerRect, local: !fixed })
      layer.appendChild(ghost)
      if (!fixed) localGhosts.push(ghost)

      if (typeof ghost.animate === 'function') {
        animations.push(ghost.animate(
          [
            { opacity: 1, transform: 'translateY(0px)', filter: 'blur(0px)' },
            { opacity: 0, transform: 'translateY(-6px)', filter: 'blur(2.2px)' },
          ],
          { duration: outDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
        ))
      }

      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        const wave = playWaveSplit(item.el, item.newText, duration, delay + Math.round(duration * 0.08))
        if (wave.anims.length) {
          animations.push(...wave.anims)
          extraCancels.push(wave.restore)
        } else {
          animations.push(item.el.animate(
            [
              { opacity: 0, transform: 'translateY(6px)', filter: 'blur(2px)' },
              { opacity: 1, transform: 'translateY(0px)', filter: 'blur(0px)' },
            ],
            { duration, delay: delay + Math.round(duration * 0.1), easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
          ))
        }
        maxEnd = Math.max(maxEnd, delay + duration + 100)
      }
    }
  } else if (style === 'flip-3d') {
    const layer = ensureGhostLayer()
    const outDur = Math.max(110, Math.round(duration * 0.5))
    const inDur = Math.max(140, Math.round(duration * 0.68))
    const inDelay = Math.round(duration * 0.24)

    for (const item of items) {
      const delay = item.delay ?? 0
      const ghost = createStyledGhost(item.oldText, item.oldRect, item.style, { containerRect, local: !fixed })
      layer.appendChild(ghost)
      if (!fixed) localGhosts.push(ghost)

      if (typeof ghost.animate === 'function') {
        animations.push(ghost.animate(
          [
            { opacity: 1, transform: 'perspective(420px) rotateX(0deg)' },
            { opacity: 0, transform: 'perspective(420px) rotateX(82deg)' },
          ],
          { duration: outDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
        ))
      }

      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        animations.push(item.el.animate(
          [
            { opacity: 0, transform: 'perspective(420px) rotateX(-82deg)' },
            { opacity: 1, transform: 'perspective(420px) rotateX(0deg)' },
          ],
          { duration: inDur, delay: delay + inDelay, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
        ))
        maxEnd = Math.max(maxEnd, delay + inDelay + inDur)
      } else {
        maxEnd = Math.max(maxEnd, delay + outDur)
      }
    }
  } else if (style === 'elastic-pop') {
    const layer = ensureGhostLayer()
    const outDur = Math.max(100, Math.round(duration * 0.45))
    const inDur = Math.max(160, Math.round(duration * 0.85))
    const inDelay = Math.round(duration * 0.14)

    for (const item of items) {
      const delay = item.delay ?? 0
      const ghost = createStyledGhost(item.oldText, item.oldRect, item.style, { containerRect, local: !fixed })
      layer.appendChild(ghost)
      if (!fixed) localGhosts.push(ghost)

      if (typeof ghost.animate === 'function') {
        animations.push(ghost.animate(
          [
            { opacity: 1, transform: 'scale(1)' },
            { opacity: 0, transform: 'scale(0.84)' },
          ],
          { duration: outDur, delay, easing: 'cubic-bezier(0.4, 0, 1, 1)', fill: 'forwards' },
        ))
      }

      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        animations.push(item.el.animate(
          [
            { opacity: 0, transform: 'scale(0.82)' },
            { opacity: 1, transform: 'scale(1.045)', offset: 0.68 },
            { opacity: 1, transform: 'scale(1)' },
          ],
          { duration: inDur, delay: delay + inDelay, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
        ))
        maxEnd = Math.max(maxEnd, delay + inDelay + inDur)
      } else {
        maxEnd = Math.max(maxEnd, delay + outDur)
      }
    }
  } else if (style === 'glitch-shift') {
    const layer = ensureGhostLayer()
    const outDur = Math.max(100, Math.round(duration * 0.46))
    const inDur = Math.max(140, Math.round(duration * 0.72))
    const inDelay = Math.round(duration * 0.18)

    for (const item of items) {
      const delay = item.delay ?? 0
      const ghost = createStyledGhost(item.oldText, item.oldRect, item.style, { containerRect, local: !fixed })
      layer.appendChild(ghost)
      if (!fixed) localGhosts.push(ghost)

      if (typeof ghost.animate === 'function') {
        animations.push(ghost.animate(
          [
            { opacity: 1, transform: 'translateX(0px) skewX(0deg)', clipPath: 'inset(0% 0% 0% 0%)' },
            { opacity: 0.72, transform: 'translateX(6px) skewX(-6deg)', clipPath: 'inset(10% 0% 42% 0%)', offset: 0.45 },
            { opacity: 0, transform: 'translateX(-8px) skewX(8deg)', clipPath: 'inset(48% 0% 10% 0%)' },
          ],
          { duration: outDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
        ))
      }

      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        animations.push(item.el.animate(
          [
            { opacity: 0, transform: 'translateX(-7px) skewX(6deg)', filter: 'blur(1.6px)' },
            { opacity: 0.85, transform: 'translateX(3px) skewX(-2deg)', filter: 'blur(0.4px)', offset: 0.58 },
            { opacity: 1, transform: 'translateX(0px) skewX(0deg)', filter: 'blur(0px)' },
          ],
          { duration: inDur, delay: delay + inDelay, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
        ))
        maxEnd = Math.max(maxEnd, delay + inDelay + inDur)
      } else {
        maxEnd = Math.max(maxEnd, delay + outDur)
      }
    }
  } else if (style === 'fade') {
    const layer = ensureGhostLayer()
    const outDur = Math.max(100, Math.round(duration * 0.56))
    const inDelay = Math.round(duration * 0.12)

    for (const item of items) {
      const delay = item.delay ?? 0
      const ghost = createStyledGhost(item.oldText, item.oldRect, item.style, { containerRect, local: !fixed })
      layer.appendChild(ghost)
      if (!fixed) localGhosts.push(ghost)

      if (typeof ghost.animate === 'function') {
        animations.push(ghost.animate(
          [
            { opacity: 1, filter: 'blur(0px)' },
            { opacity: 0, filter: 'blur(1.2px)' },
          ],
          { duration: outDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
        ))
      }

      if (item.el.isConnected && !animatedEls.has(item.el)) {
        animatedEls.add(item.el)
        animations.push(item.el.animate(
          [
            { opacity: 0, filter: 'blur(1.2px)' },
            { opacity: 1, filter: 'blur(0px)' },
          ],
          { duration, delay: delay + inDelay, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
        ))
        maxEnd = Math.max(maxEnd, delay + inDelay + duration)
      }
    }
  }

  let cleaned = false
  const cancel = () => {
    if (cleaned) return
    cleaned = true
    for (const anim of animations) {
      try { anim.cancel() } catch { /* ignore */ }
    }
    for (const stop of extraCancels) {
      try { stop() } catch { /* ignore */ }
    }
    for (const g of localGhosts) g.remove()
    ghostLayer?.remove()
  }

  return { cancel, maxEnd, animations, ghostLayer }
}

export function playTextPreviewOnElement(
  stageEl: HTMLElement,
  textEl: HTMLElement,
  commitText: () => void,
  style: TextMotionStyle,
  duration: number,
  options?: { newText?: string },
): () => void {
  const oldRect = textEl.getBoundingClientRect()
  const oldText = textEl.textContent || ''
  const computed = window.getComputedStyle(textEl)

  commitText()

  if (style === 'none' || prefersReducedMotion() || typeof textEl.animate !== 'function') {
    return () => {}
  }

  const newRect = textEl.getBoundingClientRect()
  const newText = options?.newText ?? textEl.textContent ?? ''

  const runner = playTextTransitionBatch(
    [{
      el: textEl,
      oldText,
      newText,
      oldRect,
      newRect,
      style: computed,
      delay: 0,
      hasBox: false,
    }],
    style,
    duration,
    { container: stageEl, fixed: false },
  )

  const cleanupTimer = window.setTimeout(() => {
    runner.cancel()
  }, runner.maxEnd + 80)

  return () => {
    window.clearTimeout(cleanupTimer)
    runner.cancel()
  }
}
