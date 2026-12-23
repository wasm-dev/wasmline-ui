import { defineStore } from 'pinia'
import { computed, onScopeDispose, ref } from 'vue'

export const DEFAULT_TOAST_DURATION = 5000
export type ToastVariant = 'info' | 'success' | 'warning' | 'error'

export interface ToastOptions {
  duration?: number
  variant?: ToastVariant
  actionLabel?: string
  onAction?: () => void
}

export interface ToastItem {
  id: number
  message: string
  variant: ToastVariant
  duration: number
  progress: number
  paused: boolean
  actionLabel?: string
  onAction?: () => void
}

export const useToastStore = defineStore('toast', () => {
  const items = ref<ToastItem[]>([])
  const revision = ref(0)

  const timers = new Map<number, ReturnType<typeof setTimeout>>()
  const starts = new Map<number, number>()
  let rafId = 0

  const latest = computed(() => items.value[items.value.length - 1] ?? null)
  const message = computed(() => latest.value?.message ?? '')
  const visible = computed(() => items.value.length > 0)
  const paused = computed(() => latest.value?.paused ?? false)
  const duration = computed(() => latest.value?.duration ?? DEFAULT_TOAST_DURATION)
  const progress = computed({
    get: () => latest.value?.progress ?? 0,
    set: (val: number) => {
      if (latest.value) latest.value.progress = val
    },
  })

  function stopRafIfIdle() {
    const anyActive = items.value.some((item) => !item.paused)
    if (!anyActive && rafId && typeof window !== 'undefined' && typeof window.cancelAnimationFrame === 'function') {
      window.cancelAnimationFrame(rafId)
      rafId = 0
    }
  }

  function ensureRaf() {
    if (rafId || typeof window === 'undefined' || typeof window.requestAnimationFrame !== 'function') return
    const tick = (now: number) => {
      let active = false
      for (const item of items.value) {
        if (item.paused) continue
        active = true
        const started = starts.get(item.id) ?? now
        const elapsed = Math.max(0, now - started)
        item.progress = Math.max(0, 1 - elapsed / item.duration)
      }
      if (active) {
        rafId = window.requestAnimationFrame(tick)
      } else {
        rafId = 0
      }
    }
    rafId = window.requestAnimationFrame(tick)
  }

  function clearItemTimer(id: number) {
    const handle = timers.get(id)
    if (handle !== undefined) {
      clearTimeout(handle)
      timers.delete(id)
    }
  }

  function startItemCountdown(item: ToastItem) {
    clearItemTimer(item.id)
    item.paused = false
    item.progress = 1
    starts.set(item.id, typeof performance !== 'undefined' ? performance.now() : Date.now())
    timers.set(
      item.id,
      setTimeout(() => dismiss(item.id), item.duration),
    )
    ensureRaf()
  }

  function dismiss(id?: number) {
    if (id === undefined) {
      for (const handle of timers.values()) clearTimeout(handle)
      timers.clear()
      starts.clear()
      items.value = []
      stopRafIfIdle()
      return
    }
    clearItemTimer(id)
    starts.delete(id)
    items.value = items.value.filter((item) => item.id !== id)
    stopRafIfIdle()
  }

  function hide() {
    dismiss()
  }

  function show(text: string, durationOrOptions: number | ToastOptions = DEFAULT_TOAST_DURATION) {
    const opts: ToastOptions =
      typeof durationOrOptions === 'number'
        ? { duration: durationOrOptions }
        : durationOrOptions
    const ms = Math.max(1500, opts.duration ?? DEFAULT_TOAST_DURATION)
    const id = ++revision.value
    const item: ToastItem = {
      id,
      message: text,
      variant: opts.variant ?? 'info',
      duration: ms,
      progress: 1,
      paused: false,
      actionLabel: opts.actionLabel,
      onAction: opts.onAction,
    }
    while (items.value.length >= 3) {
      const oldest = items.value[0]
      if (oldest) dismiss(oldest.id)
    }
    items.value.push(item)
    const reactiveItem = items.value[items.value.length - 1]
    if (reactiveItem) startItemCountdown(reactiveItem)
  }

  function pauseAndReset(id?: number) {
    const target = id !== undefined ? items.value.find((i) => i.id === id) : latest.value
    if (!target) return
    clearItemTimer(target.id)
    target.paused = true
    target.progress = 1
    stopRafIfIdle()
  }

  function resumeFromStart(id?: number) {
    const target = id !== undefined ? items.value.find((i) => i.id === id) : latest.value
    if (!target) return
    startItemCountdown(target)
  }

  onScopeDispose(() => dismiss())
  return {
    items,
    message,
    visible,
    paused,
    duration,
    progress,
    revision,
    show,
    hide,
    dismiss,
    pauseAndReset,
    resumeFromStart,
  }
})
