import { effectScope } from 'vue'
import { describe, expect, it } from 'vitest'
import { useAsyncTask } from './useAsyncTask'

function deferred<T>() {
  let resolve!: (value: T) => void
  let reject!: (cause: unknown) => void
  const promise = new Promise<T>((yes, no) => { resolve = yes; reject = no })
  return { promise, resolve, reject }
}

describe('scoped asynchronous tasks', () => {
  it('aborts the older request and ignores a late older result', async () => {
    const scope = effectScope()
    const first = deferred<string>()
    const second = deferred<string>()
    const signals: AbortSignal[] = []
    const task = scope.run(() => useAsyncTask((signal, id: number) => { signals.push(signal); return id === 1 ? first.promise : second.promise }))!
    try {
      const old = task.run(1)
      const latest = task.run(2)
      expect(signals[0].aborted).toBe(true)
      second.resolve('latest'); expect((await latest).ok).toBe(true)
      first.resolve('old'); expect((await old).ok).toBe(false)
      expect(task.data.value).toBe('latest'); expect(task.pending.value).toBe(false)
    } finally { scope.stop() }
  })
  it('retains data on refresh failure and exposes the failure', async () => {
    const scope = effectScope()
    let fail = false
    const task = scope.run(() => useAsyncTask(async () => { if (fail) throw new Error('refresh failed'); return 12 }))!
    try {
      await task.run(); fail = true; expect((await task.run()).ok).toBe(false)
      expect(task.data.value).toBe(12); expect(task.error.value).toBe('refresh failed'); expect(task.state.value).toBe('error')
    } finally { scope.stop() }
  })
  it('does not commit or start more work after disposal', async () => {
    const scope = effectScope()
    const pending = deferred<string>()
    let calls = 0
    let signal: AbortSignal | undefined
    const task = scope.run(() => useAsyncTask((value) => { signal = value; calls++; return pending.promise }))!
    const result = task.run()
    scope.stop(); pending.resolve('late')
    expect(signal?.aborted).toBe(true)
    expect((await result).ok).toBe(false); expect(task.data.value).toBe(null)
    expect((await task.run()).ok).toBe(false); expect(calls).toBe(1)
  })
  it('resets data and cancels pending work without displaying an abort error', async () => {
    const scope = effectScope()
    const pending = deferred<string>()
    const task = scope.run(() => useAsyncTask(() => pending.promise))!
    try {
      const result = task.run(); task.reset(); pending.reject(new Error('late failure'))
      expect((await result).ok).toBe(false); expect(task.error.value).toBe(''); expect(task.state.value).toBe('idle')
    } finally { scope.stop() }
  })
})
