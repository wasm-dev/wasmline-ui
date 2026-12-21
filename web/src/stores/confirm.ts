import { defineStore } from 'pinia'
import { onScopeDispose, ref } from 'vue'
import { t } from '../i18n'

export interface ConfirmOptions {
  title: string; message: string; detail?: string; confirmText?: string; cancelText?: string
  variant?: 'danger' | 'primary'; onConfirm?: () => Promise<void> | void
}
export const useConfirmStore = defineStore('confirm', () => {
  const open = ref(false)
  const busy = ref(false)
  const error = ref('')
  const options = ref<ConfirmOptions>({ title: t('确认操作', 'Confirm action'), message: '', confirmText: t('确认', 'Confirm'), cancelText: t('取消', 'Cancel'), variant: 'primary' })
  let resolver: ((value: boolean) => void) | undefined
  let revision = 0
  function ask(value: ConfirmOptions): Promise<boolean> {
    // Do not replace the operation currently being confirmed/executed.
    if (busy.value) return Promise.resolve(false)
    resolver?.(false)
    revision++
    options.value = { confirmText: value.variant === 'danger' ? t('确认删除', 'Delete') : t('确认', 'Confirm'), cancelText: t('取消', 'Cancel'), variant: 'primary', ...value }
    error.value = ''; open.value = true
    return new Promise((resolve) => { resolver = resolve })
  }
  async function accept() {
    if (!open.value || busy.value) return
    const current = revision
    const operation = options.value.onConfirm
    error.value = ''
    busy.value = true
    try {
      await operation?.()
      if (current !== revision) return
      open.value = false
      const done = resolver; resolver = undefined; done?.(true)
    } catch (cause) {
      if (current === revision) error.value = cause instanceof Error ? cause.message : String(cause)
    } finally { if (current === revision) busy.value = false }
  }
  function cancel() {
    if (busy.value) return
    revision++; open.value = false; error.value = ''
    const done = resolver; resolver = undefined; done?.(false)
  }
  onScopeDispose(() => { revision++; resolver?.(false); resolver = undefined })
  return { open, busy, error, options, ask, accept, cancel }
})
export function useConfirm() {
  const store = useConfirmStore()
  return { confirm: (options: ConfirmOptions) => store.ask(options) }
}
