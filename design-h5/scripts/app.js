/* Interactive controller for standalone design-h5.
   Implements theme/typography engine, 6-channel motion studio, all 29 components' live interactions,
   modal focus stack, global tooltip layer, selection indicator, and viewport scroll edge fades. */

import { PRESETS, CSS_VARS, buildFontStack, intToHex, schemeFor } from './palettes.js'
import { CARD_STYLES, DEFAULT_CARD_STYLE, OPTICAL_CARD_STYLES, cardStyleMeta, isCardStyleId } from './card-styles.js'
import { iconSvg } from './icons.js'
import {
  DEFAULT_MOTION,
  MOTION_PACE_PRESETS,
  animateInputClear,
  animateInputEdit,
  animateInputStep,
  animateLayoutFlip,
  animateLocaleSwitch,
  animatePasswordToggle,
  applyMotionCssVars,
  captureLayoutSnapshot,
  closePopoverAnimated,
  motionState,
  openPopoverAnimated,
  playTextTransitionOnElement,
  prefersReducedMotion,
  runThemeReveal,
  saveMotion,
} from './motion.js'
import { COMPONENT_CATALOG, TABLE_FIXTURE_ROWS, escapeHtml, renderComponentGroup } from './components.js'

const STORAGE = {
  palette: 'wl_ref_palette_v4',
  tone: 'wl_ref_tone_v2',
  cardStyle: 'wl_ref_card_style_v1',
  customSeeds: 'wl_ref_custom_seeds_v3',
  fontPreset: 'wl_ref_font_preset_v2',
  customFont: 'wl_ref_custom_font_v2',
  fontSize: 'wl_ref_font_size_v2',
  sidebarCollapsed: 'wl_ref_sidebar_collapsed_v2',
  locale: 'wl_ref_locale_v2',
}

const VIEWS = {
  foundations: { icon: 'palette', groupZh: '设计基础', groupEn: 'Foundations', titleZh: '主题、色彩与排版', titleEn: 'Theme, Tokens & Typography' },
  motion: { icon: 'sparkles', groupZh: '动效与过渡', groupEn: 'Motion', titleZh: '6 通道动效工作室', titleEn: '6-Channel Motion Studio' },
  'actions-forms': { icon: 'sliders', groupZh: '共享组件 (29)', groupEn: 'Components (29)', titleZh: '操作与表单 (11)', titleEn: 'Actions & Forms (11)' },
  'nav-layout': { icon: 'layers', groupZh: '共享组件 (29)', groupEn: 'Components (29)', titleZh: '导航与布局 (4)', titleEn: 'Navigation & Layout (4)' },
  'data-display': { icon: 'chart', groupZh: '共享组件 (29)', groupEn: 'Components (29)', titleZh: '数据展示 (6)', titleEn: 'Data Display (6)' },
  'feedback-icons': { icon: 'bell', groupZh: '共享组件 (29)', groupEn: 'Components (29)', titleZh: '反馈与图标 (8)', titleEn: 'Feedback & Icons (8)' },
}

const savedCardStyle = readStorage(STORAGE.cardStyle, 'default')

const state = {
  view: 'foundations',
  locale: readStorage(STORAGE.locale, 'zh') === 'en' ? 'en' : 'zh',
  palette: readStorage(STORAGE.palette, 'cobalt'),
  tone: readStorage(STORAGE.tone, 'light') === 'dark' ? 'dark' : 'light',
  cardStyle: isCardStyleId(savedCardStyle) ? savedCardStyle : 'default',
  customSeeds: readJson(STORAGE.customSeeds, [0x2b5ce6, 0x52607a, 0xa87b32]),
  fontPreset: readStorage(STORAGE.fontPreset, 'chillround'),
  customFont: readStorage(STORAGE.customFont, ''),
  fontSize: clampNum(readStorage(STORAGE.fontSize, '14'), 13, 18, 14),
  sidebarCollapsed: readStorage(STORAGE.sidebarCollapsed, '0') === '1',
  mobileOpen: false,
}

function readStorage(key, fallback) {
  try { return localStorage.getItem(key) ?? fallback } catch { return fallback }
}

function writeStorage(key, val) {
  try { localStorage.setItem(key, String(val)) } catch {}
}

function readJson(key, fallback) {
  try {
    const raw = localStorage.getItem(key)
    const parsed = raw ? JSON.parse(raw) : null
    if (Array.isArray(parsed) && parsed.length === 3 && parsed.every((n) => Number.isInteger(n))) return parsed
  } catch {}
  return fallback
}

function clampNum(v, min, max, fb) {
  const n = Number(v)
  return Number.isFinite(n) ? Math.max(min, Math.min(max, Math.round(n))) : fb
}

function t(zh, en) {
  return state.locale === 'en' ? en : zh
}

/* ============================================================================
   Theme & Typography Engine
   ============================================================================ */
function applyThemeTokens() {
  const root = document.documentElement
  const scheme = schemeFor(state.palette, state.tone === 'dark', state.customSeeds)
  root.dataset.palette = state.palette
  root.dataset.tone = state.tone
  for (const [key, color] of Object.entries(scheme)) {
    if (CSS_VARS[key]) root.style.setProperty(CSS_VARS[key], color)
  }
  writeStorage(STORAGE.palette, state.palette)
  writeStorage(STORAGE.tone, state.tone)
  writeStorage(STORAGE.customSeeds, JSON.stringify(state.customSeeds))

  for (const img of document.querySelectorAll('[data-ref-image]')) {
    img.src = state.tone === 'dark' ? img.dataset.refDark : img.dataset.refLight
  }
  syncTopbarThemeUI()
  syncPaletteGridUI()
  applyCardStyle()
  refreshTokenTable()
}

function applyCardStyle() {
  const next = isCardStyleId(state.cardStyle) ? state.cardStyle : 'default'
  state.cardStyle = next
  document.documentElement.dataset.cardStyle = next
  writeStorage(STORAGE.cardStyle, next)
  syncCardStyleUI()
}

function setCardStyle(nextStyle, origin) {
  if (!isCardStyleId(nextStyle) || nextStyle === state.cardStyle) return
  const direction = nextStyle === 'default' ? 'contract' : 'expand'
  if (origin) {
    runThemeReveal(() => {
      state.cardStyle = nextStyle
      applyCardStyle()
    }, origin, direction)
  } else {
    state.cardStyle = nextStyle
    applyCardStyle()
  }
}

function applyTypography() {
  const root = document.documentElement
  const bodyPx = clampNum(state.fontSize, 13, 18, 14)
  state.fontSize = bodyPx
  root.style.setProperty('--wl-font', buildFontStack(state.fontPreset, state.customFont))
  root.style.setProperty('--wl-text-body', `${bodyPx}px`)
  root.style.setProperty('--wl-text-sm', `${Math.max(12, bodyPx - 1)}px`)
  root.style.setProperty('--wl-text-xs', `${Math.max(11, bodyPx - 2)}px`)
  root.style.setProperty('--wl-text-section', `${bodyPx + 2}px`)
  root.style.setProperty('--wl-text-page', `${Math.min(34, bodyPx * 2)}px`)
  writeStorage(STORAGE.fontPreset, state.fontPreset)
  writeStorage(STORAGE.customFont, state.customFont)
  writeStorage(STORAGE.fontSize, bodyPx)
  refreshTokenTable()
}

function setAppearance(nextPalette, nextTone, origin) {
  if (nextPalette === state.palette && nextTone === state.tone) return
  const direction = nextPalette !== state.palette || nextTone === 'dark' ? 'expand' : 'contract'
  runThemeReveal(() => {
    state.palette = nextPalette
    state.tone = nextTone
    applyThemeTokens()
  }, origin, direction)
}

/* ============================================================================
   Toast with rAF scaleX Countdown + Hover/Focus Pause & Reset
   ============================================================================ */
const toastCtrl = (() => {
  let timer = 0
  let rafId = 0
  let startedAt = 0
  let duration = 5000
  let paused = false
  let visible = false

  const host = () => document.getElementById('wl-toast-host')
  const stop = () => {
    clearTimeout(timer); timer = 0
    if (rafId) { cancelAnimationFrame(rafId); rafId = 0 }
  }
  const setProgress = (p) => {
    const fill = host()?.querySelector('.wl-toast-progress-fill')
    if (fill) fill.style.transform = `scaleX(${Math.max(0, Math.min(1, p))})`
  }
  const startCountdown = () => {
    stop()
    paused = false
    const box = host()?.querySelector('.wl-toast')
    box?.classList.remove('is-paused')
    setProgress(1)
    startedAt = performance.now()
    timer = window.setTimeout(hide, duration)
    const tick = (now) => {
      if (!visible || paused) return
      const remaining = Math.max(0, 1 - (now - startedAt) / duration)
      setProgress(remaining)
      if (remaining > 0) rafId = requestAnimationFrame(tick)
    }
    rafId = requestAnimationFrame(tick)
  }
  function hide() {
    stop()
    visible = false
    const h = host()
    if (!h) return
    const el = h.querySelector('.wl-toast')
    if (!el) return
    if (prefersReducedMotion() || typeof el.animate !== 'function') {
      el.remove()
      return
    }
    el.animate([
      { opacity: 1, transform: 'translateY(0) scale(1)' },
      { opacity: 0, transform: 'translateY(12px) scale(0.96)' },
    ], { duration: 200, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' }).finished.finally(() => el.remove())
  }
  function show(message, customMs = 5000) {
    const h = host()
    if (!h) return
    stop()
    duration = Math.max(1500, customMs)
    visible = true
    h.innerHTML = `
      <div class="wl-toast" role="status">
        <div class="wl-toast-row">
          <span class="wl-toast-icon">${iconSvg('info', 16)}</span>
          <span class="wl-toast-msg">${escapeHtml(message)}</span>
          <button class="wl-toast-close" type="button">${escapeHtml(t('关闭', 'Close'))}</button>
        </div>
        <div class="wl-toast-progress-track" aria-hidden="true"><span class="wl-toast-progress-fill"></span></div>
      </div>`
    const el = h.querySelector('.wl-toast')
    el.querySelector('.wl-toast-close').addEventListener('click', hide)
    const pauseReset = () => { if (!visible) return; stop(); paused = true; el.classList.add('is-paused'); setProgress(1) }
    const resume = () => { if (!visible) return; startCountdown() }
    el.addEventListener('mouseenter', pauseReset)
    el.addEventListener('mouseleave', resume)
    el.addEventListener('focusin', pauseReset)
    el.addEventListener('focusout', resume)
    if (!prefersReducedMotion() && typeof el.animate === 'function') {
      el.animate([
        { opacity: 0, transform: 'translateY(12px) scale(0.96)' },
        { opacity: 1, transform: 'translateY(0) scale(1)' },
      ], { duration: 220, easing: 'cubic-bezier(0.4, 0, 0.2, 1)' })
    }
    startCountdown()
  }
  return { show, hide }
})()

/* ============================================================================
   Modal Focus Stack (port of web/src/composables/useModalFocus.ts)
   ============================================================================ */
const modalStack = []
let scrollLocks = 0
let prevBodyOverflow = ''

function pushModal(panel, onEscape) {
  const prevFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null
  if (scrollLocks++ === 0) {
    prevBodyOverflow = document.body.style.overflow
    document.body.style.overflow = 'hidden'
  }
  const focusables = () => Array.from(panel.querySelectorAll(
    'button:not([disabled]), a[href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
  )).filter((el) => !el.closest('[hidden], [inert], [aria-hidden="true"]') && getComputedStyle(el).display !== 'none')

  const entry = { panel, prevFocus, onEscape }
  const onKeydown = (e) => {
    if (modalStack[modalStack.length - 1] !== entry) return
    if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); onEscape() }
    else if (e.key === 'Tab') {
      const list = focusables()
      if (!list.length) { e.preventDefault(); panel.focus(); return }
      const first = list[0], last = list[list.length - 1]
      if (e.shiftKey && (document.activeElement === first || !panel.contains(document.activeElement))) { e.preventDefault(); last.focus() }
      else if (!e.shiftKey && (document.activeElement === last || !panel.contains(document.activeElement))) { e.preventDefault(); first.focus() }
    }
  }
  entry.onKeydown = onKeydown
  modalStack.push(entry)
  document.addEventListener('keydown', onKeydown)
  requestAnimationFrame(() => (focusables()[0] || panel)?.focus())

  return () => {
    const idx = modalStack.indexOf(entry)
    if (idx < 0) return
    modalStack.splice(idx, 1)
    document.removeEventListener('keydown', onKeydown)
    if (--scrollLocks === 0) document.body.style.overflow = prevBodyOverflow
    const top = modalStack[modalStack.length - 1]
    if (prevFocus && prevFocus.isConnected && (!top || top.panel.contains(prevFocus))) prevFocus.focus()
    else if (top) top.panel.focus()
  }
}

/* ============================================================================
   Global Tooltip Layer (port of web/src/components/WlTooltipLayer.vue)
   ============================================================================ */
