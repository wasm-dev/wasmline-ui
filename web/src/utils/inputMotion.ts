import { getMotionSettings } from '../stores/motion'
import { prefersReducedMotion } from './motionEffects'

let measureCanvas: HTMLCanvasElement | null = null
let measureCtx: CanvasRenderingContext2D | null = null

function getMeasureCtx(): CanvasRenderingContext2D | null {
  if (typeof document === 'undefined') return null
  if (!measureCanvas) {
    measureCanvas = document.createElement('canvas')
    try {
      measureCtx = typeof measureCanvas.getContext === 'function' ? measureCanvas.getContext('2d') : null
    } catch {
      measureCtx = null
    }
  }
  return measureCtx
}

function canAnimate(): boolean {
  if (typeof window === 'undefined' || typeof HTMLElement === 'undefined') return false
  if (typeof HTMLElement.prototype.animate !== 'function') return false
  if (prefersReducedMotion()) return false
  const motion = getMotionSettings()
  return motion.uiStyle !== 'none'
}

function buildFontString(style: CSSStyleDeclaration): string {
  const fontStyle = style.fontStyle && style.fontStyle !== 'normal' ? `${style.fontStyle} ` : ''
  const fontWeight = style.fontWeight || '400'
  const fontSize = style.fontSize || '13px'
  const fontFamily = style.fontFamily || 'sans-serif'
  return `${fontStyle}${fontWeight} ${fontSize} ${fontFamily}`
}

function measureTextWidth(text: string, style: CSSStyleDeclaration): number {
  if (!text) return 0
  const ctx = getMeasureCtx()
  const letterSpacing = parseFloat(style.letterSpacing) || 0
  if (!ctx) {
    const fontSize = parseFloat(style.fontSize) || 13
    return Array.from(text).length * (fontSize * 0.58 + letterSpacing)
  }
  ctx.font = buildFontString(style)
  const chars = Array.from(text)
  return ctx.measureText(text).width + Math.max(0, chars.length - 1) * letterSpacing
}

function resolveWrapBg(inputEl: HTMLInputElement): string {
  const wrap = inputEl.closest('.wl-input-wrap') as HTMLElement | null
  if (wrap) {
    const bg = window.getComputedStyle(wrap).backgroundColor
    if (bg && bg !== 'transparent' && bg !== 'rgba(0, 0, 0, 0)') return bg
  }
  return 'var(--wl-control-bg)'
}

function applyTypography(target: HTMLElement, style: CSSStyleDeclaration) {
  target.style.fontFamily = style.fontFamily
  target.style.fontSize = style.fontSize
  target.style.fontWeight = style.fontWeight
  target.style.fontStyle = style.fontStyle
  target.style.letterSpacing = style.letterSpacing
  target.style.lineHeight = style.lineHeight
  target.style.fontVariantNumeric = style.fontVariantNumeric || 'tabular-nums'
  target.style.color = style.color
}

function maskText(text: string, masked: boolean): string {
  return masked ? '•'.repeat(Array.from(text).length) : text
}

/**
 * Per-character insertion / deletion micro-motion inside an input field.
 * Only newly typed or deleted character(s) animate at their exact measured X offset,
 * keeping all unchanged characters in the line completely static and crisp.
 */
