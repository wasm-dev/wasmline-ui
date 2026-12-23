import { ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'

/**
 * Synchronizes a left `WlVerticalTabs` active tab ID with `?tab=...` in the URL query string
 * so deep-links (from Command Palette, Dashboard, or browser back/forward) work seamlessly.
 */
export function useTabQuery(defaultTab: string, allowedTabs: readonly string[] | (() => string[])) {
  const route = useRoute()
  const router = useRouter()

  function isAllowed(tab: string): boolean {
    const list = typeof allowedTabs === 'function' ? allowedTabs() : allowedTabs
    return list.includes(tab)
  }

  function readQueryTab(): string {
    const raw = route.query.tab
    const value = Array.isArray(raw) ? raw[0] : raw
    if (typeof value === 'string' && value && isAllowed(value)) return value
    return defaultTab
  }

  const activeTab = ref(readQueryTab())

  watch(
    () => route.query.tab,
    () => {
      const next = readQueryTab()
      if (next !== activeTab.value) activeTab.value = next
    },
  )

  watch(activeTab, (tab) => {
    const current = Array.isArray(route.query.tab) ? route.query.tab[0] : route.query.tab
    if (tab === defaultTab && !current) return
    if (current === tab) return
    const nextQuery = { ...route.query }
    if (tab === defaultTab) delete nextQuery.tab
    else nextQuery.tab = tab
    void router.replace({ query: nextQuery })
  })

  return activeTab
}