function initTooltipLayer() {
  const box = document.getElementById('wl-tooltip-float')
  if (!box) return
  let activeEl = null
  let showTimer = 0
  let hideTimer = 0
  let lastHiddenAt = 0

  const clearTimers = () => { clearTimeout(showTimer); clearTimeout(hideTimer); showTimer = 0; hideTimer = 0 }
  const restoreTitle = (el) => {
    if (!el) return
    const saved = el.getAttribute('data-wl-native-title')
    if (saved !== null) { el.setAttribute('title', saved); el.removeAttribute('data-wl-native-title') }
  }
  const isTruncated = (el) => {
    if (el.clientWidth <= 0 || el.scrollWidth <= el.clientWidth + 1) return false
    const cs = getComputedStyle(el)
    return cs.textOverflow === 'ellipsis' || cs.overflowX === 'hidden' || cs.overflow === 'hidden'
  }
  const findSource = (target) => {
    let cur = target instanceof Element ? target : null
    if (!cur || cur.closest('.wl-tooltip-float, .wl-sidebar-tooltip')) return null
    for (let d = 0; cur && d < 6; cur = cur.parentElement, d++) {
      const explicit = cur.getAttribute('data-wl-tooltip')
      if (explicit && explicit.trim()) {
        return {
          el: cur,
          text: explicit.trim(),
          placement: cur.getAttribute('data-wl-tooltip-placement') || 'top',
          instant: cur.getAttribute('data-wl-tooltip-instant') === 'true',
          mono: cur.classList.contains('wl-mono'),
        }
      }
      const nativeTitle = cur.getAttribute('title')
      if (nativeTitle && nativeTitle.trim()) {
        cur.setAttribute('data-wl-native-title', nativeTitle)
        cur.removeAttribute('title')
        return { el: cur, text: nativeTitle.trim(), placement: 'top', instant: false, mono: cur.classList.contains('wl-mono') }
      }
    }
    cur = target instanceof Element ? target : null
    for (let d = 0; cur && d < 5; cur = cur.parentElement, d++) {
      if (!['BODY', 'HTML', 'INPUT', 'TEXTAREA'].includes(cur.tagName) && isTruncated(cur)) {
        const text = (cur.textContent || '').replace(/\s+/g, ' ').trim()
        if (text.length > 1) return { el: cur, text, placement: 'top', instant: false, mono: cur.classList.contains('wl-mono') }
      }
    }
    return null
  }
  const hideNow = () => {
    clearTimers()
    if (!box.hidden) lastHiddenAt = Date.now()
    box.hidden = true
    restoreTitle(activeEl)
    activeEl = null
  }
  const showBox = (src) => {
    const rect = src.el.getBoundingClientRect()
    const vw = window.innerWidth, vh = window.innerHeight, gap = 10, pad = 12
    box.textContent = src.text
    box.className = `wl-tooltip-float wl-glass-strong is-${src.placement}${src.mono ? ' is-mono' : ''}`
    box.hidden = false
    const bw = box.offsetWidth || 160, bh = box.offsetHeight || 32
    let x, y
    if (src.placement === 'right' && rect.right + gap + bw <= vw - pad) {
      x = rect.right + gap
      y = Math.min(Math.max(pad, rect.top + rect.height / 2 - bh / 2), Math.max(pad, vh - bh - pad))
    } else {
      let place = src.placement === 'bottom' ? 'bottom' : 'top'
      y = place === 'top' ? rect.top - bh - gap : rect.bottom + gap
      if (place === 'top' && y < pad) y = rect.bottom + gap
      else if (place === 'bottom' && y + bh > vh - pad) y = Math.max(pad, rect.top - bh - gap)
      x = Math.min(Math.max(pad, rect.left + rect.width / 2 - bw / 2), Math.max(pad, vw - bw - pad))
    }
    box.style.left = `${Math.round(x)}px`
    box.style.top = `${Math.round(y)}px`
  }
  const schedule = (target, fromFocus) => {
    const src = findSource(target)
    if (!src) {
      if (activeEl && (!target || !(target instanceof Node) || !activeEl.contains(target))) hideNow()
      return
    }
    if (activeEl === src.el && !box.hidden && box.textContent === src.text) return
    clearTimers()
    if (activeEl && activeEl !== src.el) restoreTitle(activeEl)
    activeEl = src.el
    const warm = !box.hidden || Date.now() - lastHiddenAt < 180
    const delay = fromFocus || src.instant ? 80 : warm ? 70 : 280
    showTimer = window.setTimeout(() => {
      if (activeEl === src.el && src.el.isConnected) showBox(src)
    }, delay)
  }

  document.addEventListener('pointerover', (e) => { if (e.pointerType !== 'touch') schedule(e.target, false) }, true)
  document.addEventListener('pointerout', (e) => {
    if (!activeEl) return
    if (e.relatedTarget instanceof Node && activeEl.contains(e.relatedTarget)) return
    clearTimers()
    hideTimer = window.setTimeout(hideNow, 60)
  }, true)
  document.addEventListener('pointerdown', hideNow, true)
  document.addEventListener('focusin', (e) => { if (e.target instanceof HTMLElement && e.target.matches(':focus-visible')) schedule(e.target, true) }, true)
  document.addEventListener('focusout', hideNow, true)
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape') hideNow() }, true)
  window.addEventListener('scroll', hideNow, true)
  window.addEventListener('resize', hideNow)
}

/* ============================================================================
   Global Button Ripples (matching WlButton.vue)
   ============================================================================ */
function initButtonRipples() {
  document.addEventListener('pointerdown', (e) => {
    if (e.button !== 0 || prefersReducedMotion()) return
    const btn = e.target instanceof Element ? e.target.closest('.wl-btn') : null
    if (!btn || btn.disabled || btn.classList.contains('is-disabled')) return
    let layer = btn.querySelector(':scope > .wl-btn-ripples')
    if (!layer) {
      layer = document.createElement('span')
      layer.className = 'wl-btn-ripples'
      layer.setAttribute('aria-hidden', 'true')
      btn.prepend(layer)
    }
    const rect = btn.getBoundingClientRect()
    const x = e.clientX - rect.left
    const y = e.clientY - rect.top
    const size = Math.ceil(Math.hypot(Math.max(x, rect.width - x), Math.max(y, rect.height - y)) * 2.15)
    while (layer.children.length >= 4) layer.firstElementChild.remove()
    const ripple = document.createElement('span')
    ripple.className = 'wl-btn-ripple'
    ripple.style.left = `${x}px`
    ripple.style.top = `${y}px`
    ripple.style.width = `${size}px`
    ripple.style.height = `${size}px`
    layer.appendChild(ripple)
    window.setTimeout(() => ripple.classList.add('is-fading'), 360)
    window.setTimeout(() => ripple.remove(), 660)
  })
}

/* ============================================================================
   Selection Indicator Helper (Sidebar & VerticalTabs)
   ============================================================================ */
function syncSelectionIndicator(container, indicator, activeSelector) {
  if (!container || !indicator) return
  const selected = container.querySelector(activeSelector)
  if (!selected) { indicator.classList.remove('is-visible'); return }
  const rect = selected.getBoundingClientRect()
  const base = container.getBoundingClientRect()
  if (rect.height < 1) return
  const top = rect.top - base.top + container.scrollTop
  indicator.style.transform = `translateY(${Math.round(top)}px)`
  indicator.style.height = `${Math.round(rect.height)}px`
  indicator.classList.add('is-visible')
}

/* ============================================================================
   Shell Navigation, Breadcrumb Icon Swap, Scroll Edge Fades
   ============================================================================ */
let releaseMobileFocus = null

function updateSidebarIndicator() {
  syncSelectionIndicator(
    document.getElementById('shell-sidebar-nav'),
    document.getElementById('shell-sidebar-indicator'),
    '.wl-sidebar-item.is-active',
  )
}

function setSidebarCollapsed(next) {
  state.sidebarCollapsed = next
  writeStorage(STORAGE.sidebarCollapsed, next ? '1' : '0')
  document.getElementById('wl-app-shell')?.classList.toggle('is-collapsed', next)
  document.getElementById('wl-sidebar-nav')?.classList.toggle('is-collapsed', next)
  const toggleBtn = document.getElementById('shell-sidebar-toggle')
  toggleBtn?.setAttribute('aria-expanded', String(!next))
  window.setTimeout(updateSidebarIndicator, 270)
}

function setMobileDrawer(open) {
  state.mobileOpen = open
  const sidebar = document.getElementById('wl-sidebar-nav')
  const backdrop = document.getElementById('shell-sidebar-backdrop')
  const main = document.getElementById('wl-shell-main')
  const menuBtn = document.getElementById('shell-mobile-menu-btn')
  sidebar?.classList.toggle('is-drawer-open', open)
  if (backdrop) backdrop.hidden = !open
  if (main) main.inert = open
  menuBtn?.setAttribute('aria-expanded', String(open))
  if (open && sidebar) {
    releaseMobileFocus?.()
    releaseMobileFocus = pushModal(sidebar, () => setMobileDrawer(false))
  } else {
    releaseMobileFocus?.()
    releaseMobileFocus = null
  }
}

function animateViewEnter(viewEl) {
  if (prefersReducedMotion() || motionState.pageStyle === 'none' || typeof viewEl.animate !== 'function') return
  const dur = motionState.pageDuration
  const map = {
    'slide-up': [{ opacity: 0, transform: 'translateY(14px) scale(0.995)' }, { opacity: 1, transform: 'translateY(0) scale(1)' }],
    'slide-left': [{ opacity: 0, transform: 'translateX(22px)' }, { opacity: 1, transform: 'translateX(0)' }],
    scale: [{ opacity: 0, transform: 'scale(0.965)' }, { opacity: 1, transform: 'scale(1)' }],
    blur: [{ opacity: 0, filter: 'blur(6px)', transform: 'translateY(6px)' }, { opacity: 1, filter: 'blur(0px)', transform: 'translateY(0)' }],
    flip: [{ opacity: 0, transform: 'perspective(900px) rotateX(4deg) translateY(10px)' }, { opacity: 1, transform: 'perspective(900px) rotateX(0deg) translateY(0)' }],
    'clip-wipe': [{ opacity: 0.4, clipPath: 'inset(0 0 18% 0 round 18px)', transform: 'translateY(8px)' }, { opacity: 1, clipPath: 'inset(0 0 0 0 round 18px)', transform: 'translateY(0)' }],
    fade: [{ opacity: 0 }, { opacity: 1 }],
  }
  viewEl.animate(map[motionState.pageStyle] || map['slide-up'], { duration: dur, easing: 'cubic-bezier(0.05, 0.7, 0.1, 1)' })
}

function swapIconEl(container, nextIconName, size = 16) {
  if (!container) return
  const nextHtml = iconSvg(nextIconName, size)
  const style = motionState.iconStyle
  if (prefersReducedMotion() || style === 'none' || typeof container.animate !== 'function') {
    container.innerHTML = nextHtml
    return
  }
  const dur = Math.max(90, Math.round(motionState.iconDuration * 0.55))
  const inFrames = {
    'rotate-scale': [{ opacity: 0, transform: 'scale(0.56) rotate(-26deg)' }, { opacity: 1, transform: 'scale(1) rotate(0deg)' }],
    bounce: [{ opacity: 0, transform: 'scale(0.38)' }, { opacity: 1, transform: 'scale(1)' }],
    flip: [{ opacity: 0, transform: 'perspective(160px) rotateY(-90deg) scale(0.85)' }, { opacity: 1, transform: 'perspective(160px) rotateY(0deg) scale(1)' }],
    blur: [{ opacity: 0, filter: 'blur(4px)', transform: 'scale(0.86)' }, { opacity: 1, filter: 'blur(0px)', transform: 'scale(1)' }],
    'slide-up': [{ opacity: 0, transform: 'translateY(6px)' }, { opacity: 1, transform: 'translateY(0)' }],
    fade: [{ opacity: 0 }, { opacity: 1 }],
  }
  const easing = style === 'bounce' ? 'cubic-bezier(0.34, 1.56, 0.64, 1)' : 'cubic-bezier(0.4, 0, 0.2, 1)'
  container.innerHTML = nextHtml
  container.firstElementChild?.animate(inFrames[style] || inFrames['rotate-scale'], { duration: dur * 1.4, easing })
}

function switchView(viewId, scrollTop = true) {
  if (!VIEWS[viewId]) return
  const prev = state.view
  state.view = viewId
  for (const el of document.querySelectorAll('.wl-dh-view')) {
    el.hidden = el.dataset.view !== viewId
  }
  for (const item of document.querySelectorAll('#shell-sidebar-nav .wl-sidebar-item')) {
    const active = item.dataset.navView === viewId
    item.classList.toggle('is-active', active)
    if (active) item.setAttribute('aria-current', 'page')
    else item.removeAttribute('aria-current')
  }
  updateSidebarIndicator()

  const meta = VIEWS[viewId]
  if (prev !== viewId) {
    swapIconEl(document.getElementById('shell-bc-icon'), meta.icon, 16)
    const groupEl = document.getElementById('shell-bc-group')
    const titleEl = document.getElementById('shell-bc-title')
    if (groupEl) {
      groupEl.dataset.zh = meta.groupZh
      groupEl.dataset.en = meta.groupEn
      playTextTransitionOnElement(groupEl, t(meta.groupZh, meta.groupEn), motionState.contentTextStyle, motionState.textDuration)
    }
    if (titleEl) {
      titleEl.dataset.zh = meta.titleZh
      titleEl.dataset.en = meta.titleEn
      playTextTransitionOnElement(titleEl, t(meta.titleZh, meta.titleEn), motionState.contentTextStyle, motionState.textDuration)
    }
    const activeView = document.querySelector(`.wl-dh-view[data-view="${viewId}"]`)
    if (activeView) animateViewEnter(activeView)
  }

  if (state.mobileOpen) setMobileDrawer(false)
  if (scrollTop) window.scrollTo({ top: 0, behavior: prefersReducedMotion() ? 'auto' : 'smooth' })
  requestAnimationFrame(syncScrollEdges)
}

function syncScrollEdges() {
  const remaining = document.documentElement.scrollHeight - (window.scrollY + window.innerHeight)
  document.getElementById('wl-scroll-fade-bottom')?.classList.toggle('is-visible', remaining > 10)
}

