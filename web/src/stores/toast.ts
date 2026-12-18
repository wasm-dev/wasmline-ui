import { defineStore } from 'pinia'
import { ref } from 'vue'

export const useToastStore = defineStore('toast', () => {
  const message = ref('')
  const visible = ref(false)
  let timer: ReturnType<typeof setTimeout> | undefined

  function show(text: string) {
    message.value = text
    visible.value = true
    if (timer) clearTimeout(timer)
    timer = setTimeout(() => { visible.value = false }, 5000)
  }
  function hide() {
    visible.value = false
    if (timer) clearTimeout(timer)
  }
  return { message, visible, show, hide }
})
