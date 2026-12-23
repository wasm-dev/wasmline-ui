import { beforeEach, describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createRouter, createMemoryHistory } from 'vue-router'
import { WlCommandPalette, WlTable, WlToast } from '../components/ui'
import { useToastStore } from '../stores/toast'
import { probeWasmHeader } from '../features/builds/useBuildForm'
import { STORAGE_KEYS } from '../utils/storage'

describe('Overnight enhancements — Table searchFields, Toast stack, CommandPalette, Wasm header probe', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    try { localStorage?.clear?.() } catch { /* jsdom node25 guard */ }
  })

  it('WlTable searches hidden searchFields such as sha256 and profileId', async () => {
    const rows = [
      { format: 'CWASM', sha256: 'deadbeef1234567890', profileId: 'sha256:profile-alpha' },
      { format: 'PWASM', sha256: 'cafebabe0987654321', profileId: 'sha256:profile-beta' },
    ]
    const wrapper = mount(WlTable, {
      props: {
        columns: [{ key: 'format', label: 'Format' }],
        rows,
        rowKey: 'sha256',
        searchable: true,
        searchFields: ['sha256', 'profileId'],
      },
    })
    const input = wrapper.find('input[type="search"]')
    await input.setValue('deadbeef')
    expect(wrapper.findAll('tbody tr')).toHaveLength(1)
    expect(wrapper.text()).toContain('CWASM')

    await input.setValue('profile-beta')
    expect(wrapper.findAll('tbody tr')).toHaveLength(1)
    expect(wrapper.text()).toContain('PWASM')
  })

  it('useToastStore stacks up to 3 semantic toasts with action callbacks', () => {
    const toast = useToastStore()
    const action = vi.fn()
    toast.show('First', { variant: 'info' })
    toast.show('Second', { variant: 'success', actionLabel: 'Open', onAction: action })
    toast.show('Third', { variant: 'warning' })
    toast.show('Fourth', { variant: 'error' })

    expect(toast.items).toHaveLength(3)
    expect(toast.items.map((i) => i.message)).toEqual(['Second', 'Third', 'Fourth'])
    expect(toast.message).toBe('Fourth')

    const wrapper = mount(WlToast)
    const actionBtn = wrapper.find('.wl-toast-action')
    expect(actionBtn.exists()).toBe(true)
    actionBtn.trigger('click')
    expect(action).toHaveBeenCalledOnce()
    wrapper.unmount()
  })

  it('probeWasmHeader distinguishes Core Module, Component Model, and invalid headers', async () => {
    const core = new File([new Uint8Array([0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00])], 'core.wasm')
    const comp = new File([new Uint8Array([0x00, 0x61, 0x73, 0x6d, 0x0d, 0x00, 0x01, 0x00])], 'comp.wasm')
    const bad = new File([new Uint8Array([0x50, 0x4b, 0x03, 0x04, 0, 0, 0, 0])], 'zip.wasm')

    expect(await probeWasmHeader(core)).toEqual({ valid: true, kind: 'core-module', version: 1 })
    expect(await probeWasmHeader(comp)).toEqual({ valid: true, kind: 'component', version: 13 })
    expect(await probeWasmHeader(bad)).toEqual({ valid: false, kind: 'invalid', version: 0 })
  })

  it('WlCommandPalette filters commands and navigates on Enter', async () => {
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', component: { template: '<div />' } },
        { path: '/wlm', component: { template: '<div />' } },
        { path: '/wasm', component: { template: '<div />' } },
        { path: '/settings', component: { template: '<div />' } },
      ],
    })
    await router.push('/')
    await router.isReady()

    const wrapper = mount(WlCommandPalette, {
      props: { modelValue: true },
      global: { plugins: [router] },
      attachTo: document.body,
    })
    const input = document.body.querySelector('.wl-cmd-input') as HTMLInputElement
    expect(input).toBeTruthy()
    input.value = 'ed25519'
    input.dispatchEvent(new Event('input'))
    await wrapper.vm.$nextTick()
    const items = document.body.querySelectorAll('.wl-cmd-item')
    expect(items.length).toBeGreaterThanOrEqual(1)
    ;(items[0] as HTMLButtonElement).click()
    await router.isReady()
    await new Promise((r) => setTimeout(r, 10))
    expect(router.currentRoute.value.fullPath).toBe('/wlm?tab=keys')
    wrapper.unmount()
  })

  it('STORAGE_KEYS preserves font and motion keys explicitly', () => {
    expect(STORAGE_KEYS.fontPreset).toBe('wasmline_ui_font_preset')
    expect(STORAGE_KEYS.motion).toBe('wasmline_ui_motion')
  })
})