/* ============================================================================
   Locale Switching (Full-page TreeWalker + FLIP)
   ============================================================================ */
function applyLocaleText() {
  document.documentElement.lang = state.locale === 'en' ? 'en' : 'zh-CN'
  for (const el of document.querySelectorAll('[data-zh][data-en]')) {
    el.textContent = state.locale === 'en' ? el.dataset.en : el.dataset.zh
  }
  for (const item of document.querySelectorAll('#topbar-locale-popover .wl-palette-menu-item')) {
    const active = item.dataset.locale === state.locale
    item.classList.toggle('active', active)
    item.setAttribute('aria-checked', String(active))
  }
  syncTopbarThemeUI()
  syncPaletteGridUI()
  syncCardStyleUI()
}

function setLocale(nextLocale, animate = true) {
  if (nextLocale === state.locale) return
  const commit = () => {
    state.locale = nextLocale
    writeStorage(STORAGE.locale, nextLocale)
    applyLocaleText()
  }
  if (animate) animateLocaleSwitch(commit)
  else commit()
}

/* ============================================================================
   Topbar Theme & Locale Popovers + Foundations Palette Grid + Token Table
   ============================================================================ */
function syncTopbarThemeUI() {
  const activeScheme = schemeFor(state.palette, state.tone === 'dark', state.customSeeds)
  const dots = document.getElementById('topbar-palette-dots')
  if (dots) {
    dots.innerHTML = [activeScheme.primary, activeScheme.tertiary, activeScheme.secondary]
      .map((c) => `<span style="background:${c}"></span>`).join('')
  }
  const label = document.getElementById('topbar-palette-label')
  if (label) label.textContent = t('配色', 'Palette')

  const toneBtn = document.getElementById('topbar-tone-toggle')
  toneBtn?.setAttribute('aria-pressed', String(state.tone === 'dark'))

  const pop = document.getElementById('topbar-palette-popover')
  if (pop) {
    for (const item of pop.querySelectorAll('.wl-palette-menu-item')) {
      const isAct = item.dataset.paletteId === state.palette
      item.classList.toggle('active', isAct)
      item.setAttribute('aria-checked', String(isAct))
    }
  }
}

function renderTopbarPaletteMenu() {
  const pop = document.getElementById('topbar-palette-popover')
  if (!pop) return
  const list = [...PRESETS, { id: 'custom', zh: '自定义', en: 'Custom', seeds: state.customSeeds }]
  pop.innerHTML = `<div class="wl-palette-menu-header" data-zh="主题配色" data-en="Color Palette">${t('主题配色', 'Color Palette')}</div>` + list.map((p) => {
    const s = schemeFor(p.id, state.tone === 'dark', state.customSeeds)
    const active = p.id === state.palette
    return `<button type="button" class="wl-palette-menu-item ${active ? 'active' : ''}" role="menuitemradio" aria-checked="${active}" data-palette-id="${p.id}">
      <span class="wl-palette-item-swatch"><i style="background:${s.primary}"></i></span>
      <span class="wl-palette-item-name">${state.locale === 'en' ? p.en : `${p.zh} · ${p.en}`}</span>
      ${active ? iconSvg('check', 15) : ''}
    </button>`
  }).join('')
  pop.querySelectorAll('.wl-palette-menu-item').forEach((btn) => {
    btn.addEventListener('click', (e) => {
      const rect = btn.getBoundingClientRect()
      closeTopbarPopovers()
      setAppearance(btn.dataset.paletteId, state.tone, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
    })
  })
}

function closeTopbarPopovers() {
  for (const [btnId, popId] of [
    ['topbar-palette-trigger', 'topbar-palette-popover'],
    ['topbar-card-style-trigger', 'topbar-card-style-popover'],
    ['topbar-locale-trigger', 'topbar-locale-popover'],
  ]) {
    document.getElementById(btnId)?.setAttribute('aria-expanded', 'false')
    const p = document.getElementById(popId)
    if (p) closePopoverAnimated(p)
  }
}

function renderTopbarCardStyleMenu() {
  const pop = document.getElementById('topbar-card-style-popover')
  if (!pop) return
  pop.innerHTML = `<div class="wl-palette-menu-header">${t('卡片材质', 'Card style')}</div>` + CARD_STYLES.map((item) => {
    const active = item.id === state.cardStyle
    const label = state.locale === 'en' ? item.en : `${item.zh} · ${item.en}`
    return `<button type="button" class="wl-palette-menu-item ${active ? 'active' : ''}" role="menuitemradio" aria-checked="${active}" data-card-style-id="${item.id}">
      <span class="wl-palette-item-name">${label}</span>
      ${active ? iconSvg('check', 15) : ''}
    </button>`
  }).join('')
  pop.querySelectorAll('[data-card-style-id]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const rect = btn.getBoundingClientRect()
      closeTopbarPopovers()
      setCardStyle(btn.dataset.cardStyleId, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
    })
  })
}

function syncCardStyleUI() {
  const active = cardStyleMeta(state.cardStyle)
  const badge = document.getElementById('foundations-card-style-badge')
  if (badge) {
    badge.textContent = state.locale === 'en' ? active.en : `${active.zh} · ${active.en}`
  }
  const resetBtn = document.getElementById('foundations-card-style-reset')
  if (resetBtn) {
    resetBtn.hidden = state.cardStyle === 'default'
  }
  const trigger = document.getElementById('topbar-card-style-trigger')
  if (trigger) {
    trigger.setAttribute('data-wl-tooltip', t('卡片材质', 'Card style'))
  }

  const defaultWrap = document.getElementById('foundations-card-style-default')
  if (defaultWrap) {
    const isDef = state.cardStyle === 'default'
    defaultWrap.innerHTML = `
      <button type="button" class="wl-card-style-default-bar ${isDef ? 'is-selected' : ''}" aria-pressed="${isDef}" data-pick-card-style="default">
        <div class="wl-card-style-default-main">
          <div class="wl-card-style-default-head">
            <span class="wl-badge wl-badge-neutral">${DEFAULT_CARD_STYLE.code}</span>
            <span class="wl-card-style-default-title">${state.locale === 'en' ? DEFAULT_CARD_STYLE.en : `${DEFAULT_CARD_STYLE.zh} · ${DEFAULT_CARD_STYLE.en}`}</span>
            <span class="wl-section-sub">${state.locale === 'en' ? DEFAULT_CARD_STYLE.tagEn : DEFAULT_CARD_STYLE.tagZh}</span>
          </div>
          <span class="wl-section-sub">${state.locale === 'en' ? DEFAULT_CARD_STYLE.descEn : DEFAULT_CARD_STYLE.descZh}</span>
        </div>
        <span class="wl-palette-card-check" style="opacity:${isDef ? 1 : 0};transform:scale(${isDef ? 1 : 0.5})" aria-hidden="true">${iconSvg('check', 12, 3)}</span>
      </button>`
    defaultWrap.querySelector('[data-pick-card-style]')?.addEventListener('click', (e) => {
      const rect = e.currentTarget.getBoundingClientRect()
      setCardStyle('default', { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
    })
  }

  const grid = document.getElementById('foundations-card-style-grid')
  if (grid) {
    grid.innerHTML = OPTICAL_CARD_STYLES.map((item) => {
      const selected = state.cardStyle === item.id
      return `
        <button type="button" class="wl-glass-card is-glass-${item.id} ${selected ? 'is-selected' : ''}" aria-pressed="${selected}" data-pick-card-style="${item.id}">
          <div class="wl-glass-card-top">
            <span class="wl-glass-badge">${item.code}</span>
            <div class="wl-glass-card-top-right">
              <span class="wl-glass-tag">${state.locale === 'en' ? item.tagEn : item.tagZh}</span>
              <span class="wl-glass-check" aria-hidden="true">${iconSvg('check', 12, 3)}</span>
            </div>
          </div>
          <div class="wl-glass-title">${state.locale === 'en' ? item.en : item.zh}</div>
          <div class="wl-glass-desc">${state.locale === 'en' ? item.descEn : item.descZh}</div>
          <div class="wl-glass-sample-row">
            <span class="wl-glass-sample-dot" aria-hidden="true"></span>
            <div class="wl-glass-sample-text">
              <div class="wl-glass-sample-title">${state.locale === 'en' ? item.sampleTitleEn : item.sampleTitleZh}</div>
              <div class="wl-glass-sample-sub">${state.locale === 'en' ? item.sampleSubEn : item.sampleSubZh}</div>
            </div>
            <span class="wl-glass-sample-val">${state.locale === 'en' ? item.sampleValEn : item.sampleValZh}</span>
          </div>
          <div class="wl-glass-meta">
            <span>${item.spec}</span>
            <span>${selected ? t('已启用', 'Active') : t('点击切换', 'Apply')}</span>
          </div>
        </button>`
    }).join('')
    grid.querySelectorAll('[data-pick-card-style]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const rect = btn.getBoundingClientRect()
        setCardStyle(btn.dataset.pickCardStyle, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
      })
    })
  }

  renderTopbarCardStyleMenu()
}

function syncPaletteGridUI() {
  const grid = document.getElementById('foundations-palette-grid')
  if (!grid) return
  grid.innerHTML = PRESETS.map((p) => {
    const s = schemeFor(p.id, state.tone === 'dark', state.customSeeds)
    const selected = state.palette === p.id
    return `
      <button type="button" class="wl-palette-card ${selected ? 'is-selected' : ''}" data-grid-palette="${p.id}"
        style="background:${s.surfaceContainerLow};border-color:${selected ? s.primary : s.outlineVariant};color:${s.onSurface}">
        <div class="wl-palette-card-top">
          <span class="wl-palette-card-dots">
            <span class="wl-palette-card-dot" style="background:${s.primary}"></span>
            <span class="wl-palette-card-dot" style="background:${s.secondary}"></span>
            <span class="wl-palette-card-dot" style="background:${s.tertiary}"></span>
          </span>
          <span class="wl-palette-card-check" style="background:${s.primary};color:${s.onPrimary}">${iconSvg('check', 12, 3)}</span>
        </div>
        <span class="wl-palette-card-name">${state.locale === 'en' ? p.en : `${p.zh} · ${p.en}`}</span>
      </button>`
  }).join('')
  grid.querySelectorAll('[data-grid-palette]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const rect = btn.getBoundingClientRect()
      setAppearance(btn.dataset.gridPalette, state.tone, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
    })
  })
  // Sync custom RGB inputs
  const seedInputs = document.querySelectorAll('[data-custom-seed-idx]')
  seedInputs.forEach((input) => {
    const idx = Number(input.dataset.customSeedIdx)
    const hex = intToHex(state.customSeeds[idx])
    input.value = hex
    const label = document.querySelector(`[data-custom-seed-hex="${idx}"]`)
    if (label) label.textContent = hex
  })
  renderTopbarPaletteMenu()
}

const TOKEN_LIST = [
  '--wl-primary', '--wl-on-primary', '--wl-primary-container', '--wl-on-primary-container',
  '--wl-secondary', '--wl-secondary-container', '--wl-tertiary', '--wl-tertiary-container',
  '--wl-background', '--wl-surface', '--wl-surface-container-low', '--wl-surface-container',
  '--wl-surface-container-high', '--wl-surface-container-highest', '--wl-on-surface', '--wl-on-surface-variant',
  '--wl-outline', '--wl-outline-variant', '--wl-error', '--wl-error-container',
  '--wl-success-bg', '--wl-warning-bg', '--wl-info-bg',
  '--wl-chart-series-1', '--wl-chart-series-2', '--wl-chart-series-3', '--wl-chart-series-4',
  '--wl-chart-series-5', '--wl-chart-series-6', '--wl-chart-series-7', '--wl-chart-series-8',
  '--wl-font', '--wl-text-body', '--wl-text-page',
  '--wl-r-xs', '--wl-r-sm', '--wl-r-md', '--wl-r-lg', '--wl-r-xl', '--wl-r-pill',
  '--wl-dur-fast', '--wl-dur-component', '--wl-dur-layout', '--wl-dur-page-enter', '--wl-dur-theme-reveal', '--wl-ease-layout',
]

function refreshTokenTable() {
  const tbody = document.getElementById('foundations-token-tbody')
  if (!tbody) return
  const cs = getComputedStyle(document.documentElement)
  tbody.innerHTML = TOKEN_LIST.map((name) => {
    const val = cs.getPropertyValue(name).trim()
    const isColor = /^#|rgb|hsl|color-mix/i.test(val)
    return `<tr><td><code>${name}</code></td><td class="wl-mono">${
      isColor ? `<span class="wl-dh-token-cell-preview"><span class="wl-dh-token-dot" style="background:var(${name})"></span><span>${escapeHtml(val)}</span></span>` : escapeHtml(val)
    }</td></tr>`
  }).join('')
}

/* ============================================================================
   Interactive Controls Wiring (Slider, Select, Checkbox, CheckGroup, Switch, Table, etc.)
   ============================================================================ */
function bindSliders(scope = document) {
  scope.querySelectorAll('[data-wl-slider]').forEach((wrap) => {
    const input = wrap.querySelector('.wl-slider-native')
    const fill = wrap.querySelector('.wl-slider-fill')
    const thumb = wrap.querySelector('.wl-slider-thumb')
    if (!input || !fill || !thumb) return
    let pointerDown = false
    let startX = 0
    const updateVisual = () => {
      const min = Number(input.min || 0), max = Number(input.max || 100), val = Number(input.value || 0)
      const pct = max > min ? ((val - min) / (max - min)) * 100 : 0
      fill.style.width = `${pct}%`
      thumb.style.left = `${pct}%`
      const outId = wrap.dataset.output
      if (outId) {
        const out = document.getElementById(outId)
        if (out) out.textContent = `${val}${wrap.dataset.unit || ''}`
      }
    }
    input.addEventListener('pointerdown', (e) => { pointerDown = true; startX = e.clientX; wrap.classList.remove('is-dragging') })
    input.addEventListener('pointermove', (e) => { if (pointerDown && Math.abs(e.clientX - startX) > 4) wrap.classList.add('is-dragging') })
    const end = () => { pointerDown = false; wrap.classList.remove('is-dragging') }
    input.addEventListener('pointerup', end)
    input.addEventListener('pointercancel', end)
    input.addEventListener('blur', end)
    input.addEventListener('input', updateVisual)
    updateVisual()
  })
}

