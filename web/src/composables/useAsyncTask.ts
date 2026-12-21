import { computed, onScopeDispose, ref, shallowRef } from 'vue'
import { errorMessage, isAbortError } from '../api/client'

export type TaskResult<T> = { ok: true; value: T } | { ok: false; error?: unknown; cancelled?: boolean }
export type RequestState = 'idle' | 'pending' | 'success' | 'error'

// Each invocation owns its controller and revision; stale work cannot commit.
export function useAsyncTask<T, Args extends unknown[] = []>(loader: (signal: AbortSignal, ...args: Args) => Promise<T>) {
  const data = shallowRef<T | null>(null)
  const state = ref<RequestState>('idle')
  const error = ref('')
  let revision = 0
  let controller: AbortController | undefined
  let disposed = false

  function cancel() {
    revision++
    controller?.abort()
    controller = undefined
    if (state.value === 'pending') state.value = data.value === null ? 'idle' : 'success'
  }

  async function run(...args: Args): Promise<TaskResult<T>> {
    if (disposed) return { ok: false, cancelled: true }
    cancel()
    const current = revision
    const ownController = new AbortController()
    controller = ownController
    state.value = 'pending'
    error.value = ''
    try {
      const value = await loader(ownController.signal, ...args)
      if (disposed || current !== revision || ownController.signal.aborted) return { ok: false, cancelled: true }
      data.value = value
      state.value = 'success'
      return { ok: true, value }
    } catch (cause) {
      if (disposed || current !== revision || ownController.signal.aborted || isAbortError(cause)) {
        if (current === revision && !disposed) state.value = data.value === null ? 'idle' : 'success'
        return { ok: false, cancelled: true }
      }
      error.value = errorMessage(cause)
      state.value = 'error'
      return { ok: false, error: cause }
    } finally {
      if (current === revision) controller = undefined
    }
  }

  function reset() {
    cancel()
    data.value = null
    error.value = ''
    state.value = 'idle'
  }

  onScopeDispose(() => { disposed = true; cancel() })
  const pending = computed(() => state.value === 'pending')
  return { data, state, error, pending, run, cancel, reset }
}
