import { useToastStore } from '../stores/toast'

export function useClipboard() {
  const toast = useToastStore()
  return async function copy(text: string, label = '内容'): Promise<boolean> {
    if (!text) return false
    try {
      await navigator.clipboard.writeText(text)
      toast.show(`已复制${label}`)
      return true
    } catch {
      toast.show('复制失败，请手动选择复制')
      return false
    }
  }
}