function bindSelects(scope = document) {
  const closeAll = (except) => {
    document.querySelectorAll('[data-wl-select]').forEach((root) => {
      if (root === except) return
      root.querySelector('.wl-select-trigger')?.setAttribute('aria-expanded', 'false')
      const pop = root.querySelector('.wl-select-popover')
      if (pop) closePopoverAnimated(pop)
    })
  }

  scope.querySelectorAll('[data-wl-select]').forEach((root) => {
    const trigger = root.querySelector('.wl-select-trigger')
    const pop = root.querySelector('.wl-select-popover')
    const valueEl = root.querySelector('.wl-select-value')
    if (!trigger || !pop || trigger.disabled) return
    let activeIdx = -1
    const opts = () => Array.from(pop.querySelectorAll('.wl-select-option'))
    const syncHighlight = () => opts().forEach((o, i) => o.classList.toggle('is-highlighted', i === activeIdx))

    const openMenu = () => {
      closeAll(root)
      const rect = trigger.getBoundingClientRect()
      const below = window.innerHeight - rect.bottom - 16
      const above = rect.top - 16
      const dropUp = below < 220 && above > below
      pop.classList.toggle('is-dropup', dropUp)
      pop.style.maxHeight = `${Math.max(120, Math.min(260, Math.floor((dropUp ? above : below) - 10)))}px`
      openPopoverAnimated(pop)
      trigger.setAttribute('aria-expanded', 'true')
      activeIdx = Math.max(0, opts().findIndex((o) => o.classList.contains('is-selected')))
      syncHighlight()
    }
    const closeMenu = (focusTrigger = false) => {
      closePopoverAnimated(pop)
      trigger.setAttribute('aria-expanded', 'false')
      activeIdx = -1
      syncHighlight()
      if (focusTrigger) trigger.focus()
    }
    const choose = (optBtn) => {
      const val = optBtn.dataset.optionValue ?? ''
      root.dataset.value = val
      if (valueEl) {
        valueEl.textContent = optBtn.querySelector('span')?.textContent || val
        valueEl.classList.remove('wl-select-placeholder')
      }
      opts().forEach((o) => {
        const sel = o === optBtn
        o.classList.toggle('is-selected', sel)
        const existingIcon = o.querySelector('svg.wl-icon')
        if (sel && !existingIcon) o.insertAdjacentHTML('beforeend', iconSvg('check', 15, 2.6))
        else if (!sel && existingIcon) existingIcon.remove()
      })
      closeMenu(true)
      root.dispatchEvent(new CustomEvent('wl-change', { detail: { value: val }, bubbles: true }))
    }

    const isOpen = () => trigger.getAttribute('aria-expanded') === 'true'
    trigger.addEventListener('click', () => (isOpen() ? closeMenu() : openMenu()))
    trigger.addEventListener('keydown', (e) => {
      const list = opts()
      if (e.key === 'Escape' && isOpen()) { e.preventDefault(); closeMenu(true) }
      else if (e.key === 'Tab') closeMenu(false)
      else if (e.key === 'ArrowDown') { e.preventDefault(); if (!isOpen()) openMenu(); else if (list.length) { activeIdx = (activeIdx + 1) % list.length; syncHighlight() } }
      else if (e.key === 'ArrowUp') { e.preventDefault(); if (!isOpen()) openMenu(); else if (list.length) { activeIdx = (activeIdx - 1 + list.length) % list.length; syncHighlight() } }
      else if (e.key === 'Home' && isOpen() && list.length) { e.preventDefault(); activeIdx = 0; syncHighlight() }
      else if (e.key === 'End' && isOpen() && list.length) { e.preventDefault(); activeIdx = list.length - 1; syncHighlight() }
      else if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault()
        if (!isOpen()) openMenu()
        else if (activeIdx >= 0 && list[activeIdx]) choose(list[activeIdx])
        else closeMenu(true)
      }
    })
    opts().forEach((o, i) => {
      o.addEventListener('mouseenter', () => { activeIdx = i; syncHighlight() })
      o.addEventListener('click', () => choose(o))
    })
  })

  document.addEventListener('pointerdown', (e) => {
    if (!(e.target instanceof Element) || !e.target.closest('[data-wl-select]')) closeAll(null)
  })
}

