import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import AboutDialog from '../components/AboutDialog.vue'
import CustomPaletteDialog from '../components/CustomPaletteDialog.vue'
import ThemeControls from '../components/ThemeControls.vue'
import UpdateDialog from '../components/UpdateDialog.vue'
import { WlButton, WlCheckGroup, WlTextTransition } from '../components/ui'
import { useAboutStore } from '../stores/about'
import { useMotionStore } from '../stores/motion'
import { useThemeStore } from '../stores/theme'
import { useUpdateStore } from '../stores/update'
import { recommendHostBuildPreset } from '../utils/build'
import { locale, setLocale } from '../i18n'

describe('New UI features (motion, update pill/dialog, custom palette studio)', () => {
  let memStorage: Record<string, string>

  beforeEach(() => {
    memStorage = {}
    Object.defineProperty(globalThis, 'localStorage', {
      configurable: true,
      value: {
        getItem: (key: string) => (key in memStorage ? memStorage[key] : null),
        setItem: (key: string, val: string) => { memStorage[key] = String(val) },
        removeItem: (key: string) => { delete memStorage[key] },
        clear: () => { memStorage = {} },
      },
    })
    setActivePinia(createPinia())
    setLocale('zh')
  })

  afterEach(() => {
    document.body.innerHTML = ''
    vi.restoreAllMocks()
  })

  it('defaults theme palette to softer teal and self-update auto-check to off', () => {
    const theme = useThemeStore()
    const update = useUpdateStore()
    expect(theme.palette).toBe('teal')
    expect(theme.scheme.primary).toBe('#0E7471')
    expect(update.autoCheckEnabled).toBe(false)
    expect(update.hasUpdate).toBe(false)
  })

  it('shows top-right update button only when an update exists and opens changelog dialog', async () => {
    const update = useUpdateStore()
    const controls = mount(ThemeControls, { attachTo: document.body })
    const dialog = mount(UpdateDialog, { attachTo: document.body })

    expect(controls.find('.wl-update-trigger').exists()).toBe(false)

    update.info = {
      currentVersion: '0.1.4',
      latestVersion: '0.1.5',
      tagName: 'v0.1.5',
      updateAvailable: true,
      publishedAt: '2026-12-21T10:00:00Z',
      releaseUrl: 'https://github.com/wasm-dev/wasmline-ui/releases/tag/v0.1.5',
      releaseNotes: '### 新功能\n- **点阵粒子动效**：支持点阵模糊淡入\n- 支持自定义调色盘',
      target: 'x86_64-unknown-linux-gnu',
      assetName: 'wasmline-ui-v0.1.5-x86_64-unknown-linux-gnu.tar.gz',
      downloadUrl: 'https://example.invalid/wasmline-ui.tar.gz',
      checksumUrl: null,
      assetSize: 4200000,
      installPath: '/home/user/.local/bin/wasmline-ui',
      canSelfReplace: true,
      managedByPackageManager: false,
      suggestedUserPath: '/home/user/.local/bin/wasmline-ui',
    }
    await controls.vm.$nextTick()

    const trigger = controls.find('.wl-update-trigger')
    expect(trigger.exists()).toBe(true)
    expect(trigger.text()).toContain('0.1.5')

    await trigger.trigger('click')
    await dialog.vm.$nextTick()
    expect(update.dialogOpen).toBe(true)
    expect(document.body.textContent).toContain('点阵粒子动效')
    expect(document.body.textContent).toContain('支持自定义调色盘')

    controls.unmount()
    dialog.unmount()
  })

  it('configures dot-matrix text motion, layout motion and page motion vars', async () => {
    const motion = useMotionStore()
    motion.update({ textStyle: 'dot-matrix', textDuration: 420, layoutDuration: 300, pageStyle: 'blur', pageDuration: 340 })
    await Promise.resolve()

    expect(document.documentElement.dataset.pageMotion).toBe('blur')
    expect(document.documentElement.style.getPropertyValue('--wl-dur-layout')).toBe('300ms')
    expect(document.documentElement.style.getPropertyValue('--wl-dur-page-enter')).toBe('340ms')

    const origAnimate = HTMLElement.prototype.animate
    HTMLElement.prototype.animate = function () {
      return { cancel() {} } as unknown as Animation
    }
    const wrapper = mount(ThemeControls, { attachTo: document.body })
    vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({
      left: 20, top: 20, width: 80, height: 20, right: 100, bottom: 40, x: 20, y: 20, toJSON: () => ({}),
    } as DOMRect)

    setLocale('en', { animate: true })
    await Promise.resolve()
    await Promise.resolve()
    expect(locale.value).toBe('en')
    expect(document.querySelector('.wl-locale-particle-canvas')).not.toBeNull()

    HTMLElement.prototype.animate = origAnimate
    motion.reset()
    wrapper.unmount()
  })

  it('applies harmonized custom colors from CustomPaletteDialog', async () => {
    const theme = useThemeStore()
    const wrapper = mount(CustomPaletteDialog, {
      props: { open: true },
      attachTo: document.body,
    })
    await wrapper.vm.$nextTick()

    const swatches = document.querySelectorAll<HTMLButtonElement>('.wl-quick-swatch')
    expect(swatches.length).toBeGreaterThan(3)
    swatches[1].click()
    await wrapper.vm.$nextTick()

    const buttons = Array.from(document.querySelectorAll<HTMLButtonElement>('.wl-dialog-panel button'))
    const applyBtn = buttons.find((btn) => btn.textContent?.includes('应用配色'))
    expect(applyBtn).toBeDefined()
    applyBtn?.click()
    await wrapper.vm.$nextTick()

    expect(theme.palette).toBe('custom')
    expect(wrapper.emitted('close')).toBeTruthy()
    wrapper.unmount()
  })

  it('spawns button ripples on pointer/keyboard interaction and tracks focus/blur states', async () => {
    const wrapper = mount(WlButton, {
      props: { variant: 'primary' },
      slots: { default: '安装' },
      attachTo: document.body,
    })
    vi.spyOn(wrapper.element, 'getBoundingClientRect').mockReturnValue({
      left: 0, top: 0, width: 96, height: 34, right: 96, bottom: 34, x: 0, y: 0, toJSON: () => ({}),
    } as DOMRect)

    await wrapper.trigger('focus')
    expect(wrapper.classes()).toContain('is-focused')
    await wrapper.trigger('pointerdown', { button: 0, clientX: 24, clientY: 16 })
    expect(wrapper.classes()).toContain('is-pressed')
    expect(wrapper.findAll('.wl-btn-ripple')).toHaveLength(1)

    await wrapper.trigger('pointerup')
    expect(wrapper.classes()).not.toContain('is-pressed')
    await wrapper.trigger('blur')
    expect(wrapper.classes()).not.toContain('is-focused')
    wrapper.unmount()
  })

  it('supports extended text transition styles and dynamic WlTextTransition updates', async () => {
    const motion = useMotionStore()
    motion.update({ textStyle: 'slide-roll', textApplyToContent: true, textDuration: 300 })

    const animateCalls: unknown[][] = []
    const origAnimate = HTMLElement.prototype.animate
    HTMLElement.prototype.animate = function (...args: unknown[]) {
      animateCalls.push(args)
      return { cancel() {} } as unknown as Animation
    }
    vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({
      left: 10, top: 10, width: 120, height: 22, right: 130, bottom: 32, x: 10, y: 10, toJSON: () => ({}),
    } as DOMRect)

    const wrapper = mount(WlTextTransition, {
      props: { text: '初始文案' },
      attachTo: document.body,
    })
    await wrapper.setProps({ text: '更新后的文案' })
    await Promise.resolve()
    await wrapper.vm.$nextTick()

    expect(wrapper.text()).toBe('更新后的文案')
    expect(animateCalls.length).toBeGreaterThanOrEqual(2)

    // Verify other new styles persist cleanly in motion store
    for (const style of ['blur-morph', 'type-decode', 'wave-split'] as const) {
      motion.update({ textStyle: style })
      expect(motion.settings.textStyle).toBe(style)
    }

    HTMLElement.prototype.animate = origAnimate
    motion.reset()
    wrapper.unmount()
  })

  it('supports batch select-all/clear-all in WlCheckGroup and host build preset recommendations', async () => {
    const wrapper = mount(WlCheckGroup, {
      props: {
        modelValue: ['pulley64'],
        options: ['pulley32', 'pulley64', 'x86_64-linux'],
        showSelectAll: true,
      },
    })
    const buttons = wrapper.findAll('.wl-batch-toggle-btn')
    expect(buttons).toHaveLength(2)

    await buttons[0].trigger('click')
    expect(wrapper.emitted('update:modelValue')?.[0]).toEqual([['pulley32', 'pulley64', 'x86_64-linux']])

    await wrapper.setProps({ modelValue: ['pulley32', 'pulley64', 'x86_64-linux'] })
    expect(wrapper.find('.wl-batch-toggle').classes()).toContain('is-all')

    await buttons[1].trigger('click')
    expect(wrapper.emitted('update:modelValue')?.[1]).toEqual([[]])

    const linuxRec = recommendHostBuildPreset('x86_64-linux', false)
    expect(linuxRec.defaultGenerations).toBe('current')
    expect(linuxRec.defaultTargets).toEqual(['pulley64', 'x86_64-linux'])
    expect(linuxRec.autoDownload).toBe(true)

    const macOfflineRec = recommendHostBuildPreset('aarch64-macos', true)
    expect(macOfflineRec.defaultTargets).toEqual(['pulley64', 'aarch64-macos'])
    expect(macOfflineRec.autoDownload).toBe(false)

    wrapper.unmount()
  })

  it('opens AboutDialog from the topbar About button with project info and links', async () => {
    const about = useAboutStore()
    const controls = mount(ThemeControls, { attachTo: document.body })
    const dialog = mount(AboutDialog, { attachTo: document.body })

    const trigger = controls.find('.wl-about-trigger')
    expect(trigger.exists()).toBe(true)
    await trigger.trigger('click')
    await dialog.vm.$nextTick()

    expect(about.open).toBe(true)
    expect(document.body.textContent).toContain('crowforkotlin')
    expect(document.body.textContent).toContain('Apache License 2.0')
    const hrefs = Array.from(document.querySelectorAll<HTMLAnchorElement>('.wl-about-link-card')).map((a) => a.href)
    expect(hrefs).toContain('https://github.com/wasm-dev/wasmline-ui')
    expect(hrefs).toContain('https://github.com/wasm-dev/wasmline')

    controls.unmount()
    dialog.unmount()
  })
})
