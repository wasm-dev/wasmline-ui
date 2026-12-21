import { defineStore } from 'pinia'
import { onScopeDispose, ref } from 'vue'

export const useToastStore = defineStore('toast', () => {
  const message = ref('')
  const visible = ref(false)
  let timer: ReturnType<typeof setTimeout> | undefined
  function hide() { clearTimeout(timer); timer = undefined; visible.value = false }
  function show(text: string) {
    clearTimeout(timer)
    message.value = text
    visible.value = true
    timer = setTimeout(hide, 5000)
  }
  onScopeDispose(() => clearTimeout(timer))
  return { message, visible, show, hide }
})