function bindComponentDemos() {
  // Toast demo buttons
  document.querySelectorAll('[data-demo-toast]').forEach((btn) => {
    btn.addEventListener('click', () => {
      toastCtrl.show(t(`固定组件示例：触发了 ${btn.dataset.demoToast} 操作`, `Fixed component example: triggered ${btn.dataset.demoToast}`))
    })
  })

  // Button minWidth + minLoadingMs demo
  const loadBtn = document.getElementById('demo-btn-loading-trigger')
  let loadBtnWidthAnim = null
  const animateLoadBtnChange = (fromW, labelEl, iconSlotEl) => {
    if (prefersReducedMotion() || motionState.uiStyle === 'none') return
    if (typeof labelEl?.animate === 'function') {
      labelEl.animate(
        [
          { opacity: 0.32, transform: 'translateY(3px)' },
          { opacity: 1, transform: 'translateY(0px)' },
        ],
        { duration: 210, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' },
      )
    }
    if (typeof iconSlotEl?.firstElementChild?.animate === 'function') {
      iconSlotEl.firstElementChild.animate(
        [
          { opacity: 0, transform: 'scale(0.56) rotate(-26deg)' },
          { opacity: 1, transform: 'scale(1) rotate(0deg)' },
        ],
        { duration: Math.max(120, motionState.iconDuration), easing: 'cubic-bezier(0.4, 0, 0.2, 1)' },
      )
    }
    const toW = loadBtn.offsetWidth || Math.ceil(loadBtn.getBoundingClientRect().width)
    if (fromW > 0 && Math.abs(toW - fromW) > 1 && Math.abs(toW - fromW) < 280 && typeof loadBtn.animate === 'function') {
      try { loadBtnWidthAnim?.cancel() } catch {}
      loadBtnWidthAnim = loadBtn.animate(
        [{ width: `${fromW}px` }, { width: `${toW}px` }],
        { duration: 240, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' },
      )
    }
  }
  loadBtn?.addEventListener('click', () => {
    if (loadBtn.disabled) return
    const width = loadBtn.offsetWidth || Math.ceil(loadBtn.getBoundingClientRect().width)
    const iconSlot = loadBtn.querySelector('.wl-btn-icon-slot')
    const label = loadBtn.querySelector('.wl-btn-label')
    const prevLabelHtml = label.innerHTML
    loadBtn.style.minWidth = `${width}px`
    loadBtn.disabled = true
    loadBtn.classList.add('is-disabled', 'is-loading')
    iconSlot.innerHTML = '<span class="wl-btn-spinner-wrap"><span class="wl-spinner" style="width:16px;height:16px"></span></span>'
    label.textContent = t('处理中…', 'Processing…')
    animateLoadBtnChange(width, label, iconSlot)
    const hold = prefersReducedMotion() ? 180 : 720
    window.setTimeout(() => {
      const fromW = loadBtn.offsetWidth || Math.ceil(loadBtn.getBoundingClientRect().width)
      loadBtn.disabled = false
      loadBtn.classList.remove('is-disabled', 'is-loading')
      loadBtn.style.minWidth = ''
      iconSlot.innerHTML = iconSvg('build', 16)
      label.innerHTML = prevLabelHtml
      animateLoadBtnChange(fromW, label, iconSlot)
      toastCtrl.show(t('按钮加载态已平滑恢复（宽度未跳动）', 'Button loading state restored without width shift'))
    }, hold)
  })

  // WlInput per-char typing, animated clear & copy
  const toggleActionButton = (btn, visible) => {
    if (!btn) return
    const wasHidden = btn.hidden
    if (visible && wasHidden) {
      btn.hidden = false
      if (!prefersReducedMotion() && motionState.uiStyle !== 'none' && typeof btn.animate === 'function') {
        btn.animate(
          [
            { opacity: 0, transform: 'scale(0.66)' },
            { opacity: 1, transform: 'scale(1)' },
          ],
          { duration: 160, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' },
        )
      }
    } else if (!visible && !wasHidden) {
      if (prefersReducedMotion() || motionState.uiStyle === 'none' || typeof btn.animate !== 'function') {
        btn.hidden = true
        return
      }
      const anim = btn.animate(
        [
          { opacity: 1, transform: 'scale(1)' },
          { opacity: 0, transform: 'scale(0.66)' },
        ],
        { duration: 150, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
      )
      anim.onfinish = () => { btn.hidden = true; anim.cancel() }
    }
  }

  document.querySelectorAll('[data-wl-input]').forEach((root) => {
    const input = root.querySelector('.wl-input-native')
    const fxLayer = root.querySelector('.wl-input-fx-layer')
    const clearBtn = root.querySelector('[data-input-clear]')
    const copyBtn = root.querySelector('[data-input-copy]')
    if (!input) return
    let prevVal = input.value
    let composing = false

    const syncActions = () => {
      const hasVal = input.value.length > 0
      toggleActionButton(clearBtn, hasVal && !input.disabled && !input.readOnly)
      toggleActionButton(copyBtn, hasVal)
    }
    syncActions()

    input.addEventListener('compositionstart', () => { composing = true })
    input.addEventListener('compositionend', () => {
      composing = false
      if (input.value !== prevVal) {
        animateInputEdit(input, fxLayer, prevVal, input.value)
        prevVal = input.value
        syncActions()
      }
    })
    input.addEventListener('input', () => {
      if (!composing && input.value !== prevVal) {
        animateInputEdit(input, fxLayer, prevVal, input.value)
        prevVal = input.value
      }
      syncActions()
    })

    clearBtn?.addEventListener('click', () => {
      if (input.disabled || input.readOnly) return
      const prev = input.value
      if (prev) animateInputClear(input, fxLayer, prev)
      input.value = ''
      prevVal = ''
      syncActions()
      input.dispatchEvent(new Event('input', { bubbles: true }))
      input.focus()
    })
    let copyTimer = 0
    let isCopied = false
    copyBtn?.addEventListener('click', async () => {
      if (!input.value) return
      try { await navigator.clipboard?.writeText(input.value) } catch {}
      clearTimeout(copyTimer)
      if (!isCopied) {
        isCopied = true
        swapIconEl(copyBtn, 'check', 15)
      }
      toastCtrl.show(t('已复制到剪贴板', 'Copied to clipboard'))
      copyTimer = window.setTimeout(() => {
        copyTimer = 0
        isCopied = false
        swapIconEl(copyBtn, 'copy', 15)
      }, 1400)
    })
  })

  // WlNumberInput stepper with directional roll + per-char typing
  document.querySelectorAll('[data-wl-number]').forEach((root) => {
    const input = root.querySelector('.wl-input-native')
    const fxLayer = root.querySelector('.wl-input-fx-layer')
    if (!input) return
    const min = Number(root.dataset.min), max = Number(root.dataset.max), step = Number(root.dataset.step || 1)
    let prevVal = input.value
    const syncBtns = () => {
      const v = Number(input.value)
      root.querySelector('[data-step-delta="-1"]').disabled = v <= min
      root.querySelector('[data-step-delta="1"]').disabled = v >= max
    }
    root.querySelectorAll('[data-step-delta]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const delta = Number(btn.dataset.stepDelta)
        const curr = Number(input.value || 0)
        const next = Math.max(min, Math.min(max, curr + delta * step))
        if (next === curr) return
        animateInputStep(input, fxLayer, String(curr), String(next), delta > 0 ? 1 : -1)
        input.value = String(next)
        prevVal = input.value
        syncBtns()
      })
    })
    input.addEventListener('input', () => {
      if (input.value !== prevVal) {
        animateInputEdit(input, fxLayer, prevVal, input.value)
        prevVal = input.value
      }
      syncBtns()
    })
    syncBtns()
  })

  // WlPasswordInput visibility toggle with eye icon transition + text blur-morph + per-char typing
  document.querySelectorAll('[data-wl-password]').forEach((root) => {
    const input = root.querySelector('.wl-input-native')
    const fxLayer = root.querySelector('.wl-input-fx-layer')
    const btn = root.querySelector('[data-password-toggle]')
    if (!input) return
    let prevVal = input.value
    let composing = false

    input.addEventListener('compositionstart', () => { composing = true })
    input.addEventListener('compositionend', () => {
      composing = false
      if (input.value !== prevVal) {
        animateInputEdit(input, fxLayer, prevVal, input.value, { masked: input.type === 'password' })
        prevVal = input.value
      }
    })
    input.addEventListener('input', () => {
      if (!composing && input.value !== prevVal) {
        animateInputEdit(input, fxLayer, prevVal, input.value, { masked: input.type === 'password' })
        prevVal = input.value
      }
    })

    btn?.addEventListener('click', () => {
      const nextShow = input.type === 'password'
      input.type = nextShow ? 'text' : 'password'
      btn.setAttribute('aria-pressed', String(nextShow))
      swapIconEl(btn, nextShow ? 'eye-off' : 'eye', 16)
      animatePasswordToggle(input, nextShow)
    })
  })

  // WlCheckbox
  document.querySelectorAll('[data-wl-checkbox]').forEach((box) => {
    const toggle = () => {
      if (box.classList.contains('is-indeterminate')) {
        box.classList.remove('is-indeterminate')
        box.classList.add('is-checked')
        box.setAttribute('aria-checked', 'true')
      } else {
        const next = !box.classList.contains('is-checked')
        box.classList.toggle('is-checked', next)
        box.setAttribute('aria-checked', String(next))
      }
    }
    box.addEventListener('click', toggle)
    box.addEventListener('keydown', (e) => { if (e.key === ' ' || e.key === 'Enter') { e.preventDefault(); toggle() } })
  })

  // WlCheckCard standalone
  document.querySelectorAll('[data-wl-check-card]').forEach((card) => {
    card.addEventListener('click', () => {
      const next = !card.classList.contains('is-checked')
      card.classList.toggle('is-checked', next)
      card.setAttribute('aria-pressed', String(next))
    })
  })

  // WlCheckGroup with segmented batch toggle + staggered wave
  document.querySelectorAll('[data-wl-check-group]').forEach((wrap) => {
    const toggleBox = wrap.querySelector('.wl-batch-toggle')
    const countEl = wrap.querySelector('[data-batch-count]')
    const items = Array.from(wrap.querySelectorAll('[data-group-item]'))
    const allBtn = wrap.querySelector('[data-batch-action="all"]')
    const noneBtn = wrap.querySelector('[data-batch-action="none"]')
    let waveTimer = 0

    const sync = () => {
      const checked = items.filter((el) => el.classList.contains('is-checked')).length
      const all = checked === items.length, none = checked === 0
      toggleBox.classList.toggle('is-all', all)
      toggleBox.classList.toggle('is-none', none)
      toggleBox.classList.toggle('is-partial', !all && !none)
      allBtn.classList.toggle('is-active', all); allBtn.disabled = all; allBtn.setAttribute('aria-pressed', String(all))
      noneBtn.classList.toggle('is-active', none); noneBtn.disabled = none; noneBtn.setAttribute('aria-pressed', String(none))
      countEl.textContent = `${checked} / ${items.length}`
    }
    const triggerWave = () => {
      clearTimeout(waveTimer)
      items.forEach((el, i) => { el.style.transitionDelay = `${Math.min(i * 24, 150)}ms` })
      waveTimer = window.setTimeout(() => items.forEach((el) => { el.style.transitionDelay = '' }), 340)
    }
    items.forEach((el) => el.addEventListener('click', () => {
      const next = !el.classList.contains('is-checked')
      el.classList.toggle('is-checked', next)
      el.setAttribute('aria-pressed', String(next))
      sync()
    }))
    allBtn.addEventListener('click', () => { triggerWave(); items.forEach((el) => { el.classList.add('is-checked'); el.setAttribute('aria-pressed', 'true') }); sync() })
    noneBtn.addEventListener('click', () => { triggerWave(); items.forEach((el) => { el.classList.remove('is-checked'); el.setAttribute('aria-pressed', 'false') }); sync() })
    sync()
  })

  // WlSwitch
  document.querySelectorAll('[data-wl-switch]').forEach((field) => {
    const btn = field.querySelector('.wl-switch')
    const toggle = () => {
      const next = !btn.classList.contains('is-on')
      btn.classList.toggle('is-on', next)
      btn.setAttribute('aria-checked', String(next))
    }
    field.addEventListener('click', toggle)
    btn.addEventListener('click', (e) => { e.stopPropagation(); toggle() })
  })

  // WlFileDropzone with smooth height lock + swap transition
  const dz = document.getElementById('demo-dropzone')
  const dzInput = document.getElementById('demo-dropzone-input')
  const dzClear = document.getElementById('demo-dropzone-clear')
  if (dz && dzInput) {
    let heightTimer = 0
    const swapDropzoneContent = (hasFile, nextHtml) => {
      const startH = Math.round(dz.getBoundingClientRect().height)
      const oldStage = dz.querySelector('#demo-dropzone-stage')
      const animate = !prefersReducedMotion() && motionState.uiStyle !== 'none' && typeof HTMLElement.prototype.animate === 'function'
      const lockHeight = animate && motionState.layoutEnabled && motionState.layoutStyle !== 'none'

      const commitSwap = () => {
        if (lockHeight && startH > 0) dz.style.height = `${startH}px`
        dz.classList.toggle('is-has-file', hasFile)
        if (oldStage) oldStage.outerHTML = nextHtml
        else dz.insertAdjacentHTML('beforeend', nextHtml)
        const nextStage = dz.querySelector('#demo-dropzone-stage')

        if (lockHeight && startH > 0) {
          dz.style.height = 'auto'
          const nextH = Math.round(dz.getBoundingClientRect().height)
          dz.style.height = `${startH}px`
          void dz.offsetHeight
          dz.style.height = `${nextH}px`
          clearTimeout(heightTimer)
          heightTimer = window.setTimeout(() => { dz.style.height = '' }, motionState.layoutDuration + 60)
        }
        if (animate && nextStage) {
          nextStage.animate(
            [
              { opacity: 0, transform: 'translateY(8px) scale(0.985)', filter: 'blur(2px)' },
              { opacity: 1, transform: 'translateY(0px) scale(1)', filter: 'blur(0px)' },
            ],
            { duration: Math.min(260, Math.max(150, motionState.uiDuration)), easing: 'cubic-bezier(0.22, 1, 0.36, 1)' },
          )
        }
        toggleActionButton(dzClear, hasFile)
      }

      if (animate && oldStage) {
        const leave = oldStage.animate(
          [
            { opacity: 1, transform: 'translateY(0px) scale(1)', filter: 'blur(0px)' },
            { opacity: 0, transform: 'translateY(-6px) scale(0.985)', filter: 'blur(2px)' },
          ],
          { duration: Math.min(160, Math.max(95, Math.round(motionState.uiDuration * 0.56))), easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
        )
        leave.onfinish = commitSwap
        leave.oncancel = commitSwap
      } else {
        commitSwap()
      }
    }

    const formatSize = (bytes) => (bytes < 1024 ? `${bytes} B` : bytes < 1048576 ? `${(bytes / 1024).toFixed(1)} KB` : `${(bytes / 1048576).toFixed(2)} MB`)
    const setFile = (name, sizeBytes) => {
      const sizeText = `${formatSize(sizeBytes)} · ${t('可更换文件', 'Click to replace')}`
      swapDropzoneContent(true, `
        <div class="wl-dropzone-file" id="demo-dropzone-stage">
          <div class="wl-dropzone-file-meta">
            <span class="wl-dropzone-icon">${iconSvg('upload', 20)}</span>
            <div class="wl-dropzone-file-info">
              <span class="wl-dropzone-file-name" data-wl-tooltip="${escapeHtml(name)}" data-wl-tooltip-truncated="true">${escapeHtml(name)}</span>
              <span class="wl-dropzone-file-size">${escapeHtml(sizeText)}</span>
            </div>
          </div>
        </div>`)
    }
    const clearFile = () => {
      dzInput.value = ''
      swapDropzoneContent(false, `
        <div class="wl-dropzone-empty" id="demo-dropzone-stage">
          <span class="wl-dropzone-icon">${iconSvg('upload', 20)}</span>
          <span class="wl-dropzone-title" data-zh="点击选择或拖拽示例 .wasm 文件" data-en="Click or drop a sample .wasm file">${escapeHtml(t('点击选择或拖拽示例 .wasm 文件', 'Click or drop a sample .wasm file'))}</span>
          <span class="wl-dropzone-hint" data-zh="仅浏览器本地演示，不上传至任何服务器" data-en="Local browser preview only; never uploaded">${escapeHtml(t('仅浏览器本地演示，不上传至任何服务器', 'Local browser preview only; never uploaded'))}</span>
        </div>`)
    }
    dz.addEventListener('click', () => dzInput.click())
    dz.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); dzInput.click() } })
    dz.addEventListener('dragover', (e) => { e.preventDefault(); dz.classList.add('is-dragging') })
    dz.addEventListener('dragleave', () => dz.classList.remove('is-dragging'))
    dz.addEventListener('drop', (e) => {
      e.preventDefault(); dz.classList.remove('is-dragging')
      const f = e.dataTransfer?.files?.[0]
      if (f) setFile(f.name, f.size)
    })
    dzInput.addEventListener('change', () => {
      const f = dzInput.files?.[0]
      if (f) setFile(f.name, f.size)
      dzInput.value = ''
    })
    dzClear.addEventListener('click', (e) => { e.stopPropagation(); clearFile() })
  }

  // Embedded WlSidebar demo
  const embToggle = document.getElementById('demo-sidebar-toggle')
  const embAside = document.getElementById('demo-embedded-sidebar')
  const embNav = embAside?.querySelector('[data-embedded-nav]')
  const embInd = embAside?.querySelector('[data-embedded-indicator]')
  const syncEmbeddedIndicator = () => syncSelectionIndicator(embNav, embInd, '.wl-sidebar-item.is-active')
  embNav?.addEventListener('transitionend', (e) => {
    if (e.propertyName === 'height' || e.propertyName === 'gap' || e.propertyName === 'margin-bottom') syncEmbeddedIndicator()
  })
  embToggle?.addEventListener('click', () => {
    embAside.classList.toggle('is-collapsed')
    window.setTimeout(syncEmbeddedIndicator, 270)
  })
  embNav?.querySelectorAll('[data-embedded-item]').forEach((item) => {
    item.addEventListener('click', (e) => {
      e.preventDefault()
      embNav.querySelectorAll('[data-embedded-item]').forEach((x) => x.classList.remove('is-active'))
      item.classList.add('is-active')
      syncEmbeddedIndicator()
    })
  })
  window.addEventListener('resize', syncEmbeddedIndicator, { passive: true })
  document.querySelectorAll('#shell-sidebar-nav .wl-sidebar-item[data-nav-view="nav-layout"]').forEach((item) => {
    item.addEventListener('click', () => requestAnimationFrame(syncEmbeddedIndicator))
  })

  // WlVerticalTabs demo with directional slide + height lock
  const vtabs = document.getElementById('demo-vtabs')
  if (vtabs) {
    const list = vtabs.querySelector('[data-vtabs-list]')
    const ind = vtabs.querySelector('[data-vtabs-indicator]')
    const content = vtabs.querySelector('[data-vtabs-content]')
    const tabs = Array.from(vtabs.querySelectorAll('[data-vtab]'))
    const panes = {
      overview: { title: () => t('总览视图（支持方向性滑动 + 高度锁）', 'Overview pane (directional slide + height lock)'), body: () => t('点击左侧或使用方向键切换页签，容器锁定过渡高度，避免页面下方内容跳动。', 'Switch tabs with pointer or arrow keys; container locks height during transition to prevent layout jump.') },
      sections: { title: () => t('Sections 段落分布 (14)', 'Sections breakdown (14)'), body: () => t('包含 code、data、custom、type、import、export 等标准 Wasm 段落分布示例。\n\n本面板高度更高，用于验证容器 min-height 平滑过渡。', 'Displays code, data, custom, type, import, and export Wasm sections.\n\nTaller content demonstrates smooth container min-height transition.') },
      functions: { title: () => t('Functions 函数索引 (60)', 'Functions index (60)'), body: () => t('列出按体积排序的内部与导出函数。', 'Lists internal and exported functions sorted by byte size.') },
    }
    let currentIdx = 0
    const selectIdx = (idx) => {
      if (idx === currentIdx) return
      const down = idx > currentIdx
      currentIdx = idx
      tabs.forEach((btn, i) => {
        btn.classList.toggle('is-active', i === idx)
        btn.setAttribute('aria-selected', String(i === idx))
      })
      syncSelectionIndicator(list, ind, '.wl-vtabs-tab.is-active')
      const key = tabs[idx].dataset.vtab
      const startH = Math.max(160, Math.round(content.getBoundingClientRect().height))
      if (motionState.layoutEnabled) content.style.minHeight = `${startH}px`
      content.innerHTML = `<div class="wl-vtabs-pane"><div class="wl-panel"><div class="wl-section-title">${escapeHtml(panes[key].title())}</div><p class="wl-section-sub" style="white-space:pre-line">${escapeHtml(panes[key].body())}</p></div></div>`
      const pane = content.firstElementChild
      const nextH = Math.max(160, Math.round(pane.getBoundingClientRect().height))
      if (motionState.layoutEnabled) {
        void content.offsetHeight
        content.style.minHeight = `${nextH}px`
        window.setTimeout(() => { content.style.minHeight = '' }, motionState.layoutDuration + 40)
      }
      if (!prefersReducedMotion() && typeof pane.animate === 'function') {
        pane.animate([
          { opacity: 0, transform: `translateY(${down ? 8 : -8}px)` },
          { opacity: 1, transform: 'translateY(0)' },
        ], { duration: 220, easing: 'cubic-bezier(0.4, 0, 0.2, 1)' })
      }
    }
    tabs.forEach((btn, i) => {
      btn.addEventListener('click', () => selectIdx(i))
      btn.addEventListener('keydown', (e) => {
        if (e.key === 'ArrowDown') { e.preventDefault(); const n = (i + 1) % tabs.length; selectIdx(n); tabs[n].focus() }
        else if (e.key === 'ArrowUp') { e.preventDefault(); const n = (i - 1 + tabs.length) % tabs.length; selectIdx(n); tabs[n].focus() }
        else if (e.key === 'Home') { e.preventDefault(); selectIdx(0); tabs[0].focus() }
        else if (e.key === 'End') { e.preventDefault(); selectIdx(tabs.length - 1); tabs[tabs.length - 1].focus() }
      })
    })
    vtabs.querySelector('[data-vtabs-collapse]')?.addEventListener('click', (e) => {
      const collapsed = vtabs.classList.toggle('is-collapsed')
      e.currentTarget.setAttribute('aria-expanded', String(!collapsed))
      window.setTimeout(() => syncSelectionIndicator(list, ind, '.wl-vtabs-tab.is-active'), 270)
    })
  }

  // WlReveal & Chart Disclosure
  const revealBtn = document.getElementById('demo-reveal-btn')
  const revealBox = document.getElementById('demo-reveal-box')
  revealBtn?.addEventListener('click', () => {
    const open = revealBox.classList.toggle('is-open')
    revealBtn.setAttribute('aria-expanded', String(open))
    if (open) revealBox.removeAttribute('aria-hidden')
    else revealBox.setAttribute('aria-hidden', 'true')
    const inner = revealBox.querySelector('.wl-reveal-inner')
    if (inner) inner.inert = !open
  })

  document.querySelectorAll('[data-chart-disclosure]').forEach((box) => {
    const btn = box.querySelector('.wl-chart-data-toggle')
    const reveal = box.querySelector(':scope > .wl-reveal')
    const inner = reveal?.querySelector(':scope > .wl-reveal-inner')
    btn?.addEventListener('click', () => {
      const open = !box.classList.contains('is-open')
      box.classList.toggle('is-open', open)
      btn.setAttribute('aria-expanded', String(open))
      reveal?.classList.toggle('is-open', open)
      if (reveal) { if (open) reveal.removeAttribute('aria-hidden'); else reveal.setAttribute('aria-hidden', 'true') }
      if (inner) inner.inert = !open
    })
  })

  // WlTable interactive search, sort, pagination, page jump
  initTableDemo()

  // WlTextTransition live demo
  const textSamples = [
    ['Compatibility Matrix matched 4 AOT Profiles', 184],
    ['Manifest Ed25519 signature envelope verified', 412],
    ['Wasmtime Cranelift & Pulley64 toolchains ready', 96],
  ]
  let textSampleIdx = 0
  document.getElementById('demo-text-trans-btn')?.addEventListener('click', () => {
    textSampleIdx = (textSampleIdx + 1) % textSamples.length
    const [copy, num] = textSamples[textSampleIdx]
    const stage = document.getElementById('demo-text-trans-stage')
    playTextTransitionOnElement(document.getElementById('demo-text-trans-content'), copy, motionState.contentTextStyle, motionState.textDuration, { container: stage, fixed: false })
    playTextTransitionOnElement(document.getElementById('demo-text-trans-number'), String(num), motionState.numberTextStyle, motionState.textDuration, { container: stage, fixed: false })
  })

  // WlCommandPalette, WlDialog & WlConfirmDialog demos
  document.getElementById('demo-open-cmd')?.addEventListener('click', openCommandPalette)
  document.getElementById('demo-open-dialog')?.addEventListener('click', openDemoDialog)
  document.getElementById('demo-open-confirm')?.addEventListener('click', openConfirmDialog)
  document.getElementById('demo-open-toast')?.addEventListener('click', () => {
    toastCtrl.show(t('固定通知示例：悬停或聚焦可暂停并重置 5 秒倒计时条', 'Sample toast: hover or focus to pause and reset the 5s bar'))
  })
}

