import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import ThemeControls from './ThemeControls.vue'
import { useThemeStore } from '../stores/theme'
import { locale, setLocale } from '../i18n'

describe('ThemeControls', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    setLocale('zh')
  })

  afterEach(() => {
    document.body.innerHTML = ''
    vi.restoreAllMocks()
  })

  it('opens language popover on click, switches locale, and stays mutually exclusive with palette menu', async () => {
    const wrapper = mount(ThemeControls, { attachTo: document.body })
    const localeBtn = wrapper.find('.wl-locale-trigger')
    const paletteBtn = wrapper.find('.wl-palette-trigger')

    expect(wrapper.find('.wl-locale-popover').exists()).toBe(false)
    await localeBtn.trigger('click')
    expect(wrapper.find('.wl-locale-popover').exists()).toBe(true)
    expect(localeBtn.attributes('aria-expanded')).toBe('true')

    // Opening palette menu closes language popover
    await paletteBtn.trigger('click')
    expect(wrapper.find('.wl-palette-popover').exists()).toBe(true)
    expect(wrapper.find('.wl-locale-popover').exists()).toBe(false)

    // Mock WAAPI and element rects so per-text wipe-out/wipe-in transition can be verified in jsdom
    const animateCalls: unknown[][] = []
    const origAnimate = HTMLElement.prototype.animate
    HTMLElement.prototype.animate = function (...args: unknown[]) {
      animateCalls.push(args)
      return { cancel() {} } as unknown as Animation
    }
    vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({
      left: 20, top: 20, width: 64, height: 18, right: 84, bottom: 38, x: 20, y: 20, toJSON: () => ({}),
    } as DOMRect)

    // Opening language popover closes palette menu and selects English
    await localeBtn.trigger('click')
    expect(wrapper.find('.wl-palette-popover').exists()).toBe(false)
    const options = wrapper.findAll('.wl-locale-popover [role="menuitemradio"]')
    expect(options).toHaveLength(2)
    await options[1].trigger('click')
    await Promise.resolve()
    expect(locale.value).toBe('en')
    expect(wrapper.find('.wl-locale-popover').exists()).toBe(false)
    expect(document.querySelector('.wl-locale-ghost-layer')).not.toBeNull()
    expect(animateCalls.length).toBeGreaterThanOrEqual(2)

    HTMLElement.prototype.animate = origAnimate
    wrapper.unmount()
  })

  it('opens card style menu and switches to crystal optical glass', async () => {
    const previous = Object.getOwnPropertyDescriptor(window, 'matchMedia')
    Object.defineProperty(window, 'matchMedia', { configurable: true, value: () => ({ matches: true }) })
    try {
      const wrapper = mount(ThemeControls, { attachTo: document.body })
      const theme = useThemeStore()
      const cardBtn = wrapper.find('[aria-label="切换卡片材质"]')
      expect(cardBtn.exists()).toBe(true)

      await cardBtn.trigger('click')
      const items = wrapper.findAll('.wl-palette-popover [role="menuitemradio"]')
      expect(items).toHaveLength(10)

      await items[items.length - 1].trigger('click')
      expect(theme.cardStyle).toBe('crystal')
      expect(document.documentElement.dataset.cardStyle).toBe('crystal')

      wrapper.unmount()
    } finally {
      if (previous) Object.defineProperty(window, 'matchMedia', previous)
    }
  })
})
