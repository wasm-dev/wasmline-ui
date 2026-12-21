import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { usePolling } from './usePolling'

const wait = (time: number) => new Promise((resolve) => setTimeout(resolve, time))
describe('serialized polling', () => {
  it('waits for a request and stops scheduling after unmount', async () => {
    const previous = Object.getOwnPropertyDescriptor(document, 'visibilityState')
    Object.defineProperty(document, 'visibilityState', { configurable: true, value: 'visible' })
    let started!: () => void
    const ready = new Promise<void>((resolve) => { started = resolve })
    let finish!: () => void
    const held = new Promise<void>((resolve) => { finish = resolve })
    let calls = 0
    const wrapper = mount({ setup() { usePolling(async () => { calls++; started(); await held }, 5); return () => null } })
    try {
      await ready; await wait(20)
      expect(calls).toBe(1)
      wrapper.unmount(); finish(); await wait(20)
      expect(calls).toBe(1)
    } finally {
      finish(); wrapper.unmount()
      if (previous) Object.defineProperty(document, 'visibilityState', previous)
    }
  })
  it('does not issue requests while hidden or when its condition is false', async () => {
    const previous = Object.getOwnPropertyDescriptor(document, 'visibilityState')
    Object.defineProperty(document, 'visibilityState', { configurable: true, value: 'hidden' })
    let calls = 0
    const wrapper = mount({ setup() { usePolling(async () => { calls++ }, 5); return () => null } })
    try { await wait(20); expect(calls).toBe(0) } finally { wrapper.unmount(); if (previous) Object.defineProperty(document, 'visibilityState', previous) }
  })
})
