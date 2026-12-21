import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { api } from '../api/services'
import { errorMessage } from '../api/client'
import { useToastStore } from './toast'
import { t } from '../i18n'

export type DownloadRecordKind = 'compiler' | 'artifact' | 'manifest' | 'other'
export type DownloadRecordStatus = 'active' | 'downloading' | 'verifying' | 'installing' | 'completed' | 'failed' | 'cancelled'

export interface DownloadRecord {
  id: string
  kind: DownloadRecordKind
  name: string
  detail?: string
  profileId?: string
  buildHost?: string
  destinationPath?: string
  error?: string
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
  const cleaningTemp = ref(false)
  let pollTimer: number | undefined

  const activeCount = computed(() => records.value.filter((item) => isRunningStatus(item.status)).length)
  const hasActiveCompiler = computed(() =>
    records.value.some((item) => item.kind === 'compiler' && isRunningStatus(item.status)),
  )
  const hasFailedOrCancelled = computed(() =>
    records.value.some((item) => item.status === 'failed' || item.status === 'cancelled'),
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
          (entry) =>
            entry.kind === 'compiler'
            && entry.name === item.archiveName
            && (!entry.buildHost || entry.buildHost === item.buildHost),
        )
        if (match) {
          match.profileId = item.profileId || match.profileId
          match.buildHost = item.buildHost || match.buildHost
          match.destinationPath = item.cacheDir || match.destinationPath
          match.downloadedBytes = item.downloadedBytes
          match.totalBytes = item.totalBytes
          match.sizeBytes = item.totalBytes
          match.speedBytesPerSec = item.speedBytesPerSec
          match.percent = item.percent
          if (item.error) match.error = item.error
          if (['downloading', 'verifying', 'installing', 'cancelled', 'failed', 'completed'].includes(item.status)) {
            match.status = item.status as DownloadRecordStatus
          }
        } else {
          records.value.unshift({
            id: `srv-${item.key}`,
            kind: 'compiler',
            name: item.archiveName,
            detail: item.buildHost,
            profileId: item.profileId,
            buildHost: item.buildHost,
            destinationPath: item.cacheDir,
            error: item.error || undefined,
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

  function begin(input: {
    kind: DownloadRecordKind
    name: string
    detail?: string
    profileId?: string
    buildHost?: string
    destinationPath?: string
    sizeBytes?: number | null
  }): string {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2, 8)}`
    records.value.unshift({
      id,
      kind: input.kind,
      name: input.name,
      detail: input.detail,
      profileId: input.profileId,
      buildHost: input.buildHost,
      destinationPath: input.destinationPath,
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

  function finish(id: string, patch?: { sizeBytes?: number | null; detail?: string; destinationPath?: string }) {
    const item = records.value.find((entry) => entry.id === id)
    if (!item) return
    item.status = 'completed'
    item.percent = 100
    item.speedBytesPerSec = 0
    item.error = undefined
    if (patch?.sizeBytes !== undefined) {
      item.sizeBytes = patch.sizeBytes
      item.totalBytes = patch.sizeBytes
      if (patch.sizeBytes) item.downloadedBytes = patch.sizeBytes
    }
    if (patch?.detail !== undefined) item.detail = patch.detail
    if (patch?.destinationPath !== undefined) item.destinationPath = patch.destinationPath
    if (!hasActiveCompiler.value) stopCompilerPoll()
  }

  function fail(id: string, detail?: string, cancelled = false) {
    const item = records.value.find((entry) => entry.id === id)
    if (!item) return
    item.status = cancelled ? 'cancelled' : 'failed'
    item.speedBytesPerSec = 0
    if (detail) item.error = detail
    if (!hasActiveCompiler.value) stopCompilerPoll()
  }

  async function cancelCompiler(record: DownloadRecord) {
    if (record.kind !== 'compiler' || !record.profileId || !record.buildHost) return
    try {
      await api.compilers.cancel({ profileId: record.profileId, buildHost: record.buildHost })
      record.status = 'cancelled'
      record.speedBytesPerSec = 0
      useToastStore().show(t(`已取消下载 ${record.name}`, `Cancelled download ${record.name}`))
    } catch (cause) {
      useToastStore().show(errorMessage(cause))
    }
  }

  async function retryRecord(record: DownloadRecord) {
    if (record.kind !== 'compiler' || !record.profileId || !record.buildHost) return
    record.status = 'downloading'
    record.error = undefined
    record.downloadedBytes = 0
    record.percent = 0
    record.speedBytesPerSec = 0
    startCompilerPoll()
    try {
      await api.compilers.install({ profileId: record.profileId, buildHost: record.buildHost })
      finish(record.id)
      useToastStore().show(t(`已重新安装 ${record.name}`, `Reinstalled ${record.name}`))
    } catch (cause) {
      const msg = errorMessage(cause)
      fail(record.id, msg, msg.toLowerCase().includes('cancelled'))
    }
  }

  async function cleanupTempFiles() {
    if (cleaningTemp.value) return
    cleaningTemp.value = true
    try {
      const res = await api.maintenance.cleanup(['tempFiles'])
      useToastStore().show(
        res.freedBytes > 0
          ? t(`已清理残留临时文件，释放 ${res.freedBytes} B`, `Cleaned temp files (${res.freedBytes} B freed)`)
          : t('已完成残留临时文件检查与清理', 'Temporary leftover files cleaned'),
      )
    } catch (cause) {
      useToastStore().show(errorMessage(cause))
    } finally {
      cleaningTemp.value = false
    }
  }

  function removeRecord(id: string) {
    records.value = records.value.filter((item) => item.id !== id)
  }

  function clearFinished() {
    records.value = records.value.filter((item) => isRunningStatus(item.status))
  }

  return {
    records,
    activeCount,
    hasFailedOrCancelled,
    cleaningTemp,
    begin,
    finish,
    fail,
    cancelCompiler,
    retryRecord,
    cleanupTempFiles,
    removeRecord,
    clearFinished,
    syncCompilerDownloads,
  }
})