function initTableDemo() {
  const searchEl = document.getElementById('demo-table-search')
  const tbody = document.getElementById('demo-table-body')
  const summaryEl = document.getElementById('demo-table-summary')
  const pagEl = document.getElementById('demo-table-pagination')
  const shell = document.getElementById('demo-table-shell')
  if (!tbody || !shell) return

  let query = ''
  let sortKey = 'size'
  let sortDir = 'desc'
  let page = 1
  const pageSize = 5

  const badgeClass = { succeeded: 'wl-badge-success', running: 'wl-badge-info', queued: 'wl-badge-neutral', warning: 'wl-badge-warning', failed: 'wl-badge-error' }

  const render = () => {
    const filtered = TABLE_FIXTURE_ROWS.filter((r) => !query || r.name.toLowerCase().includes(query) || r.status.includes(query))
    const sorted = [...filtered].sort((a, b) => {
      const av = a[sortKey], bv = b[sortKey]
      const cmp = typeof av === 'number' ? av - bv : String(av).localeCompare(String(bv))
      return sortDir === 'asc' ? cmp : -cmp
    })
    const totalPages = Math.max(1, Math.ceil(sorted.length / pageSize))
    if (page > totalPages) page = totalPages
    const slice = sorted.slice((page - 1) * pageSize, page * pageSize)

    summaryEl.textContent = `${sorted.length} / ${TABLE_FIXTURE_ROWS.length}`
    shell.querySelectorAll('[data-sort-icon]').forEach((icon) => {
      const active = icon.dataset.sortIcon === sortKey
      icon.classList.toggle('is-active', active)
      icon.classList.toggle('is-asc', active && sortDir === 'asc')
    })

    if (!slice.length) {
      tbody.innerHTML = `<tr><td colspan="3" class="wl-table-empty-cell"><div class="wl-empty-state is-compact"><div class="wl-empty-title">${escapeHtml(t('无匹配条目', 'No matching rows'))}</div></div></td></tr>`
    } else {
      tbody.innerHTML = slice.map((r) => `
        <tr class="is-clickable" tabindex="0" data-row-name="${escapeHtml(r.name)}">
          <td class="wl-mono">${escapeHtml(r.name)}</td>
          <td class="is-compact"><span class="wl-badge ${badgeClass[r.status] || 'wl-badge-neutral'}"><span class="wl-badge-dot"></span>${r.status}</span></td>
          <td class="is-right is-compact wl-mono">${r.size.toLocaleString()} B</td>
        </tr>`).join('')
      tbody.querySelectorAll('tr[data-row-name]').forEach((tr) => {
        const trigger = () => toastCtrl.show(t(`点击行：${tr.dataset.rowName}`, `Clicked row: ${tr.dataset.rowName}`))
        tr.addEventListener('click', trigger)
        tr.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); trigger() } })
      })
    }

    pagEl.innerHTML = `
      <div class="wl-table-page-nums">
        ${Array.from({ length: totalPages }, (_, i) => i + 1).map((n) => `<button type="button" class="wl-table-page-btn ${n === page ? 'is-active' : ''}" data-page="${n}">${n}</button>`).join('')}
      </div>
      <span class="wl-table-page-info">${page} / ${totalPages}</span>
      <div class="wl-table-jump">
        <span class="wl-table-jump-label">${escapeHtml(t('跳至', 'Go'))}</span>
        <input type="number" class="wl-table-jump-input" min="1" max="${totalPages}" value="${page}" aria-label="Jump page">
        <button type="button" class="wl-table-jump-btn">${escapeHtml(t('确认', 'OK'))}</button>
      </div>`
    pagEl.querySelectorAll('[data-page]').forEach((btn) => btn.addEventListener('click', () => { page = Number(btn.dataset.page); render() }))
    const jInput = pagEl.querySelector('.wl-table-jump-input')
    const goJump = () => { page = clampNum(jInput.value, 1, totalPages, page); render() }
    pagEl.querySelector('.wl-table-jump-btn')?.addEventListener('click', goJump)
    jInput?.addEventListener('keydown', (e) => { if (e.key === 'Enter') goJump() })
  }

  shell.querySelectorAll('th[data-sort-key]').forEach((th) => {
    th.addEventListener('click', () => {
      const key = th.dataset.sortKey
      if (sortKey === key) sortDir = sortDir === 'asc' ? 'desc' : 'asc'
      else { sortKey = key; sortDir = 'asc' }
      render()
    })
  })
  searchEl?.addEventListener('input', () => { query = searchEl.value.trim().toLowerCase(); page = 1; render() })
  render()
}

/* ============================================================================
   Command Palette (port of web/src/components/ui/WlCommandPalette.vue)
   ============================================================================ */
function openCommandPalette() {
  const host = document.getElementById('wl-dialog-host')
  if (!host) return
  if (document.getElementById('demo-cmd-backdrop')) {
    document.getElementById('demo-cmd-backdrop').remove()
    return
  }

  const commands = [
    ...Object.entries(VIEWS).map(([id, meta]) => ({
      id: `view-${id}`,
      group: t('视图', 'Views'),
      label: t(meta.titleZh, meta.titleEn),
      hint: `#${id}`,
      keywords: `${id} ${meta.titleZh} ${meta.titleEn} ${meta.groupZh} ${meta.groupEn}`,
      icon: meta.icon,
      run: () => switchView(id),
    })),
    ...COMPONENT_CATALOG.map((c) => ({
      id: `comp-${c.id}`,
      group: t('组件', 'Components'),
      label: c.id,
      hint: c.source,
      keywords: `${c.id} ${c.group} ${c.variants} ${c.states}`,
      icon: 'code',
      run: () => {
        switchView(c.group, false)
        requestAnimationFrame(() => document.getElementById(`comp-${c.id}`)?.scrollIntoView({ behavior: prefersReducedMotion() ? 'auto' : 'smooth', block: 'start' }))
      },
    })),
    {
      id: 'act-tone',
      group: t('快捷操作', 'Actions'),
      label: state.tone === 'dark' ? t('切换为日间模式', 'Switch to light mode') : t('切换为夜间模式', 'Switch to dark mode'),
      keywords: 'dark light theme tone',
      icon: state.tone === 'dark' ? 'sun' : 'moon',
      run: () => setAppearance(state.palette, state.tone === 'dark' ? 'light' : 'dark'),
    },
    {
      id: 'act-locale',
      group: t('快捷操作', 'Actions'),
      label: state.locale === 'zh' ? 'Switch interface to English' : '切换界面为简体中文',
      keywords: 'language locale zh en i18n',
      icon: 'globe',
      run: () => setLocale(state.locale === 'zh' ? 'en' : 'zh', true),
    },
    {
      id: 'act-sidebar',
      group: t('快捷操作', 'Actions'),
      label: state.sidebarCollapsed ? t('展开左侧导航栏', 'Expand left sidebar') : t('收起左侧导航栏', 'Collapse left sidebar'),
      keywords: 'sidebar collapse expand',
      icon: 'menu',
      run: () => setSidebarCollapsed(!state.sidebarCollapsed),
    },
  ]

  host.innerHTML = `
    <div class="wl-dialog-backdrop wl-cmd-backdrop" id="demo-cmd-backdrop">
      <div class="wl-cmd-palette wl-glass-strong" role="dialog" aria-modal="true" aria-label="${escapeHtml(t('命令面板', 'Command palette'))}" tabindex="-1">
        <div class="wl-cmd-head">
          <span class="wl-cmd-search-icon">${iconSvg('search', 17)}</span>
          <input id="demo-cmd-input" type="text" class="wl-cmd-input" placeholder="${escapeHtml(t('搜索组件、视图、主题或动效操作…', 'Search components, views, theme or motion actions…'))}" aria-label="${escapeHtml(t('搜索命令', 'Search commands'))}" />
          <kbd class="wl-kbd">Esc</kbd>
        </div>
        <div id="demo-cmd-list" class="wl-cmd-list" role="listbox" aria-label="${escapeHtml(t('命令列表', 'Command list'))}"></div>
      </div>
    </div>`

  const backdrop = document.getElementById('demo-cmd-backdrop')
  const panel = backdrop.querySelector('.wl-cmd-palette')
  const input = document.getElementById('demo-cmd-input')
  const listEl = document.getElementById('demo-cmd-list')
  let activeIdx = 0
  let current = commands
  let releaseFocus = null

  const close = () => {
    releaseFocus?.()
    backdrop.remove()
  }
  releaseFocus = pushModal(panel, close)
  backdrop.addEventListener('click', (e) => { if (e.target === backdrop) close() })

  if (!prefersReducedMotion() && typeof panel.animate === 'function') {
    backdrop.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 200, easing: 'cubic-bezier(0.4, 0, 0.2, 1)' })
    panel.animate([{ opacity: 0, transform: 'translateY(8px) scale(0.96)' }, { opacity: 1, transform: 'translateY(0) scale(1)' }], { duration: 220, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' })
  }

  const renderList = () => {
    const q = input.value.trim().toLowerCase()
    const terms = q ? q.split(/\s+/).filter(Boolean) : []
    current = !terms.length
      ? commands
      : commands.filter((c) => {
          const hay = `${c.label} ${c.group} ${c.hint || ''} ${c.keywords || ''}`.toLowerCase()
          return terms.every((term) => hay.includes(term))
        })
    if (activeIdx >= current.length) activeIdx = 0
    if (!current.length) {
      listEl.innerHTML = `<div class="wl-cmd-empty">${escapeHtml(t('没有匹配的命令', 'No matching commands'))}</div>`
      return
    }
    listEl.innerHTML = current.map((item, idx) => `
      <button type="button" role="option" class="wl-cmd-item ${idx === activeIdx ? 'is-active' : ''}" aria-selected="${idx === activeIdx}" data-cmd-idx="${idx}">
        <span class="wl-cmd-item-icon">${iconSvg(item.icon, 16)}</span>
        <span class="wl-cmd-item-main">
          <span class="wl-cmd-item-label">${escapeHtml(item.label)}</span>
          ${item.hint ? `<span class="wl-cmd-item-hint">${escapeHtml(item.hint)}</span>` : ''}
        </span>
        <span class="wl-cmd-item-meta"><span class="wl-cmd-item-group">${escapeHtml(item.group)}</span></span>
      </button>`).join('')
    listEl.querySelectorAll('[data-cmd-idx]').forEach((btn) => {
      const idx = Number(btn.dataset.cmdIdx)
      btn.addEventListener('mouseenter', () => {
        activeIdx = idx
        listEl.querySelectorAll('[data-cmd-idx]').forEach((b, i) => {
          b.classList.toggle('is-active', i === activeIdx)
          b.setAttribute('aria-selected', String(i === activeIdx))
        })
      })
      btn.addEventListener('click', () => { const cmd = current[idx]; close(); cmd?.run() })
    })
  }

  input.addEventListener('input', () => { activeIdx = 0; renderList() })
  input.addEventListener('keydown', (e) => {
    if (!current.length) return
    if (e.key === 'ArrowDown') { e.preventDefault(); activeIdx = (activeIdx + 1) % current.length; renderList() }
    else if (e.key === 'ArrowUp') { e.preventDefault(); activeIdx = (activeIdx - 1 + current.length) % current.length; renderList() }
    else if (e.key === 'Enter') { e.preventDefault(); const cmd = current[activeIdx]; close(); cmd?.run() }
  })

  renderList()
  requestAnimationFrame(() => input.focus())
}

