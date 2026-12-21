import type { TextMotionStyle } from '../stores/motion'

export interface LayoutEntry {
  el: HTMLElement
  rect: DOMRect
}

export interface ParticleRegion {
  oldRect: DOMRect
  newRect: DOMRect
  color: string
  delay: number
}

interface DotParticle {
  sx: number
  sy: number
  tx: number
  ty: number
  jx: number
  jy: number
  r: number
  phase: number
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
  '.wl-breadcrumb-group',
  '.wl-breadcrumb-parent',
  '.wl-breadcrumb-sep',
  '.wl-breadcrumb-current',
  '.wl-page-actions',
  '.wl-section-head > *',
  '.wl-form-actions > *',
  '.wl-toolbar > *',
  '.wl-filter-bar > *',
  '.wl-btn-row > *',
  '.wl-workflow-step',
  '.wl-kpi-card',
  '.wl-shortcut-card',
  '.wl-check-card',
  '.wl-card',
  '.wl-palette-card',
].join(', ')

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
    if (rect.bottom < -40 || rect.top > vh + 40 || rect.right < -40 || rect.left > vw + 40) continue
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

  const deltas = new Map<HTMLElement, { dx: number; dy: number }>()
  for (const [el, oldRect] of before.entries()) {
    if (!el.isConnected) continue
    if (options?.root && !options.root.contains(el)) continue
    const nextRect = el.getBoundingClientRect()
    if (nextRect.width < 1 || nextRect.height < 1) continue
    const dx = oldRect.left - nextRect.left
    const dy = oldRect.top - nextRect.top
    if (Math.abs(dx) > 0.6 || Math.abs(dy) > 0.6) {
      deltas.set(el, { dx, dy })
    }
  }

  for (const [el, delta] of deltas.entries()) {
    // Subtract nearest animated ancestor delta so nested elements never double-shift.
    let parent = el.parentElement
    let ancestorDx = 0
    let ancestorDy = 0
    while (parent) {
      const parentDelta = deltas.get(parent)
      if (parentDelta) {
        ancestorDx = parentDelta.dx
        ancestorDy = parentDelta.dy
        break
      }
      parent = parent.parentElement
    }
    const localDx = delta.dx - ancestorDx
    const localDy = delta.dy - ancestorDy
    if (Math.abs(localDx) <= 0.6 && Math.abs(localDy) <= 0.6) continue

    const anim = el.animate(
      [
        { transform: `translate3d(${localDx.toFixed(1)}px, ${localDy.toFixed(1)}px, 0)` },
        { transform: 'translate3d(0px, 0px, 0)' },
      ],
      {
        duration,
        easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
        composite: 'add',
      },
    )
    animations.push(anim)
  }

  return animations
}

