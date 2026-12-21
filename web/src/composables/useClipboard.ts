import { t } from '../i18n'
import { useToastStore } from '../stores/toast'

export function useClipboard() {
  const toast = useToastStore()
  return async function copy(text: string, label = t('内容', 'content')): Promise<boolean> {
    if (!text) return false
    try {
      await navigator.clipboard.writeText(text)
      toast.show(t(`已复制${label}`, `Copied ${label}`))
      return true
    } catch {
      toast.show(t('复制失败，请手动选择复制', 'Copy failed. Select and copy manually.'))
      return false
    }
  }
}
