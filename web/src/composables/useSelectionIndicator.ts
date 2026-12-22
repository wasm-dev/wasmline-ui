import { nextTick, onMounted, onScopeDispose, ref, watch, type Ref } from 'vue'

export function useSelectionIndicator(container: Ref<HTMLElement | null>, selector: string, dependencies: () => unknown[]) {
  const top = ref(0)
  const height = ref(40)
  const visible = ref(false)
  let timer: ReturnType<typeof setTimeout> | undefined
  let observer: ResizeObserver | undefined
  let disposed = false
  function update() {
    if (disposed) return
    const list = container.value
    const selected = list?.querySelector<HTMLElement>(selector)
    if (!list || !selected) { visible.value = false; return }
    const rect = selected.getBoundingClientRect()
    top.value = rect.top - list.getBoundingClientRect().top + list.scrollTop
    height.value = rect.height
    visible.value = true
  }
  watch(dependencies, async () => {
    clearTimeout(timer)
    await nextTick()
    if (disposed) return
    update()
    timer = setTimeout(update, 250)
  }, { immediate: true })
  function onTransitionEnd(event: TransitionEvent) {
    if (event.propertyName === 'height' || event.propertyName === 'gap' || event.propertyName === 'margin-bottom') {
      update()
    }
  }
  onMounted(() => {
    update()
    window.addEventListener('resize', update)
    container.value?.addEventListener('transitionend', onTransitionEnd)
    if (container.value && typeof ResizeObserver !== 'undefined') {
      observer = new ResizeObserver(update)
      observer.observe(container.value)
    }
  })
  onScopeDispose(() => {
    disposed = true
    clearTimeout(timer)
    observer?.disconnect()
    container.value?.removeEventListener('transitionend', onTransitionEnd)
    window.removeEventListener('resize', update)
  })
  return { top, height, visible, update }
}