function resolvePrimaryColor(): string {
  if (typeof window === 'undefined' || typeof document === 'undefined') return '#0E7471'
  return window.getComputedStyle(document.documentElement).getPropertyValue('--wl-primary').trim() || '#0E7471'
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

  const accentColor = resolvePrimaryColor()
  const particles: DotParticle[] = []
  const maxParticles = fixed ? 1350 : 420
  const perRegionBudget = Math.max(10, Math.floor(maxParticles / Math.max(1, regions.length)))

  for (const region of regions) {
    const ox = region.oldRect.left - hostRect.left
    const oy = region.oldRect.top - hostRect.top
    const ow = Math.max(8, region.oldRect.width)
    const oh = Math.max(8, region.oldRect.height)
    const nx = region.newRect.left - hostRect.left
    const ny = region.newRect.top - hostRect.top
    const nw = Math.max(8, region.newRect.width)
    const nh = Math.max(8, region.newRect.height)

    // Dot-matrix lattice spacing adapts to element size while keeping crisp grain
    const area = Math.max(ow * oh, nw * nh)
    const spacing = Math.max(4.4, Math.min(7.5, Math.sqrt(area / perRegionBudget)))
    const cols = Math.max(2, Math.min(42, Math.floor(Math.max(ow, nw) / spacing)))
    const rows = Math.max(2, Math.min(8, Math.floor(Math.max(oh, nh) / spacing)))

    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        if (particles.length >= maxParticles) break
        const u = (c + 0.5) / cols
        const v = (r + 0.5) / rows
        const seed = Math.sin((c * 12.9898 + r * 78.233 + region.delay * 0.31)) * 43758.5453
        const rand1 = seed - Math.floor(seed)
        const rand2 = Math.abs(Math.sin(seed * 1.73))
        const angle = rand1 * Math.PI * 2
        const spread = 3.5 + rand2 * 6.5

        particles.push({
          sx: ox + u * ow,
          sy: oy + v * oh,
          tx: nx + u * nw,
          ty: ny + v * nh,
          jx: Math.cos(angle) * spread,
          jy: Math.sin(angle) * spread * 0.72,
          r: 1.15 + rand2 * 1.15,
          phase: rand1 * 0.16,
          delay: region.delay,
          color: region.color || '#192522',
          accent: rand1 > 0.78,
        })
      }
    }
  }

  let rafId = 0
  let cancelled = false
  const start = performance.now()
  const maxDelay = regions.reduce((acc, item) => Math.max(acc, item.delay), 0)
  const totalTime = duration + maxDelay + 80

  function frame(now: number) {
    if (cancelled) return
    const elapsed = now - start
    ctx!.setTransform(dpr, 0, 0, dpr, 0, 0)
    ctx!.clearRect(0, 0, width, height)

    for (const p of particles) {
      const localElapsed = elapsed - p.delay - p.phase * duration * 0.35
      if (localElapsed < 0 || localElapsed > duration) continue
      const u = Math.min(1, Math.max(0, localElapsed / duration))

      // Ease in-out for spatial interpolation, bell curve for particle burst & blur halo
      const ease = u < 0.5 ? 2 * u * u : 1 - Math.pow(-2 * u + 2, 2) / 2
      const scatter = Math.sin(u * Math.PI)
      const x = p.sx + (p.tx - p.sx) * ease + p.jx * scatter
      const y = p.sy + (p.ty - p.sy) * ease + p.jy * scatter

      // Sharp appearance -> soft blurred cloud -> dissolve into new text
      let alpha: number
      if (u < 0.25) alpha = (u / 0.25) * 0.92
      else if (u < 0.62) alpha = 0.92
      else alpha = Math.max(0, 1 - (u - 0.62) / 0.38) * 0.92

      const fill = p.accent ? accentColor : p.color

      // Soft blur halo around each grain during the mid-phase
      const haloRadius = p.r * (1.8 + scatter * 1.7)
      ctx!.globalAlpha = alpha * 0.26
      ctx!.fillStyle = fill
      ctx!.beginPath()
      ctx!.arc(x, y, haloRadius, 0, Math.PI * 2)
      ctx!.fill()

      // Crisp dot-matrix grain core
      const coreRadius = p.r * (1 - scatter * 0.15)
      ctx!.globalAlpha = alpha * 0.88
      ctx!.beginPath()
      ctx!.arc(x, y, Math.max(0.75, coreRadius), 0, Math.PI * 2)
      ctx!.fill()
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

export function playTextPreviewOnElement(
  stageEl: HTMLElement,
  textEl: HTMLElement,
  commitText: () => void,
  style: TextMotionStyle,
  duration: number,
): () => void {
  const oldRect = textEl.getBoundingClientRect()
  const oldText = textEl.textContent || ''
  const computed = window.getComputedStyle(textEl)

  commitText()

  if (style === 'none' || typeof textEl.animate !== 'function') {
    return () => {}
  }

  const stageRect = stageEl.getBoundingClientRect()
  const anims: Animation[] = []
  let cancelParticles: (() => void) | null = null
  let ghost: HTMLSpanElement | null = null

  if (style === 'wipe') {
    ghost = document.createElement('span')
    ghost.className = 'wl-locale-ghost is-local'
    ghost.textContent = oldText
    ghost.style.left = `${oldRect.left - stageRect.left}px`
    ghost.style.top = `${oldRect.top - stageRect.top}px`
    ghost.style.width = `${Math.ceil(oldRect.width) + 2}px`
    ghost.style.fontFamily = computed.fontFamily
    ghost.style.fontSize = computed.fontSize
    ghost.style.fontWeight = computed.fontWeight
    ghost.style.lineHeight = computed.lineHeight
    ghost.style.color = computed.color
    stageEl.appendChild(ghost)

    const eraseDur = Math.max(120, Math.round(duration * 0.72))
    anims.push(ghost.animate(
      [
        { opacity: 1, clipPath: 'inset(-2px 0% -2px 0%)', filter: 'blur(0px)', transform: 'translateX(0px)' },
        { opacity: 0.35, clipPath: 'inset(-2px 0% -2px 58%)', filter: 'blur(1.2px)', transform: 'translateX(3px)', offset: 0.6 },
        { opacity: 0, clipPath: 'inset(-2px 0% -2px 100%)', filter: 'blur(2.4px)', transform: 'translateX(6px)' },
      ],
      { duration: eraseDur, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
    ))
    anims.push(textEl.animate(
      [
        { opacity: 0, clipPath: 'inset(-2px 100% -2px 0%)', filter: 'blur(2.4px)', transform: 'translateX(-5px)' },
        { opacity: 0.88, clipPath: 'inset(-2px 22% -2px 0%)', filter: 'blur(0.6px)', transform: 'translateX(-1px)', offset: 0.65 },
        { opacity: 1, clipPath: 'inset(-2px 0% -2px 0%)', filter: 'blur(0px)', transform: 'translateX(0px)' },
      ],
      { duration, delay: Math.round(duration * 0.1), easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
    ))
  } else if (style === 'dot-matrix') {
    const newRect = textEl.getBoundingClientRect()
    ghost = document.createElement('span')
    ghost.className = 'wl-locale-ghost is-local'
    ghost.textContent = oldText
    ghost.style.left = `${oldRect.left - stageRect.left}px`
    ghost.style.top = `${oldRect.top - stageRect.top}px`
    ghost.style.width = `${Math.ceil(oldRect.width) + 2}px`
    ghost.style.fontFamily = computed.fontFamily
    ghost.style.fontSize = computed.fontSize
    ghost.style.fontWeight = computed.fontWeight
    ghost.style.lineHeight = computed.lineHeight
    ghost.style.color = computed.color
    stageEl.appendChild(ghost)

    anims.push(ghost.animate(
      [
        { opacity: 1, filter: 'blur(0px)', transform: 'scale(1)' },
        { opacity: 0.45, filter: 'blur(3.2px)', transform: 'scale(1.015)', offset: 0.45 },
        { opacity: 0, filter: 'blur(6px)', transform: 'scale(1.02)' },
      ],
      { duration: Math.max(120, Math.round(duration * 0.52)), easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
    ))
    anims.push(textEl.animate(
      [
        { opacity: 0, filter: 'blur(5.5px)', transform: 'scale(0.985)' },
        { opacity: 0.68, filter: 'blur(1.8px)', transform: 'scale(0.996)', offset: 0.62 },
        { opacity: 1, filter: 'blur(0px)', transform: 'scale(1)' },
      ],
      { duration: Math.max(140, Math.round(duration * 0.72)), delay: Math.round(duration * 0.28), easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
    ))
    const runner = playDotMatrixParticles(
      [{ oldRect, newRect, color: computed.color, delay: 0 }],
      duration,
      { container: stageEl, fixed: false },
    )
    cancelParticles = runner.cancel
  } else if (style === 'fade') {
    anims.push(textEl.animate(
      [
        { opacity: 0, filter: 'blur(1.8px)', transform: 'translateY(3px)' },
        { opacity: 1, filter: 'blur(0px)', transform: 'translateY(0)' },
      ],
      { duration, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
    ))
  }

  const cleanupTimer = window.setTimeout(() => {
    ghost?.remove()
  }, duration + 140)

  return () => {
    window.clearTimeout(cleanupTimer)
    for (const anim of anims) {
      try { anim.cancel() } catch { /* ignore */ }
    }
    ghost?.remove()
    cancelParticles?.()
  }
}
