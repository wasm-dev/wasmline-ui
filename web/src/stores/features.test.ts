import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import CustomPaletteDialog from '../components/CustomPaletteDialog.vue'
import ThemeControls from '../components/ThemeControls.vue'
import UpdateDialog from '../components/UpdateDialog.vue'
import { useMotionStore } from '../stores/motion'
import { useThemeStore } from '../stores/theme'
import { useUpdateStore } from '../stores/update'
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
})
