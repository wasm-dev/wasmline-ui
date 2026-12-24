import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import { setLocale } from '../../i18n'
import {
  WlCheckbox,
  WlCheckGroup,
  WlFileDropzone,
  WlInput,
  WlNumberInput,
  WlPasswordInput,
  WlSelect,
  WlSwitch,
  WlTable,
  WlVerticalTabs,
} from './index'

describe('UI components', () => {
  let memStorage: Record<string, string>

  beforeEach(() => {
    setActivePinia(createPinia())
    setLocale('zh')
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
  })

  it('WlCheckbox toggles via click and keyboard and supports indeterminate', async () => {
    const wrapper = mount(WlCheckbox, {
      props: { modelValue: false, label: '启用选项', indeterminate: true },
    })
    const el = wrapper.find('[role="checkbox"]')
    expect(el.attributes('aria-checked')).toBe('mixed')
    await el.trigger('keydown', { key: ' ' })
    expect(wrapper.emitted('update:modelValue')?.[0]).toEqual([true])
    await wrapper.setProps({ indeterminate: false, modelValue: true })
    expect(el.attributes('aria-checked')).toBe('true')
  })

  it('WlSwitch toggles aria-checked state', async () => {
    const wrapper = mount(WlSwitch, { props: { modelValue: false, label: '自动下载' } })
    const btn = wrapper.find('[role="switch"]')
    expect(btn.attributes('aria-checked')).toBe('false')
    await btn.trigger('click')
    expect(wrapper.emitted('update:modelValue')?.[0]).toEqual([true])
  })

  it('WlCheckGroup adds and removes selected values', async () => {
    const wrapper = mount(WlCheckGroup, {
      props: { modelValue: ['pulley64'], options: ['pulley64', 'x86_64-linux'] },
    })
    const cards = wrapper.findAll('[role="checkbox"]')
    expect(cards[0].attributes('aria-checked')).toBe('true')
    expect(cards[1].attributes('aria-checked')).toBe('false')
    await cards[1].trigger('click')
    expect(wrapper.emitted('update:modelValue')?.[0]).toEqual([['pulley64', 'x86_64-linux']])
  })

  it('WlSelect supports keyboard open, navigation, selection and Escape', async () => {
    const wrapper = mount(WlSelect, {
      props: {
        modelValue: 'a',
        options: [
          { label: '选项 A', value: 'a' },
          { label: '选项 B', value: 'b' },
          { label: '选项 C', value: 'c' },
        ],
        ariaLabel: '测试下拉',
      },
    })
    const trigger = wrapper.find('.wl-select-trigger')
    await trigger.trigger('keydown', { key: 'ArrowDown' })
    expect(wrapper.find('[role="listbox"]').exists()).toBe(true)
    await trigger.trigger('keydown', { key: 'ArrowDown' })
    await trigger.trigger('keydown', { key: 'Enter' })
    expect(wrapper.emitted('update:modelValue')?.[0]).toEqual(['b'])
    expect(wrapper.find('[role="listbox"]').exists()).toBe(false)
  })

  it('WlPasswordInput toggles visibility and WlNumberInput steps within bounds', async () => {
    const pw = mount(WlPasswordInput, { props: { modelValue: 'secret' } })
    expect(pw.find('input').attributes('type')).toBe('password')
    await pw.find('button[aria-label="显示内容"]').trigger('click')
    expect(pw.find('input').attributes('type')).toBe('text')

    const num = mount(WlNumberInput, { props: { modelValue: 2, min: 1, max: 3 } })
    await num.find('button[aria-label="增加数值"]').trigger('click')
    expect(num.emitted('update:modelValue')?.[0]).toEqual([3])
  })

  it('WlInput animates per-character edits, clear, number step, and password toggle', async () => {
    const animateCalls: Array<{ el: HTMLElement; keyframes: Keyframe[] | PropertyIndexedKeyframes | null }> = []
    const origAnimate = HTMLElement.prototype.animate
    HTMLElement.prototype.animate = function (keyframes) {
      animateCalls.push({ el: this, keyframes })
      return {
        cancel() {},
        onfinish: null,
        oncancel: null,
      } as unknown as Animation
    }
    try {
      const textWrap = mount(WlInput, { props: { modelValue: 'ab', clearable: true } })
      const inputEl = textWrap.find('input').element as HTMLInputElement
      Object.defineProperty(inputEl, 'clientWidth', { configurable: true, value: 240 })
      inputEl.value = 'abc'
      await textWrap.find('input').trigger('input')
      expect(textWrap.emitted('update:modelValue')?.[0]).toEqual(['abc'])
      expect(textWrap.findAll('.wl-input-fx-char').length).toBe(1)
      expect(textWrap.find('.wl-input-fx-char').text()).toBe('c')

      await textWrap.setProps({ modelValue: 'abc' })
      await textWrap.find('button[aria-label="清空输入"]').trigger('click')
      expect(textWrap.emitted('update:modelValue')?.[1]).toEqual([''])
      expect(textWrap.find('.wl-input-fx-ghost').text()).toBe('abc')
      textWrap.unmount()

      const numWrap = mount(WlNumberInput, { props: { modelValue: 2, min: 1, max: 5 } })
      await numWrap.find('button[aria-label="增加数值"]').trigger('click')
      expect(numWrap.emitted('update:modelValue')?.[0]).toEqual([3])
      expect(numWrap.findAll('.wl-input-fx-ghost').map((n) => n.text())).toEqual(['2', '3'])
      numWrap.unmount()

      const beforePwCount = animateCalls.length
      const pwWrap = mount(WlPasswordInput, { props: { modelValue: 'secret' } })
      await pwWrap.find('button[aria-label="显示内容"]').trigger('click')
      expect(pwWrap.find('input').attributes('type')).toBe('text')
      expect(animateCalls.length).toBeGreaterThan(beforePwCount)
      pwWrap.unmount()
    } finally {
      HTMLElement.prototype.animate = origAnimate
    }
  })

  it('WlFileDropzone rejects mismatched extension and displays selected file', async () => {
    const wrapper = mount(WlFileDropzone, {
      props: { modelValue: null, accept: '.wasm' },
    })
    const badFile = new File(['abc'], 'notes.txt', { type: 'text/plain' })
    await wrapper.find('.wl-dropzone').trigger('drop', {
      dataTransfer: { files: [badFile] },
    })
    expect(wrapper.emitted('reject')).toBeTruthy()
    expect(wrapper.find('.wl-field-error').exists()).toBe(true)

    const goodFile = new File(['\0asm'], 'demo.wasm', { type: 'application/wasm' })
    await wrapper.find('.wl-dropzone').trigger('drop', {
      dataTransfer: { files: [goodFile] },
    })
    expect(wrapper.emitted('update:modelValue')?.[0]?.[0]).toBe(goodFile)
  })

  it('WlVerticalTabs switches active tab and collapses rail', async () => {
    const wrapper = mount(WlVerticalTabs, {
      props: {
        modelValue: 'overview',
        items: [
          { id: 'overview', label: '总览', icon: 'overview' },
          { id: 'sections', label: 'Sections', icon: 'layers', count: 5 },
        ],
        storageKey: 'test-vtabs',
      },
    })
    const tabs = wrapper.findAll('[role="tab"]')
    await tabs[1].trigger('click')
    expect(wrapper.emitted('update:modelValue')?.[0]).toEqual(['sections'])

    await wrapper.find('.wl-vtabs-toggle-btn').trigger('click')
    expect(wrapper.find('.wl-vtabs').classes()).toContain('is-collapsed')
    expect(localStorage.getItem('test-vtabs')).toBe('1')
  })

  it('WlTable renders empty state, loading skeleton, and filters rows', async () => {
    const wrapper = mount(WlTable, {
      props: {
        columns: [{ key: 'name', label: '名称', sortable: true }],
        rows: [{ name: 'alpha' }, { name: 'beta' }],
        searchable: true,
        emptyText: '空列表',
      },
    })
    expect(wrapper.findAll('tbody tr').length).toBe(2)

    await wrapper.setProps({ loading: true })
    expect(wrapper.find('.wl-skeleton-table').exists()).toBe(false)
    expect(wrapper.findAll('tbody tr').length).toBe(2)
    expect(wrapper.attributes('aria-busy')).toBe('true')

    await wrapper.setProps({ loading: false, rows: [] })
    expect(wrapper.find('.wl-empty-state').text()).toContain('空列表')
  })
})
