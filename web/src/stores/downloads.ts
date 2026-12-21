import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { api } from '../api/services'

export type DownloadRecordKind = 'compiler' | 'artifact' | 'manifest' | 'other'
export type DownloadRecordStatus = 'active' | 'downloading' | 'verifying' | 'installing' | 'completed' | 'failed' | 'cancelled'

export interface DownloadRecord {
  id: string
  kind: DownloadRecordKind
  name: string
  detail?: string
  sizeBytes?: number | null
  downloadedBytes?: number
  totalBytes?: number | null
  speedBytesPerSec?: number
  percent?: number | null
  status: DownloadRecordStatus
  createdAt: number
}

function isRunningStatus(status: DownloadRecordStatus): boolean {
  return status === 'active' || status === 'downloading' || status === 'verifying' || status === 'installing'
}

export const useDownloadsStore = defineStore('downloads', () => {
  const records = ref<DownloadRecord[]>([])
  let pollTimer: number | undefined

  const activeCount = computed(() => records.value.filter((item) => isRunningStatus(item.status)).length)
  const hasActiveCompiler = computed(() =>
    records.value.some((item) => item.kind === 'compiler' && isRunningStatus(item.status)),
  )

  function stopCompilerPoll() {
    if (pollTimer !== undefined && typeof window !== 'undefined') {
      window.clearInterval(pollTimer)
      pollTimer = undefined
    }
  }

  async function syncCompilerDownloads() {
    try {
      const res = await api.compilers.downloads()
      const list = res?.downloads || []
      for (const item of list) {
        const match = records.value.find(
          (entry) => entry.kind === 'compiler' && entry.name === item.archiveName && (!entry.detail || entry.detail === item.buildHost),
        )
        if (match) {
          match.downloadedBytes = item.downloadedBytes
          match.totalBytes = item.totalBytes
          match.sizeBytes = item.totalBytes
          match.speedBytesPerSec = item.speedBytesPerSec
          match.percent = item.percent
          if (['downloading', 'verifying', 'installing'].includes(item.status)) {
            match.status = item.status as DownloadRecordStatus
          }
        } else if (['downloading', 'verifying', 'installing'].includes(item.status)) {
          records.value.unshift({
            id: `srv-${item.key}`,
            kind: 'compiler',
            name: item.archiveName,
            detail: item.buildHost,
            downloadedBytes: item.downloadedBytes,
            totalBytes: item.totalBytes,
            sizeBytes: item.totalBytes,
            speedBytesPerSec: item.speedBytesPerSec,
            percent: item.percent,
            status: item.status as DownloadRecordStatus,
            createdAt: Date.now(),
          })
        }
      }
      if (!hasActiveCompiler.value) {
        stopCompilerPoll()
      }
    } catch { /* ignore transient poll errors */ }
  }

  function startCompilerPoll() {
    if (pollTimer !== undefined || typeof window === 'undefined') return
    void syncCompilerDownloads()
    pollTimer = window.setInterval(() => {
      void syncCompilerDownloads()
    }, 350)
  }

  function begin(input: { kind: DownloadRecordKind; name: string; detail?: string; sizeBytes?: number | null }): string {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2, 8)}`
    records.value.unshift({
      id,
      kind: input.kind,
      name: input.name,
      detail: input.detail,
      sizeBytes: input.sizeBytes ?? null,
      downloadedBytes: 0,
      totalBytes: input.sizeBytes ?? null,
      speedBytesPerSec: 0,
      percent: 0,
      status: 'downloading',
      createdAt: Date.now(),
    })
    if (records.value.length > 30) {
      records.value = records.value.slice(0, 30)
    }
    if (input.kind === 'compiler') {
      startCompilerPoll()
    }
    return id
  }

  function finish(id: string, patch?: { sizeBytes?: number | null; detail?: string }) {
    const item = records.value.find((entry) => entry.id === id)
    if (!item) return
    item.status = 'completed'
    item.percent = 100
    item.speedBytesPerSec = 0
    if (patch?.sizeBytes !== undefined) {
      item.sizeBytes = patch.sizeBytes
      item.totalBytes = patch.sizeBytes
      if (patch.sizeBytes) item.downloadedBytes = patch.sizeBytes
    }
    if (patch?.detail !== undefined) item.detail = patch.detail
    if (!hasActiveCompiler.value) stopCompilerPoll()
  }

  function fail(id: string, detail?: string) {
    const item = records.value.find((entry) => entry.id === id)
    if (!item) return
    item.status = 'failed'
    item.speedBytesPerSec = 0
    if (detail) item.detail = detail
    if (!hasActiveCompiler.value) stopCompilerPoll()
  }

  function clearFinished() {
    records.value = records.value.filter((item) => isRunningStatus(item.status))
  }

  return {
    records,
    activeCount,
    begin,
    finish,
    fail,
    clearFinished,
    syncCompilerDownloads,
  }
})
