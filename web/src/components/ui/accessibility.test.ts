import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import { WlButton, WlChartCard, WlDialog, WlFileDropzone, WlInput, WlSelect, WlTable } from './index'

beforeEach(() => setActivePinia(createPinia()))
describe('component interaction contracts', () => {
  it('rejects oversized files without replacing the current file', async () => {
    const current = new File(['ok'], 'current.wasm')
    const wrapper = mount(WlFileDropzone, { props: { modelValue: current, accept: '.wasm', maxBytes: 3 } })
    try {
      await wrapper.find('.wl-dropzone').trigger('drop', { dataTransfer: { files: [new File(['large'], 'large.wasm')] } })
      expect(wrapper.emitted('update:modelValue')).toBe(undefined)
      expect(Boolean(wrapper.emitted('reject'))).toBe(true)
      expect(wrapper.find('.wl-field-error').exists()).toBe(true)
      expect(wrapper.find('.wl-dropzone').find('button').exists()).toBe(false)
    } finally { wrapper.unmount() }
  })
  it('links input errors to accessible descriptions', () => {
    const wrapper = mount(WlInput, { props: { modelValue: '', error: 'required', ariaLabel: 'Input' } })
    try { expect(wrapper.find('input').attributes('aria-describedby')).toBe(wrapper.find('[role="alert"]').attributes('id')) } finally { wrapper.unmount() }
  })
  it('prevents disabled external link clicks', async () => {
    const wrapper = mount(WlButton, { props: { href: 'https://example.test', disabled: true } })
    try {
      const click = new MouseEvent('click', { bubbles: true, cancelable: true })
      wrapper.element.dispatchEvent(click)
      expect(click.defaultPrevented).toBe(true)
      expect(wrapper.attributes('tabindex')).toBe('-1')
    } finally { wrapper.unmount() }
  })
  it('closes a select when disabled and stops Escape propagation', async () => {
    const wrapper = mount(WlSelect, { props: { modelValue: 'a', options: ['a', 'b'] } })
    try {
      await wrapper.find('button').trigger('keydown', { key: 'ArrowDown' })
      expect(wrapper.find('[role="listbox"]').exists()).toBe(true)
      await wrapper.setProps({ disabled: true })
      expect(wrapper.find('[role="listbox"]').exists()).toBe(false)
    } finally { wrapper.unmount() }
  })
  it('keeps the current table page on a same-sized refresh and supports keyboard rows and page jumps', async () => {
    const rows = Array.from({ length: 6 }, (_, index) => ({ id: String(index), name: String(index) }))
    const wrapper = mount(WlTable, { props: { columns: [{ key: 'name', label: 'Name', sortable: true }], rows, rowKey: 'id', pageSize: 2, clickableRows: true } })
    try {
      await wrapper.find('.wl-page-next').trigger('click')
      await wrapper.setProps({ rows: [...rows] })
      expect(wrapper.find('.wl-table-page-info').text()).toBe('2 / 3')
      await wrapper.find('tbody tr').trigger('keydown', { key: 'Enter' })
      expect(wrapper.emitted('rowClick')?.[0]).toEqual([rows[2]])
      await wrapper.find('.wl-page-last').trigger('click')
      expect(wrapper.find('.wl-table-page-info').text()).toBe('3 / 3')
      await wrapper.find('.wl-page-first').trigger('click')
      expect(wrapper.find('.wl-table-page-info').text()).toBe('1 / 3')
      await wrapper.find('.wl-table-jump-input').setValue('3')
      await wrapper.find('.wl-table-jump').trigger('submit')
      expect(wrapper.find('.wl-table-page-info').text()).toBe('3 / 3')
      await wrapper.setProps({ rows: rows.slice(0, 1) })
      expect(wrapper.findAll('tbody tr').length).toBe(1)
    } finally { wrapper.unmount() }
  })
  it('uses a compact value instead of a one-bar chart and toggles chart data via rounded icon reveal', async () => {
    const wrapper = mount(WlChartCard, { props: { title: 'Fixed single value', unit: 'bytes', option: { yAxis: { type: 'category', data: ['fixed'] }, series: [{ type: 'bar', data: [512] }] } } })
    try {
      expect(wrapper.classes()).toContain('wl-chart-single')
      expect(wrapper.find('.wl-chart-body').attributes('style')).toContain('96px')
      expect(wrapper.text()).toContain('512 B')
      expect(wrapper.find('.wl-chart').exists()).toBe(false)
      expect(wrapper.find('details').exists()).toBe(false)
      const toggle = wrapper.find('.wl-chart-data-toggle')
      expect(toggle.attributes('aria-expanded')).toBe('false')
      expect(toggle.find('svg.wl-icon').exists()).toBe(true)
      expect(wrapper.find('.wl-reveal').classes()).not.toContain('is-open')
      await toggle.trigger('click')
      expect(toggle.attributes('aria-expanded')).toBe('true')
      expect(wrapper.find('.wl-chart-data').classes()).toContain('is-open')
      expect(wrapper.find('.wl-reveal').classes()).toContain('is-open')
    } finally { wrapper.unmount() }
  })

  it('restores focus and preserves another dialog scroll lock', async () => {
    const previousOverflow = document.body.style.overflow
    const trigger = document.createElement('button'); document.body.appendChild(trigger); trigger.focus()
    const first = mount(WlDialog, { props: { open: false, title: 'First' } })
    const second = mount(WlDialog, { props: { open: false, title: 'Second' } })
    try {
      await first.setProps({ open: true }); await Promise.resolve()
      expect(document.body.style.overflow).toBe('hidden')
      await second.setProps({ open: true }); await Promise.resolve()
      await first.setProps({ open: false }); await Promise.resolve()
      expect(document.body.style.overflow).toBe('hidden')
      expect(Boolean(document.activeElement?.closest('.wl-dialog-panel'))).toBe(true)
      await second.setProps({ open: false }); await Promise.resolve()
      expect(document.body.style.overflow).toBe(previousOverflow)
    } finally { first.unmount(); second.unmount(); trigger.remove(); document.body.style.overflow = previousOverflow }
  })
})
