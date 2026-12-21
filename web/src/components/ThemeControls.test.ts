import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import ThemeControls from './ThemeControls.vue'
import { locale, setLocale } from '../i18n'

describe('ThemeControls', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    setLocale('zh')
  })

  it('opens language popover on click, switches locale, and stays mutually exclusive with palette menu', async () => {
    const wrapper = mount(ThemeControls)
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

    // Opening language popover closes palette menu and selects English
    await localeBtn.trigger('click')
    expect(wrapper.find('.wl-palette-popover').exists()).toBe(false)
    const options = wrapper.findAll('.wl-locale-popover [role="menuitemradio"]')
    expect(options).toHaveLength(2)
    await options[1].trigger('click')
    expect(locale.value).toBe('en')
    expect(document.documentElement.classList.contains('wl-locale-wipe-ltr')).toBe(true)
    expect(wrapper.find('.wl-locale-popover').exists()).toBe(false)
  })
})
