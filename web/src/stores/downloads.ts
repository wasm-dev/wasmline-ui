import { defineStore } from 'pinia'
import { computed, ref } from 'vue'

export type DownloadRecordKind = 'compiler' | 'artifact' | 'manifest' | 'other'
export type DownloadRecordStatus = 'active' | 'completed' | 'failed' | 'cancelled'

export interface DownloadRecord {
  id: string
  kind: DownloadRecordKind
  name: string
  detail?: string
  sizeBytes?: number | null
  status: DownloadRecordStatus
  createdAt: number
}

export const useDownloadsStore = defineStore('downloads', () => {
  const records = ref<DownloadRecord[]>([])

  const activeCount = computed(() => records.value.filter((item) => item.status === 'active').length)

  function begin(input: { kind: DownloadRecordKind; name: string; detail?: string; sizeBytes?: number | null }): string {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2, 8)}`
    records.value.unshift({
      id,
      kind: input.kind,
      name: input.name,
      detail: input.detail,
      sizeBytes: input.sizeBytes ?? null,
      status: 'active',
      createdAt: Date.now(),
    })
    if (records.value.length > 30) {
      records.value = records.value.slice(0, 30)
    }
    return id
  }

  function finish(id: string, patch?: { sizeBytes?: number | null; detail?: string }) {
    const item = records.value.find((entry) => entry.id === id)
    if (!item) return
    item.status = 'completed'
    if (patch?.sizeBytes !== undefined) item.sizeBytes = patch.sizeBytes
    if (patch?.detail !== undefined) item.detail = patch.detail
  }

  function fail(id: string, detail?: string) {
    const item = records.value.find((entry) => entry.id === id)
    if (!item) return
    item.status = 'failed'
    if (detail) item.detail = detail
  }

  function clearFinished() {
    records.value = records.value.filter((item) => item.status === 'active')
  }

  return {
    records,
    activeCount,
    begin,
    finish,
    fail,
    clearFinished,
  }
})
