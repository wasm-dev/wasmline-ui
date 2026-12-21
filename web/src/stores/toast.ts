import { defineStore } from 'pinia'
import { onScopeDispose, ref } from 'vue'

export const DEFAULT_TOAST_DURATION = 5000

export const useToastStore = defineStore('toast', () => {
  const message = ref('')
  const visible = ref(false)
  const paused = ref(false)
  const duration = ref(DEFAULT_TOAST_DURATION)
  const progress = ref(1)
  const revision = ref(0)

  let timer: ReturnType<typeof setTimeout> | undefined
  let rafId = 0
  let startedAt = 0

  function stopTimers() {
    clearTimeout(timer)
    timer = undefined
    if (rafId && typeof window !== 'undefined' && typeof window.cancelAnimationFrame === 'function') {
      window.cancelAnimationFrame(rafId)
    }
    rafId = 0
  }

  function startCountdown() {
    stopTimers()
    paused.value = false
    progress.value = 1
    const ms = duration.value
    startedAt = typeof performance !== 'undefined' ? performance.now() : Date.now()
    timer = setTimeout(hide, ms)

    if (typeof window !== 'undefined' && typeof window.requestAnimationFrame === 'function') {
      const tick = (now: number) => {
        if (!visible.value || paused.value) return
        const elapsed = Math.max(0, now - startedAt)
        const remaining = Math.max(0, 1 - elapsed / ms)
        progress.value = remaining
        if (remaining > 0) {
          rafId = window.requestAnimationFrame(tick)
        }
      }
      rafId = window.requestAnimationFrame(tick)
    }
  }

  function hide() {
    stopTimers()
    visible.value = false
    paused.value = false
    progress.value = 0
  }

  function show(text: string, customDuration = DEFAULT_TOAST_DURATION) {
    message.value = text
    duration.value = Math.max(1500, customDuration)
    revision.value++
    visible.value = true
    startCountdown()
  }

  function pauseAndReset() {
    if (!visible.value) return
    stopTimers()
    paused.value = true
    progress.value = 1
  }

  function resumeFromStart() {
    if (!visible.value) return
    startCountdown()
  }

  onScopeDispose(() => stopTimers())
  return {
    message,
    visible,
    paused,
    duration,
    progress,
    revision,
    show,
    hide,
    pauseAndReset,
    resumeFromStart,
  }
})
