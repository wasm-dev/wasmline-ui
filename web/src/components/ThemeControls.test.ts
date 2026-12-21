import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import ThemeControls from './ThemeControls.vue'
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
})