/* ============================================================================
   Dialogs (WlDialog with htab height lock + WlConfirmDialog with busy hold)
   ============================================================================ */
function openDemoDialog() {
  const host = document.getElementById('wl-dialog-host')
  if (!host) return
  host.innerHTML = `
    <div class="wl-dialog-backdrop" id="demo-dialog-backdrop">
      <div class="wl-dialog-panel is-wide" role="dialog" aria-modal="true" aria-labelledby="demo-dialog-title" tabindex="-1">
        <div class="wl-dialog-header">
          <div class="wl-dialog-title-wrap">
            <span class="wl-dialog-icon is-primary" id="demo-dialog-icon">${iconSvg('sparkles', 18)}</span>
            <h2 id="demo-dialog-title" class="wl-dialog-title">${escapeHtml(t('对话框与方向性页签过渡', 'Dialog & Directional Tab Stage'))}</h2>
          </div>
          <button type="button" class="wl-btn wl-btn-icon wl-btn-sm" id="demo-dialog-close" aria-label="Close">${iconSvg('close', 14)}</button>
        </div>
        <div class="wl-dialog-body">
          <div class="wl-dh-dialog-tabs" role="tablist">
            <button type="button" class="wl-dh-dialog-tab is-active" role="tab" aria-selected="true" data-htab="latest">${escapeHtml(t('最新动态', 'Latest'))}</button>
            <button type="button" class="wl-dh-dialog-tab" role="tab" aria-selected="false" data-htab="history">${escapeHtml(t('版本历史', 'Version History'))}</button>
          </div>
          <div class="wl-dialog-tab-stage" id="demo-dialog-stage">
            <div class="wl-panel" data-htab-body>
              <div class="wl-section-title">v1.0.5</div>
              <p class="wl-section-sub">${escapeHtml(t('此弹窗复用 useModalFocus 焦点栈，支持 Tab 循环、Escape 关闭和焦点恢复。切换上方页签观察平滑高度与水平方向滑动过渡。', 'Uses the modal focus stack (Tab trap, Escape close, focus restore). Switch tabs above to observe height-locked horizontal directional slide.'))}</p>
            </div>
          </div>
        </div>
        <div class="wl-dialog-footer">
          <button type="button" class="wl-btn wl-btn-outlined" id="demo-dialog-done"><span class="wl-btn-label">${escapeHtml(t('关闭', 'Close'))}</span></button>
        </div>
      </div>
    </div>`

  const backdrop = document.getElementById('demo-dialog-backdrop')
  const panel = backdrop.querySelector('.wl-dialog-panel')
  let releaseFocus = null
  const close = () => { releaseFocus?.(); backdrop.remove() }
  releaseFocus = pushModal(panel, close)
  backdrop.addEventListener('click', (e) => { if (e.target === backdrop) close() })
  document.getElementById('demo-dialog-close')?.addEventListener('click', close)
  document.getElementById('demo-dialog-done')?.addEventListener('click', close)

  if (!prefersReducedMotion() && typeof panel.animate === 'function') {
    backdrop.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 220, easing: 'cubic-bezier(0.4, 0, 0.2, 1)' })
    panel.animate([{ opacity: 0, transform: 'translateY(8px) scale(0.96)' }, { opacity: 1, transform: 'translateY(0) scale(1)' }], { duration: 220, easing: 'cubic-bezier(0.4, 0, 0.2, 1)' })
  }

  let currentTab = 'latest'
  const stage = document.getElementById('demo-dialog-stage')
  const contentMap = {
    latest: () => `<div class="wl-panel"><div class="wl-section-title">v1.0.5</div><p class="wl-section-sub">${escapeHtml(t('此弹窗复用 useModalFocus 焦点栈，支持 Tab 循环、Escape 关闭和焦点恢复。切换上方页签观察平滑高度与水平方向滑动过渡。', 'Uses the modal focus stack (Tab trap, Escape close, focus restore). Switch tabs above to observe height-locked horizontal directional slide.'))}</p></div>`,
    history: () => `<div class="wl-panel"><div class="wl-section-title">${escapeHtml(t('历史版本（更高内容触发高度过渡）', 'Release History (taller content triggers height transition)'))}</div><div class="wl-notes-bullet"><span class="wl-notes-dot"></span><span>v1.0.5 — Table sorting/pagination polish, treemap contrast, ChillRound descender clearance</span></div><div class="wl-notes-bullet"><span class="wl-notes-dot"></span><span>v1.0.4 — Rounded chevron reveal transitions in chart disclosures</span></div><div class="wl-notes-bullet"><span class="wl-notes-dot"></span><span>v1.0.2 — Smooth height & directional slide transitions between dialog tabs</span></div></div>`,
  }
  backdrop.querySelectorAll('[data-htab]').forEach((tabBtn) => {
    tabBtn.addEventListener('click', () => {
      const next = tabBtn.dataset.htab
      if (next === currentTab) return
      const toRight = next === 'history'
      currentTab = next
      backdrop.querySelectorAll('[data-htab]').forEach((b) => {
        b.classList.toggle('is-active', b === tabBtn)
        b.setAttribute('aria-selected', String(b === tabBtn))
      })
      swapIconEl(document.getElementById('demo-dialog-icon'), next === 'history' ? 'layers' : 'sparkles', 18)
      const startH = Math.round(stage.getBoundingClientRect().height)
      if (motionState.layoutEnabled) { stage.style.height = `${startH}px`; stage.style.overflow = 'hidden' }
      stage.innerHTML = contentMap[next]()
      const child = stage.firstElementChild
      const nextH = Math.round(child.getBoundingClientRect().height)
      if (motionState.layoutEnabled) {
        void stage.offsetHeight
        stage.style.height = `${nextH}px`
        window.setTimeout(() => { stage.style.height = ''; stage.style.overflow = '' }, motionState.layoutDuration + 40)
      }
      if (!prefersReducedMotion() && typeof child.animate === 'function') {
        child.animate([
          { opacity: 0, transform: `translateX(${toRight ? 18 : -18}px)` },
          { opacity: 1, transform: 'translateX(0)' },
        ], { duration: motionState.uiDuration, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' })
      }
    })
  })
}

function openConfirmDialog() {
  const host = document.getElementById('wl-dialog-host')
  if (!host) return
  host.innerHTML = `
    <div class="wl-dialog-backdrop" id="demo-confirm-backdrop">
      <div class="wl-dialog-panel" role="dialog" aria-modal="true" aria-labelledby="demo-confirm-title" tabindex="-1">
        <div class="wl-dialog-header">
          <div class="wl-dialog-title-wrap">
            <span class="wl-dialog-icon is-danger">${iconSvg('warning', 18)}</span>
            <h2 id="demo-confirm-title" class="wl-dialog-title">${escapeHtml(t('固定确认示例', 'Confirm Action Example'))}</h2>
          </div>
          <button type="button" class="wl-btn wl-btn-icon wl-btn-sm" id="demo-confirm-x" aria-label="Close">${iconSvg('close', 14)}</button>
        </div>
        <div class="wl-dialog-body">
          <p>${escapeHtml(t('仅用于演示危险确认态与确认执行中的 persistent 锁定，不会删除任何文件。', 'Demonstrates danger confirmation and persistent lock while busy; no files are modified.'))}</p>
          <div class="wl-dialog-detail wl-mono">fixed-reference-example.wasm</div>
        </div>
        <div class="wl-dialog-footer">
          <button type="button" class="wl-btn wl-btn-outlined" id="demo-confirm-cancel"><span class="wl-btn-label">${escapeHtml(t('取消', 'Cancel'))}</span></button>
          <button type="button" class="wl-btn wl-btn-danger" id="demo-confirm-ok"><span class="wl-btn-label">${escapeHtml(t('确认示例', 'Confirm'))}</span></button>
        </div>
      </div>
    </div>`

  const backdrop = document.getElementById('demo-confirm-backdrop')
  const panel = backdrop.querySelector('.wl-dialog-panel')
  const okBtn = document.getElementById('demo-confirm-ok')
  const cancelBtn = document.getElementById('demo-confirm-cancel')
  const xBtn = document.getElementById('demo-confirm-x')
  let busy = false
  let releaseFocus = null
  const close = () => { if (busy) return; releaseFocus?.(); backdrop.remove() }
  releaseFocus = pushModal(panel, close)
  backdrop.addEventListener('click', (e) => { if (e.target === backdrop) close() })
  cancelBtn.addEventListener('click', close)
  xBtn.addEventListener('click', close)
  okBtn.addEventListener('click', () => {
    if (busy) return
    busy = true
    const w = okBtn.offsetWidth || Math.ceil(okBtn.getBoundingClientRect().width)
    okBtn.style.minWidth = `${w}px`
    okBtn.disabled = true; cancelBtn.disabled = true; xBtn.disabled = true
    okBtn.innerHTML = `<span class="wl-spinner" style="width:15px;height:15px"></span><span class="wl-btn-label">${escapeHtml(t('处理中…', 'Working…'))}</span>`
    window.setTimeout(() => {
      busy = false
      close()
      toastCtrl.show(t('固定确认示例完成（未执行真实删除）', 'Confirm example completed (no real deletion)'))
    }, 700)
  })
}

/* ============================================================================
   6-Channel Motion Studio Wiring
   ============================================================================ */
function initMotionStudio() {
  const syncMotionUI = () => {
    document.querySelectorAll('[data-pace]').forEach((btn) => btn.classList.toggle('is-active', btn.dataset.pace === motionState.pace))
    const fields = [
      ['motion-text-style', motionState.localeTextStyle],
      ['motion-layout-style', motionState.layoutStyle],
      ['motion-page-style', motionState.pageStyle],
      ['motion-icon-style', motionState.iconStyle],
      ['motion-theme-style', motionState.themeStyle],
      ['motion-ui-style', motionState.uiStyle],
    ]
    for (const [id, val] of fields) {
      const root = document.getElementById(id)
      if (!root) continue
      root.dataset.value = val
      const opt = root.querySelector(`[data-option-value="${val}"]`)
      if (opt) {
        const valueEl = root.querySelector('.wl-select-value')
        if (valueEl) valueEl.textContent = opt.querySelector('span')?.textContent || val
        root.querySelectorAll('.wl-select-option').forEach((o) => {
          const sel = o === opt
          o.classList.toggle('is-selected', sel)
          const ic = o.querySelector('svg.wl-icon')
          if (sel && !ic) o.insertAdjacentHTML('beforeend', iconSvg('check', 15, 2.6))
          else if (!sel && ic) ic.remove()
        })
      }
    }
    const durSlider = document.querySelector('#motion-dur-slider input')
    if (durSlider) {
      durSlider.value = String(motionState.textDuration)
      durSlider.dispatchEvent(new Event('input'))
    }
  }

  document.querySelectorAll('[data-pace]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const pace = btn.dataset.pace
      const preset = MOTION_PACE_PRESETS[pace]
      if (!preset) return
      Object.assign(motionState, { pace, ...preset })
      applyMotionCssVars(); saveMotion(); syncMotionUI()
      toastCtrl.show(t(`动效节奏已切换为 ${pace}`, `Motion pace set to ${pace}`))
    })
  })

  document.getElementById('motion-dur-slider')?.querySelector('input')?.addEventListener('input', (e) => {
    const base = clampNum(e.target.value, 120, 920, 360)
    motionState.pace = 'custom'
    motionState.textDuration = base
    motionState.layoutDuration = clampNum(base * 0.76, 110, 600, 260)
    motionState.pageDuration = clampNum(base * 0.82, 110, 600, 280)
    motionState.iconDuration = clampNum(base * 0.56, 100, 460, 200)
    motionState.themeDuration = clampNum(base * 1.2, 180, 920, 450)
    motionState.uiDuration = clampNum(base * 0.68, 100, 520, 240)
    applyMotionCssVars(); saveMotion()
    document.querySelectorAll('[data-pace]').forEach((btn) => btn.classList.remove('is-active'))
  })

  document.getElementById('motion-reset-btn')?.addEventListener('click', () => {
    Object.assign(motionState, DEFAULT_MOTION)
    applyMotionCssVars(); saveMotion(); syncMotionUI()
    toastCtrl.show(t('已恢复默认动效参数', 'Motion settings reset to defaults'))
  })

  // Text style preview
  const textPhrases = [
    'wasmline-ui Design System · 动效文本过渡',
    'Canvas 2D Dot-Matrix & WAAPI Ghost Engine',
    '13 Palettes · 29 Components · 6 Motion Channels',
  ]
  let textIdx = 0
  const playTextDemo = () => {
    textIdx = (textIdx + 1) % textPhrases.length
    const stage = document.getElementById('studio-text-stage')
    const el = document.getElementById('studio-text-sample')
    playTextTransitionOnElement(el, textPhrases[textIdx], motionState.localeTextStyle, motionState.textDuration, { container: stage, fixed: false })
  }
  document.getElementById('motion-text-style')?.addEventListener('wl-change', (e) => {
    motionState.localeTextStyle = e.detail.value
    motionState.contentTextStyle = e.detail.value
    saveMotion()
    window.setTimeout(playTextDemo, 200)
  })
  document.getElementById('studio-text-replay')?.addEventListener('click', playTextDemo)

  // Layout FLIP preview
  const playFlipDemo = () => {
    const stage = document.getElementById('studio-layout-stage')
    const row = document.getElementById('studio-layout-demo')
    const before = motionState.layoutEnabled && motionState.layoutStyle !== 'none' ? captureLayoutSnapshot(stage) : new Map()
    row.classList.toggle('is-shifted')
    const extra = document.getElementById('studio-layout-extra')
    if (extra) extra.hidden = !row.classList.contains('is-shifted')
    if (before.size) animateLayoutFlip(before, motionState.layoutDuration, { root: stage })
  }
  document.getElementById('motion-layout-style')?.addEventListener('wl-change', (e) => {
    motionState.layoutStyle = e.detail.value
    motionState.layoutEnabled = e.detail.value !== 'none'
    applyMotionCssVars(); saveMotion()
    window.setTimeout(playFlipDemo, 200)
  })
  document.getElementById('studio-layout-replay')?.addEventListener('click', playFlipDemo)

  // Page transition preview
  const pageCards = [
    ['overview', 'Foundations & Theme', '4-layer surface hierarchy & contrast-safe seeds'],
    ['sparkles', '6-Channel Motion Studio', 'View Transition, WAAPI Ghost, Canvas particles & FLIP'],
    ['layers', '29 Shared Components', 'Keyboard accessible, focus trapped, reduced-motion safe'],
  ]
  let pageCardIdx = 0
  const playPageDemo = () => {
    pageCardIdx = (pageCardIdx + 1) % pageCards.length
    const [ic, title, desc] = pageCards[pageCardIdx]
    const stage = document.getElementById('studio-page-stage')
    stage.innerHTML = `<div class="wl-motion-page-card"><span class="wl-kpi-icon">${iconSvg(ic, 18)}</span><div class="wl-motion-stage-copy"><div class="wl-motion-stage-title">${title}</div><div class="wl-motion-stage-sub">${desc}</div></div></div>`
    animateViewEnter(stage.firstElementChild)
  }
  document.getElementById('motion-page-style')?.addEventListener('wl-change', (e) => {
    motionState.pageStyle = e.detail.value
    applyMotionCssVars(); saveMotion()
    window.setTimeout(playPageDemo, 200)
  })
  document.getElementById('studio-page-replay')?.addEventListener('click', playPageDemo)

  // Icon swap preview
  const iconCycle = ['sparkles', 'shield', 'build', 'wasm', 'check', 'sun', 'moon']
  let iconIdx = 0
  const playIconDemo = () => {
    iconIdx = (iconIdx + 1) % iconCycle.length
    swapIconEl(document.getElementById('studio-icon-stage'), iconCycle[iconIdx], 20)
  }
  document.getElementById('motion-icon-style')?.addEventListener('wl-change', (e) => {
    motionState.iconStyle = e.detail.value
    applyMotionCssVars(); saveMotion()
    window.setTimeout(playIconDemo, 200)
  })
  document.getElementById('studio-icon-replay')?.addEventListener('click', playIconDemo)

  // Theme reveal preview
  document.getElementById('motion-theme-style')?.addEventListener('wl-change', (e) => {
    motionState.themeStyle = e.detail.value
    applyMotionCssVars(); saveMotion()
  })
  document.getElementById('studio-theme-replay')?.addEventListener('click', (e) => {
    const rect = e.currentTarget.getBoundingClientRect()
    setAppearance(state.palette, state.tone === 'dark' ? 'light' : 'dark', { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
  })

  // UI panel transition preview
  const uiCards = [
    ['wl-badge-success', '4 matches', 'Compatibility Matrix matched 4 AOT Profiles.'],
    ['wl-badge-info', 'Verified', 'manifest.wlm Ed25519 envelope & SHA-256 verified.'],
    ['wl-badge-primary', '2 cached', 'Wasmtime Cranelift and Pulley64 ready.'],
  ]
  let uiIdx = 0
  const playUiDemo = () => {
    uiIdx = (uiIdx + 1) % uiCards.length
    const [cls, badge, text] = uiCards[uiIdx]
    const stage = document.getElementById('studio-ui-stage')
    stage.innerHTML = `<div class="wl-row"><span class="wl-badge ${cls}">${badge}</span><span class="wl-motion-stage-title">${text}</span></div>`
    const el = stage.firstElementChild
    if (!prefersReducedMotion() && motionState.uiStyle !== 'none' && typeof el.animate === 'function') {
      const frames = {
        'slide-fade': [{ opacity: 0, transform: 'translateY(10px) scale(0.992)' }, { opacity: 1, transform: 'translateY(0) scale(1)' }],
        'scale-pop': [{ opacity: 0, transform: 'scale(0.94)' }, { opacity: 1, transform: 'scale(1)' }],
        'blur-rise': [{ opacity: 0, transform: 'translateY(12px)', filter: 'blur(6px)' }, { opacity: 1, transform: 'translateY(0)', filter: 'blur(0px)' }],
        fade: [{ opacity: 0 }, { opacity: 1 }],
      }
      el.animate(frames[motionState.uiStyle] || frames['slide-fade'], { duration: motionState.uiDuration, easing: 'cubic-bezier(0.05, 0.7, 0.1, 1)' })
    }
  }
  document.getElementById('motion-ui-style')?.addEventListener('wl-change', (e) => {
    motionState.uiStyle = e.detail.value
    applyMotionCssVars(); saveMotion()
    window.setTimeout(playUiDemo, 200)
  })
  document.getElementById('studio-ui-replay')?.addEventListener('click', playUiDemo)

  syncMotionUI()
}

/* ============================================================================
   Bootstrap
   ============================================================================ */
function bootstrap() {
  applyMotionCssVars()

  // Populate component views
  for (const groupId of ['actions-forms', 'nav-layout', 'data-display', 'feedback-icons']) {
    const target = document.getElementById(`view-body-${groupId}`)
    if (target) target.innerHTML = renderComponentGroup(groupId)
  }

  // Inject shell icons
  document.querySelectorAll('[data-icon]').forEach((el) => {
    el.innerHTML = iconSvg(el.dataset.icon, Number(el.dataset.iconSize || 18), Number(el.dataset.iconStroke || 2.1))
  })

  // Apply saved shell & theme & typography state
  setSidebarCollapsed(state.sidebarCollapsed)
  applyThemeTokens()
  applyTypography()
  applyLocaleText()

  // Bind shell navigation
  document.querySelectorAll('#shell-sidebar-nav .wl-sidebar-item').forEach((item) => {
    item.addEventListener('click', (e) => { e.preventDefault(); switchView(item.dataset.navView) })
  })
  document.getElementById('shell-sidebar-toggle')?.addEventListener('click', () => setSidebarCollapsed(!state.sidebarCollapsed))
  document.getElementById('shell-mobile-menu-btn')?.addEventListener('click', () => setMobileDrawer(true))
  document.getElementById('shell-sidebar-mobile-close')?.addEventListener('click', () => setMobileDrawer(false))
  document.getElementById('shell-sidebar-backdrop')?.addEventListener('click', () => setMobileDrawer(false))

  // Topbar controls
  document.getElementById('topbar-cmd-trigger')?.addEventListener('click', openCommandPalette)
  window.addEventListener('keydown', (e) => {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault()
      openCommandPalette()
    }
  })
  document.getElementById('topbar-tone-toggle')?.addEventListener('click', (e) => {
    const rect = e.currentTarget.getBoundingClientRect()
    setAppearance(state.palette, state.tone === 'dark' ? 'light' : 'dark', { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
  })
  document.getElementById('topbar-palette-trigger')?.addEventListener('click', (e) => {
    const trigger = e.currentTarget
    const pop = document.getElementById('topbar-palette-popover')
    const willOpen = trigger.getAttribute('aria-expanded') !== 'true'
    closeTopbarPopovers()
    if (willOpen) {
      openPopoverAnimated(pop)
      trigger.setAttribute('aria-expanded', 'true')
    }
  })
  document.getElementById('topbar-card-style-trigger')?.addEventListener('click', (e) => {
    const trigger = e.currentTarget
    const pop = document.getElementById('topbar-card-style-popover')
    const willOpen = trigger.getAttribute('aria-expanded') !== 'true'
    closeTopbarPopovers()
    if (willOpen) {
      openPopoverAnimated(pop)
      trigger.setAttribute('aria-expanded', 'true')
    }
  })
  const cardStage = document.getElementById('foundations-card-style-stage')
  document.querySelectorAll('[data-card-stage-bg]').forEach((btn) => {
    btn.addEventListener('click', () => {
      if (cardStage) cardStage.dataset.stageBg = btn.dataset.cardStageBg
      document.querySelectorAll('[data-card-stage-bg]').forEach((b) => {
        const active = b === btn
        b.classList.toggle('is-active', active)
        b.setAttribute('aria-pressed', String(active))
      })
    })
  })
  document.getElementById('foundations-card-style-reset')?.addEventListener('click', (e) => {
    const rect = e.currentTarget.getBoundingClientRect()
    setCardStyle('default', { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
  })
  document.getElementById('topbar-locale-trigger')?.addEventListener('click', (e) => {
    const trigger = e.currentTarget
    const pop = document.getElementById('topbar-locale-popover')
    const willOpen = trigger.getAttribute('aria-expanded') !== 'true'
    closeTopbarPopovers()
    if (willOpen) {
      openPopoverAnimated(pop)
      trigger.setAttribute('aria-expanded', 'true')
    }
  })
  document.querySelectorAll('#topbar-locale-popover [data-locale]').forEach((btn) => {
    btn.addEventListener('click', () => { closeTopbarPopovers(); setLocale(btn.dataset.locale, true) })
  })
  document.addEventListener('pointerdown', (e) => {
    if (!(e.target instanceof Element) || !e.target.closest('.wl-palette-menu, .wl-locale-menu')) closeTopbarPopovers()
  })

  // Custom 3-seed RGB controls in Foundations
  document.querySelectorAll('[data-custom-seed-idx]').forEach((input) => {
    input.addEventListener('input', () => {
      const idx = Number(input.dataset.customSeedIdx)
      const val = parseInt(input.value.slice(1), 16)
      if (!Number.isNaN(val)) {
        state.customSeeds[idx] = val
        state.palette = 'custom'
        applyThemeTokens()
      }
    })
  })

  // Typography controls in Foundations
  const fontSizeInput = document.querySelector('#foundations-font-size-slider input')
  if (fontSizeInput) {
    fontSizeInput.value = String(state.fontSize)
    fontSizeInput.addEventListener('input', () => {
      state.fontSize = Number(fontSizeInput.value)
      applyTypography()
    })
  }
  const fontPresetRoot = document.getElementById('foundations-font-preset')
  const syncFontPresetSelect = () => {
    if (!fontPresetRoot) return
    fontPresetRoot.dataset.value = state.fontPreset
    const opt = fontPresetRoot.querySelector(`[data-option-value="${state.fontPreset}"]`)
    if (opt) {
      const valueEl = fontPresetRoot.querySelector('.wl-select-value')
      if (valueEl) valueEl.textContent = opt.querySelector('span')?.textContent || state.fontPreset
      fontPresetRoot.querySelectorAll('.wl-select-option').forEach((o) => {
        const sel = o === opt
        o.classList.toggle('is-selected', sel)
        const ic = o.querySelector('svg.wl-icon')
        if (sel && !ic) o.insertAdjacentHTML('beforeend', iconSvg('check', 15, 2.6))
        else if (!sel && ic) ic.remove()
      })
    }
  }
  fontPresetRoot?.addEventListener('wl-change', (e) => {
    state.fontPreset = e.detail.value
    applyTypography()
  })
  syncFontPresetSelect()
  document.getElementById('foundations-font-reset')?.addEventListener('click', () => {
    state.fontPreset = 'chillround'
    state.customFont = ''
    state.fontSize = 14
    if (fontSizeInput) { fontSizeInput.value = '14'; fontSizeInput.dispatchEvent(new Event('input')) }
    syncFontPresetSelect()
    applyTypography()
    toastCtrl.show(t('已恢复默认字体与字号', 'Typography reset to defaults'))
  })

  // Bind interactive primitives & studios
  bindSliders()
  bindSelects()
  bindComponentDemos()
  initMotionStudio()
  initTooltipLayer()
  initButtonRipples()

  // Initial indicators & scroll fades
  document.getElementById('shell-sidebar-nav')?.addEventListener('transitionend', (e) => {
    if (e.propertyName === 'height' || e.propertyName === 'gap' || e.propertyName === 'margin-bottom') updateSidebarIndicator()
  })
  updateSidebarIndicator()
  window.addEventListener('resize', () => { updateSidebarIndicator(); syncScrollEdges() }, { passive: true })
  window.addEventListener('scroll', syncScrollEdges, { passive: true })
  syncScrollEdges()
  if (document.fonts) document.fonts.ready.then(() => { updateSidebarIndicator(); syncScrollEdges() })
}

bootstrap()
