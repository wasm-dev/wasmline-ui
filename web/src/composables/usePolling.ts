import { onMounted, onScopeDispose } from 'vue'

// Schedule the next tick after the previous one finishes, never setInterval.
export function usePolling(run: () => Promise<unknown>, interval: number, shouldRun: () => boolean = () => true) {
  let timer: ReturnType<typeof setTimeout> | undefined
  let running = false
  let stopped = true
  let revision = 0

  function schedule() {
    if (!stopped) timer = setTimeout(tick, interval)
  }
  async function tick() {
    if (stopped || running) return
    const current = revision
    running = true
    try {
      if (document.visibilityState !== 'hidden' && shouldRun()) await run()
    } finally {
      running = false
      if (current === revision) schedule()
    }
  }
  function stop() { stopped = true; revision++; clearTimeout(timer); timer = undefined }
  function start() { stop(); stopped = false; schedule() }
  function onVisibility() {
    if (!stopped && document.visibilityState === 'visible' && !running) {
      clearTimeout(timer)
      void tick()
    }
  }

  onMounted(() => { start(); document.addEventListener('visibilitychange', onVisibility) })
  onScopeDispose(() => { stop(); document.removeEventListener('visibilitychange', onVisibility) })
  return { start, stop }
}
