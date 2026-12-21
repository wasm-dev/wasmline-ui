import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import AboutDialog from '../components/AboutDialog.vue'
import CustomPaletteDialog from '../components/CustomPaletteDialog.vue'
import DownloadsPopover from '../components/DownloadsPopover.vue'
import ServiceControlPanel from '../components/ServiceControlPanel.vue'
import ThemeControls from '../components/ThemeControls.vue'
import UpdateDialog from '../components/UpdateDialog.vue'
import { api } from '../api/services'
import { WlButton, WlCheckGroup, WlSidebar, WlTextTransition, WlToast } from '../components/ui'
import { useAboutStore } from '../stores/about'
import { useDownloadsStore } from '../stores/downloads'
import { resolveTextMotionStyle, useMotionStore } from '../stores/motion'
import { useThemeStore } from '../stores/theme'
import { useToastStore } from '../stores/toast'
import { useUpdateStore } from '../stores/update'
import { recommendHostBuildPreset } from '../utils/build'
import { detectSystemLocale, locale, setLocale } from '../i18n'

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

  it('defaults theme palette to softer teal and real-time self-update check to on (60s)', () => {
    const theme = useThemeStore()
    const update = useUpdateStore()
    expect(theme.palette).toBe('teal')
    expect(theme.scheme.primary).toBe('#0E7471')
    expect(update.autoCheckEnabled).toBe(true)
    expect(update.checkIntervalSeconds).toBe(60)
    expect(update.hasUpdate).toBe(false)
  })

  it('shows online update button even from /usr/bin via user migration and switches bilingual changelog', async () => {
    const update = useUpdateStore()
    const controls = mount(ThemeControls, { attachTo: document.body })
    const dialog = mount(UpdateDialog, { attachTo: document.body })

    expect(controls.find('.wl-update-trigger').exists()).toBe(false)

    update.info = {
      currentVersion: '0.1.6',
      latestVersion: '0.1.7',
      tagName: 'v0.1.7',
      updateAvailable: true,
      publishedAt: '2026-12-21T10:00:00Z',
      releaseUrl: 'https://github.com/wasm-dev/wasmline-ui/releases/tag/v0.1.7',
      releaseNotes: '<!-- lang:zh -->\n### 新功能\n- **在线迁移更新**：支持从系统目录一键更新\n<!-- lang:en -->\n### Features\n- **Online user migration**: One-click update from system path',
      target: 'x86_64-unknown-linux-gnu',
      assetName: 'wasmline-ui-v0.1.7-x86_64-unknown-linux-gnu.tar.gz',
      downloadUrl: 'https://example.invalid/wasmline-ui.tar.gz',
      checksumUrl: null,
      assetSize: 4200000,
      installPath: '/usr/bin/wasmline-ui',
      canSelfReplace: false,
      managedByPackageManager: true,
      suggestedUserPath: '/home/user/.local/bin/wasmline-ui',
    }
    await controls.vm.$nextTick()

    const trigger = controls.find('.wl-update-trigger')
    expect(trigger.exists()).toBe(true)
    expect(trigger.text()).toContain('0.1.7')
    expect(update.canOnlineUpdate).toBe(true)
    expect(update.needsUserMigration).toBe(true)

    await trigger.trigger('click')
    await dialog.vm.$nextTick()
    expect(update.dialogOpen).toBe(true)
    expect(document.body.textContent).toContain('在线迁移更新')
    expect(document.body.textContent).not.toContain('Online user migration')
    expect(document.body.textContent).toContain('强制在线更新到 v0.1.7')
    expect(document.body.textContent).toContain('yay -Syu wasmline-ui-bin')

    // Switching UI locale to English strictly renders English release notes only
    setLocale('en')
    await dialog.vm.$nextTick()
    expect(document.body.textContent).toContain('Online user migration')
    expect(document.body.textContent).not.toContain('在线迁移更新')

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

  it('supports extended text transition styles, global pace presets, and split/override text controls', async () => {
    const motion = useMotionStore()
    motion.applyPace('graceful')
    expect(motion.settings.pace).toBe('graceful')
    expect(motion.settings.textDuration).toBe(520)
    expect(motion.settings.iconDuration).toBe(280)
    expect(motion.settings.themeDuration).toBe(620)

    motion.update({
      globalTextStyle: 'custom',
      localeTextStyle: 'wipe',
      contentTextStyle: 'slide-roll',
      numberTextStyle: 'flip-3d',
      iconStyle: 'bounce',
      themeStyle: 'diamond-reveal',
      uiStyle: 'blur-rise',
      textDuration: 300,
    })
    expect(resolveTextMotionStyle('locale')).toBe('wipe')
    expect(resolveTextMotionStyle('content')).toBe('slide-roll')
    expect(resolveTextMotionStyle('number')).toBe('flip-3d')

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

    // Global text override locks all three text categories
    motion.update({ globalTextStyle: 'elastic-pop' })
    expect(resolveTextMotionStyle('locale')).toBe('elastic-pop')
    expect(resolveTextMotionStyle('content')).toBe('elastic-pop')
    expect(resolveTextMotionStyle('number')).toBe('elastic-pop')

    // Icon-only button must not render an empty label span (keeps icon dead-center)
    const iconBtn = mount(WlButton, { props: { variant: 'icon', icon: 'close', ariaLabel: '关闭' } })
    expect(iconBtn.find('.wl-btn-label').exists()).toBe(false)
    iconBtn.unmount()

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

  it('opens AboutDialog from the left sidebar About button with project info and links', async () => {
    const about = useAboutStore()
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [{ path: '/', component: { template: '<div />' } }],
    })
    await router.push('/')
    await router.isReady()

    const sidebar = mount(WlSidebar, {
      props: {
        groups: [{ id: 'main', label: '概览', items: [{ to: '/', label: '总览', icon: 'overview' }] }],
        collapsed: false,
        mobileOpen: false,
      },
      global: { plugins: [router] },
      attachTo: document.body,
    })
    const dialog = mount(AboutDialog, { attachTo: document.body })

    const trigger = sidebar.find('.wl-sidebar-about-btn')
    expect(trigger.exists()).toBe(true)
    await trigger.trigger('click')
    await dialog.vm.$nextTick()

    expect(about.open).toBe(true)
    expect(document.body.textContent).toContain('crowforkotlin')
    expect(document.body.textContent).toContain('Apache License 2.0')
    const hrefs = Array.from(document.querySelectorAll<HTMLAnchorElement>('.wl-about-link-card')).map((a) => a.href)
    expect(hrefs).toContain('https://github.com/wasm-dev/wasmline-ui')
    expect(hrefs).toContain('https://github.com/wasm-dev/wasmline')

    sidebar.unmount()
    dialog.unmount()
  })

  it('renders ServiceControlPanel, toggles LAN/quick ports, and saves endpoint config', async () => {
    const sampleOverview = {
      name: 'wasmline-ui',
      version: '0.1.6',
      pid: 4242,
      host: '127.0.0.1',
      port: 8787,
      url: 'http://127.0.0.1:8787/',
      lanEnabled: false,
      configuredHost: '127.0.0.1',
      configuredPort: 8787,
      pendingRestart: false,
      startedAt: '2026-12-21T10:00:00Z',
      uptimeSeconds: 125,
      executablePath: '/home/user/.local/bin/wasmline-ui',
      configPath: '/home/user/.wasmline/ui/server.json',
      activeJobs: 0,
      daemon: {
        supported: true,
        manager: 'systemd',
        unitName: 'wasmline-ui.service',
        unitPath: '/home/user/.config/systemd/user/wasmline-ui.service',
        installed: true,
        active: true,
        enabled: true,
        runningUnderDaemon: true,
        detail: 'systemd --user service is active and enabled at login',
      },
    }
    vi.spyOn(api.service, 'get').mockResolvedValue(sampleOverview)
    const updateSpy = vi.spyOn(api.service, 'updateConfig').mockResolvedValue({
      ok: true,
      host: '0.0.0.0',
      port: 9000,
      targetUrl: 'http://127.0.0.1:9000/',
      daemonSynced: true,
      restarting: false,
      service: { ...sampleOverview, configuredHost: '0.0.0.0', configuredPort: 9000, pendingRestart: true },
    })

    const wrapper = mount(ServiceControlPanel, { attachTo: document.body })
    await Promise.resolve()
    await wrapper.vm.$nextTick()

    expect(wrapper.text()).toContain('127.0.0.1:8787')
    expect(wrapper.text()).toContain('PID 4242')
    expect(wrapper.text()).toContain('wasmline-ui.service')

    // Switch to LAN mode and pick port 9000 (quickPorts = [3475, 8787, 8080, 9000])
    const modeButtons = wrapper.findAll('.wl-batch-toggle-btn')
    await modeButtons[1].trigger('click')
    const portChips = wrapper.findAll('.wl-port-chip')
    await portChips[3].trigger('click')

    const saveOnlyBtn = wrapper.findAll('button').find((btn) => btn.text().includes('仅保存配置'))
    expect(saveOnlyBtn).toBeDefined()
    await saveOnlyBtn!.trigger('click')
    await Promise.resolve()

    expect(updateSpy).toHaveBeenCalledWith({ host: '0.0.0.0', port: 9000, restart: false }, expect.any(AbortSignal))
    wrapper.unmount()
  })

  it('pauses and resets toast progress on hover and resumes on leave, and clamps custom typography', async () => {
    const toast = useToastStore()
    const wrapper = mount(WlToast, { attachTo: document.body })
    toast.show('测试吐司提示')
    await wrapper.vm.$nextTick()

    expect(wrapper.find('.wl-toast').exists()).toBe(true)
    expect(wrapper.find('.wl-toast-progress-fill').exists()).toBe(true)

    toast.progress = 0.4
    await wrapper.find('.wl-toast').trigger('mouseenter')
    expect(toast.paused).toBe(true)
    expect(toast.progress).toBe(1)

    await wrapper.find('.wl-toast').trigger('mouseleave')
    expect(toast.paused).toBe(false)
    toast.hide()
    wrapper.unmount()

    const theme = useThemeStore()
    theme.setFontPreset('custom')
    theme.setCustomFont('Inter')
    theme.setFontSize(99)
    expect(theme.fontSize).toBe(18)
    theme.setFontSize(4)
    expect(theme.fontSize).toBe(13)
    theme.resetTypography()
    expect(theme.fontPreset).toBe('chillround')
    expect(theme.fontSize).toBe(14)
  })

  it('renders DownloadsPopover with live update progress and resource download history', async () => {
    const update = useUpdateStore()
    const downloads = useDownloadsStore()
    update.task = {
      id: 'upd-1',
      status: 'downloading',
      version: '0.1.10',
      assetName: 'wasmline-ui-v0.1.10.tar.gz',
      downloadedBytes: 5_000_000,
      totalBytes: 10_000_000,
      speedBytesPerSec: 2_500_000,
      percent: 50,
      message: 'Downloading',
    }
    const id = downloads.begin({ kind: 'artifact', name: 'demo.cwasm', detail: 'CWASM' })
    downloads.finish(id, { sizeBytes: 1024 })

    const wrapper = mount(DownloadsPopover, { attachTo: document.body })
    expect(wrapper.find('.wl-downloads-badge').text()).toBe('1')
    await wrapper.find('.wl-downloads-trigger').trigger('click')
    expect(wrapper.text()).toContain('0.1.10')
    expect(wrapper.text()).toContain('demo.cwasm')
    expect(detectSystemLocale(['zh-CN', 'en-US'])).toBe('zh')
    expect(detectSystemLocale(['ru-RU', 'en'])).toBe('en')
    expect(detectSystemLocale(['en-US'])).toBe('en')
    wrapper.unmount()
  })
})
