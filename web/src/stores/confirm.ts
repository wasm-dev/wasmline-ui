import { defineStore } from 'pinia'
import { ref } from 'vue'

export interface ConfirmOptions {
  title: string
  message: string
  detail?: string
  confirmText?: string
  cancelText?: string
  variant?: 'danger' | 'primary'
  onConfirm?: () => Promise<void> | void
}

export const useConfirmStore = defineStore('confirm', () => {
  const open = ref(false)
  const busy = ref(false)
  const error = ref('')
  const options = ref<ConfirmOptions>({
    title: '确认操作',
    message: '',
    confirmText: '确认',
    cancelText: '取消',
    variant: 'primary',
  })

  let resolver: ((value: boolean) => void) | null = null

  function ask(opts: ConfirmOptions): Promise<boolean> {
    if (resolver) {
      resolver(false)
      resolver = null
    }
    options.value = {
      confirmText: opts.variant === 'danger' ? '确认删除' : '确认',
      cancelText: '取消',
      variant: 'primary',
      ...opts,
    }
    error.value = ''
    busy.value = false
    open.value = true
    return new Promise<boolean>((resolve) => {
      resolver = resolve
    })
  }

  async function accept() {
    if (busy.value) return
    error.value = ''
    if (options.value.onConfirm) {
      busy.value = true
      try {
        await options.value.onConfirm()
        open.value = false
        const done = resolver
        resolver = null
        done?.(true)
      } catch (err) {
        error.value = err instanceof Error ? err.message : String(err)
      } finally {
        busy.value = false
      }
      return
    }
    open.value = false
    const done = resolver
    resolver = null
    done?.(true)
  }

  function cancel() {
    if (busy.value) return
    open.value = false
    error.value = ''
    const done = resolver
    resolver = null
    done?.(false)
  }

  return { open, busy, error, options, ask, accept, cancel }
})

export function useConfirm() {
  const store = useConfirmStore()
  return {
    confirm: (opts: ConfirmOptions) => store.ask(opts),
  }
}
