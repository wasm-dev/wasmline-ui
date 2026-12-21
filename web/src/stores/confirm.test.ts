import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import { setLocale } from '../i18n'
import { useConfirm, useConfirmStore } from './confirm'

describe('confirm store', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    setLocale('zh')
  })

  it('resolves true on accept and false on cancel', async () => {
    const store = useConfirmStore()
    const { confirm } = useConfirm()

    const p1 = confirm({ title: '删除', message: '确认删除？', variant: 'danger' })
    expect(store.open).toBe(true)
    expect(store.options.confirmText).toBe('确认删除')
    await store.accept()
    expect(await p1).toBe(true)
    expect(store.open).toBe(false)

    const p2 = confirm({ title: '取消测试', message: '消息' })
    store.cancel()
    expect(await p2).toBe(false)
    expect(store.open).toBe(false)
  })

  it('does not execute an accepted operation again after the dialog closes', async () => {
    const store = useConfirmStore()
    let calls = 0
    const result = store.ask({ title: 'Once', message: 'Fixed example', onConfirm: () => { calls++ } })
    await store.accept(); await store.accept()
    expect(await result).toBe(true)
    expect(calls).toBe(1)
  })

  it('does not replace an operation while it is executing', async () => {
    const store = useConfirmStore()
    let finish!: () => void
    const held = new Promise<void>((resolve) => { finish = resolve })
    const original = store.ask({ title: 'Original', message: 'Fixed example', onConfirm: () => held })
    const accepting = store.accept()
    expect(await store.ask({ title: 'Replacement', message: 'Fixed example' })).toBe(false)
    expect(store.options.title).toBe('Original')
    finish(); await accepting
    expect(await original).toBe(true)
  })

  it('handles async onConfirm busy state and surfaces error without closing', async () => {
    const store = useConfirmStore()
    const { confirm } = useConfirm()

    let failed = true
    const promise = confirm({
      title: '异步删除',
      message: '执行删除',
      variant: 'danger',
      onConfirm: async () => {
        if (failed) throw new Error('network error')
      },
    })

    await store.accept()
    expect(store.open).toBe(true)
    expect(store.busy).toBe(false)
    expect(store.error).toBe('network error')

    failed = false
    await store.accept()
    expect(await promise).toBe(true)
    expect(store.open).toBe(false)
    expect(store.error).toBe('')
  })
})
