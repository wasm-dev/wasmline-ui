import { onScopeDispose, ref } from 'vue'

export function useMediaQuery(query: string) {
  const media = typeof window.matchMedia === 'function' ? window.matchMedia(query) : undefined
  const matches = ref(media?.matches || false)
  function update() { matches.value = media?.matches || false }
  media?.addEventListener?.('change', update)
  onScopeDispose(() => media?.removeEventListener?.('change', update))
  return matches
}
