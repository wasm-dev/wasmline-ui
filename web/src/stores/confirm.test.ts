import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import { useConfirm, useConfirmStore } from './confirm'

describe('confirm store', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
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