export function animateInputEdit(
  inputEl: HTMLInputElement | null,
  fxLayer: HTMLElement | null,
  prevRaw: string,
  nextRaw: string,
  options?: { masked?: boolean },
): void {
  if (!inputEl || !fxLayer || prevRaw === nextRaw || !canAnimate()) return

  const masked = Boolean(options?.masked)
  const prevChars = Array.from(prevRaw)
  const nextChars = Array.from(nextRaw)

  let prefixLen = 0
  const minLen = Math.min(prevChars.length, nextChars.length)
  while (prefixLen < minLen && prevChars[prefixLen] === nextChars[prefixLen]) {
    prefixLen++
  }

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
  const bgColor = resolveWrapBg(inputEl)
  const motion = getMotionSettings()
  const baseDur = Math.min(185, Math.max(110, Math.round(motion.uiDuration * 0.72)))

  // Limit active overlay nodes to prevent buildup during ultra-fast typing.
  while (fxLayer.childElementCount > 24) {
    fxLayer.firstElementChild?.remove()
  }

  const prefixText = maskText(nextChars.slice(0, prefixLen).join(''), masked)
  const baseX = padLeft + measureTextWidth(prefixText, style) - scrollLeft

  // Animate deleted character(s) floating up and dissolving from their exact prior position.
  if (deletedChars.length > 0) {
    if (deletedChars.length <= 8) {
      let cursorX = baseX
      const delDur = Math.min(170, Math.max(105, Math.round(baseDur * 0.92)))
      deletedChars.forEach((ch, idx) => {
        const displayCh = masked ? '•' : ch
        const chWidth = measureTextWidth(displayCh, style)
        if (cursorX + chWidth >= -8 && cursorX <= viewWidth + 8) {
          const span = document.createElement('span')
          span.className = 'wl-input-fx-char'
          span.textContent = displayCh
          applyTypography(span, style)
          span.style.left = `${cursorX}px`
          fxLayer.appendChild(span)
          const anim = span.animate(
            [
              { opacity: 0.92, transform: 'translateY(-50%) scale(1)', filter: 'blur(0px)' },
              { opacity: 0, transform: 'translateY(calc(-50% - 7px)) scale(0.76)', filter: 'blur(1.8px)' },
            ],
            {
              duration: delDur,
              delay: idx * 14,
              easing: 'cubic-bezier(0.4, 0, 0.2, 1)',
              fill: 'forwards',
            },
          )
          const cleanup = () => { span.remove() }
          anim.onfinish = cleanup
          anim.oncancel = cleanup
        }
        cursorX += chWidth
      })
    } else {
      const ghostText = maskText(deletedChars.join(''), masked)
      const span = document.createElement('span')
      span.className = 'wl-input-fx-ghost'
      span.textContent = ghostText
      applyTypography(span, style)
      span.style.left = `${Math.max(0, baseX)}px`
      fxLayer.appendChild(span)
      const anim = span.animate(
        [
          { opacity: 0.85, transform: 'translateY(-50%)', filter: 'blur(0px)' },
          { opacity: 0, transform: 'translateY(calc(-50% - 6px))', filter: 'blur(2px)' },
        ],
        { duration: Math.min(190, Math.max(120, baseDur)), easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
      )
      const cleanup = () => { span.remove() }
      anim.onfinish = cleanup
      anim.oncancel = cleanup
    }
  }

  // Animate newly inserted character(s) individually rising into place.
  if (insertedChars.length > 0 && insertedChars.length <= 12) {
    let cursorX = baseX
    insertedChars.forEach((ch, idx) => {
      const displayCh = masked ? '•' : ch
      const chWidth = measureTextWidth(displayCh, style)
      if (cursorX + chWidth >= 0 && cursorX <= viewWidth + 4) {
        const delay = idx * 18
        // Mask only this newly typed character's exact rect so all other chars stay untouched.
        const cover = document.createElement('span')
        cover.className = 'wl-input-fx-cover'
        cover.style.left = `${Math.max(0, cursorX - 0.5)}px`
        cover.style.width = `${Math.ceil(chWidth) + 1.5}px`
        cover.style.background = bgColor

        const span = document.createElement('span')
        span.className = 'wl-input-fx-char'
        span.textContent = displayCh
        applyTypography(span, style)
        span.style.left = `${cursorX}px`

        fxLayer.appendChild(cover)
        fxLayer.appendChild(span)

        const anim = span.animate(
          [
            { opacity: 0, transform: 'translateY(calc(-50% + 5px)) scale(0.8)', filter: 'blur(1.2px)' },
            { opacity: 1, transform: 'translateY(calc(-50% - 0.8px)) scale(1.03)', filter: 'blur(0px)', offset: 0.72 },
            { opacity: 1, transform: 'translateY(-50%) scale(1)', filter: 'blur(0px)' },
          ],
          {
            duration: baseDur,
            delay,
            easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
            fill: 'backwards',
          },
        )
        const cleanup = () => {
          cover.remove()
          span.remove()
        }
        anim.onfinish = cleanup
        anim.oncancel = cleanup
      }
      cursorX += chWidth
    })
  }
}

/**
 * Smooth wipe & dissolve exit animation when clearing an input via the Clear button.
 */
export function animateInputClear(
  inputEl: HTMLInputElement | null,
  fxLayer: HTMLElement | null,
  prevRaw: string,
  options?: { masked?: boolean },
): void {
  if (!inputEl || !fxLayer || !prevRaw || !canAnimate()) return

  const style = window.getComputedStyle(inputEl)
  const padLeft = parseFloat(style.paddingLeft) || 0
  const scrollLeft = inputEl.scrollLeft || 0
  const motion = getMotionSettings()
  const dur = Math.min(240, Math.max(140, Math.round(motion.uiDuration * 0.92)))

  fxLayer.innerHTML = ''
  const ghost = document.createElement('span')
  ghost.className = 'wl-input-fx-ghost'
  ghost.textContent = maskText(prevRaw, Boolean(options?.masked))
  applyTypography(ghost, style)
  ghost.style.left = `${padLeft - scrollLeft}px`
  fxLayer.appendChild(ghost)

  const anim = ghost.animate(
    [
      { opacity: 1, transform: 'translateY(-50%) translateX(0px)', filter: 'blur(0px)', clipPath: 'inset(-2px 0% -2px 0%)' },
      { opacity: 0.45, transform: 'translateY(-50%) translateX(-5px)', filter: 'blur(1.4px)', clipPath: 'inset(-2px 55% -2px 0%)', offset: 0.58 },
      { opacity: 0, transform: 'translateY(-50%) translateX(-10px)', filter: 'blur(2.6px)', clipPath: 'inset(-2px 100% -2px 0%)' },
    ],
    {
      duration: dur,
      easing: 'cubic-bezier(0.4, 0, 0.2, 1)',
      fill: 'forwards',
    },
  )
  const cleanup = () => { ghost.remove() }
  anim.onfinish = cleanup
  anim.oncancel = cleanup
}

/**
 * Directional vertical slot-roll animation for WlNumberInput (+/- stepper).
 * Increment (+1) rolls upward; decrement (-1) rolls downward.
 */
export function animateInputStep(
  inputEl: HTMLInputElement | null,
  fxLayer: HTMLElement | null,
  prevRaw: string,
  nextRaw: string,
  direction: 1 | -1,
): void {
  if (!inputEl || !fxLayer || prevRaw === nextRaw || !canAnimate()) return

  const style = window.getComputedStyle(inputEl)
  const padLeft = parseFloat(style.paddingLeft) || 0
  const bgColor = resolveWrapBg(inputEl)
  const motion = getMotionSettings()
  const dur = Math.min(230, Math.max(135, Math.round(motion.uiDuration * 0.88)))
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
  applyTypography(oldGhost, style)
  oldGhost.style.left = `${padLeft}px`

  const newGhost = document.createElement('span')
  newGhost.className = 'wl-input-fx-ghost'
  newGhost.textContent = nextRaw
  applyTypography(newGhost, style)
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

  const cleanup = () => {
    cover.remove()
    oldGhost.remove()
    newGhost.remove()
  }
  inAnim.onfinish = cleanup
  inAnim.oncancel = cleanup
}

/**
 * Smooth blur-morph transition directly on the <input> when toggling password visibility
 * so secret text is never cloned into extra DOM nodes.
 */
export function animatePasswordToggle(inputEl: HTMLInputElement | null, toVisible: boolean): void {
  if (!inputEl || !inputEl.value || !canAnimate()) return
  const motion = getMotionSettings()
  const dur = Math.min(240, Math.max(140, Math.round(motion.iconDuration * 1.05)))
  const yStart = toVisible ? 3 : -3
  inputEl.animate(
    [
      { opacity: 0.28, filter: 'blur(3.2px)', transform: `translateY(${yStart}px)` },
      { opacity: 1, filter: 'blur(0px)', transform: 'translateY(0px)' },
    ],
    { duration: dur, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' },
  )
}
