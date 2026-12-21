import { defineStore } from 'pinia'
import { ref } from 'vue'
import { readStored, STORAGE_KEYS, writeStored } from '../utils/storage'

export const useNavigationStore = defineStore('navigation', () => {
  const collapsed = ref(readStored(STORAGE_KEYS.sidebar) === '1')
  const mobileOpen = ref(false)
  function toggleCollapse() {
    collapsed.value = !collapsed.value
    writeStored(STORAGE_KEYS.sidebar, collapsed.value ? '1' : '0')
  }
  function closeMobile() { mobileOpen.value = false }
  return { collapsed, mobileOpen, toggleCollapse, closeMobile }
})
