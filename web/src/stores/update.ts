import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { api } from '../api/services'
import { errorMessage } from '../api/client'
import type { ChangelogEntry, UpdateCheckResult, UpdateTaskProgress } from '../api/types'
import { useToastStore } from './toast'
import { readStored, STORAGE_KEYS, writeStored } from '../utils/storage'
import { t } from '../i18n'

export const UPDATE_CHECK_INTERVAL_OPTIONS = [30, 60, 300, 900, 1800, 3600] as const
export const DEFAULT_UPDATE_CHECK_INTERVAL_SECONDS = 300

function loadIntervalSeconds(): number {
  const raw = Number(readStored(STORAGE_KEYS.updateCheckInterval, String(DEFAULT_UPDATE_CHECK_INTERVAL_SECONDS)))
  if (!Number.isFinite(raw) || raw < 15 || raw > 86400) return DEFAULT_UPDATE_CHECK_INTERVAL_SECONDS
  return Math.round(raw)
}

export const useUpdateStore = defineStore('update', () => {
  const autoCheckEnabled = ref(readStored(STORAGE_KEYS.autoCheckUpdates, '1') !== '0')
  const checkIntervalSeconds = ref(loadIntervalSeconds())
  const mirror = ref(readStored(STORAGE_KEYS.updateMirror, ''))
  const appVersion = ref(typeof __APP_VERSION__ !== 'undefined' ? __APP_VERSION__ : '1.1.6')
  const info = ref<UpdateCheckResult | null>(null)
  const task = ref<UpdateTaskProgress | null>(null)
  const history = ref<ChangelogEntry[]>([])
  const historyLoading = ref(false)
  const dialogTab = ref<'latest' | 'history'>('latest')
  const checking = ref(false)
  const applying = ref(false)
  const restarting = ref(false)
  const cancelling = ref(false)
  const error = ref('')
  const dialogOpen = ref(false)
  const lastCheckedAt = ref<number | null>(null)

  let initialized = false
  let pollTimer: number | undefined
  let progressTimer: number | undefined
  let visibilityBound = false

  const hasUpdate = computed(() => Boolean(info.value?.updateAvailable))
  const canOnlineUpdate = computed(() =>
    Boolean(info.value?.updateAvailable && (info.value.canSelfReplace || info.value.suggestedUserPath)),
  )
  const needsUserMigration = computed(() =>
    Boolean(info.value && !info.value.canSelfReplace && info.value.suggestedUserPath),
  )
  const isDownloading = computed(() =>
    Boolean(task.value && ['starting', 'downloading', 'verifying', 'installing'].includes(task.value.status)),
  )
  const canCancelDownload = computed(() =>
    Boolean(task.value && ['starting', 'downloading', 'verifying'].includes(task.value.status)),
  )
  const migrateCommand = computed(() => {
    const trimmed = mirror.value.trim()
    return trimmed ? `wasmline-ui update --user --mirror ${trimmed}` : 'wasmline-ui update --user'
  })

  function stopPolling() {
    if (pollTimer !== undefined && typeof window !== 'undefined') {
      window.clearInterval(pollTimer)
      pollTimer = undefined
    }
  }

  function stopProgressPolling() {
    if (progressTimer !== undefined && typeof window !== 'undefined') {
      window.clearInterval(progressTimer)
      progressTimer = undefined
    }
  }

  function startPolling() {
    stopPolling()
    if (!autoCheckEnabled.value || typeof window === 'undefined') return
    const intervalMs = Math.max(15_000, checkIntervalSeconds.value * 1000)
    pollTimer = window.setInterval(() => {
      if (typeof document !== 'undefined' && document.visibilityState === 'hidden') return
      if (checking.value || applying.value || restarting.value || isDownloading.value) return
      void checkUpdates({ silent: true })
    }, intervalMs)
  }

  function handleVisibilityChange() {
    if (!autoCheckEnabled.value || typeof document === 'undefined' || document.visibilityState !== 'visible') return
    if (checking.value || applying.value || restarting.value || isDownloading.value) return
    const staleMs = Math.max(15_000, checkIntervalSeconds.value * 1000)
    if (!lastCheckedAt.value || Date.now() - lastCheckedAt.value >= staleMs) {
      void checkUpdates({ silent: true })
    }
  }

  function setAutoCheckEnabled(enabled: boolean) {
    autoCheckEnabled.value = enabled
    writeStored(STORAGE_KEYS.autoCheckUpdates, enabled ? '1' : '0')
    if (enabled) {
      startPolling()
    } else {
      stopPolling()
      info.value = null
      dialogOpen.value = false
    }
  }

  function setCheckIntervalSeconds(seconds: number) {
    const clamped = Math.max(15, Math.min(86400, Math.round(seconds)))
    checkIntervalSeconds.value = clamped
    writeStored(STORAGE_KEYS.updateCheckInterval, String(clamped))
    if (autoCheckEnabled.value) {
      startPolling()
    }
  }

  function setMirror(value: string) {
    mirror.value = value
    writeStored(STORAGE_KEYS.updateMirror, value.trim() || null)
  }

  async function loadHistory(force = false) {
    if (historyLoading.value) return
    if (history.value.length && !force) return
    historyLoading.value = true
    try {
      const res = await api.changelog()
      history.value = res.releases || []
    } catch {
      // Non-fatal if history endpoint is unavailable in tests.
    } finally {
      historyLoading.value = false
    }
  }

  function openDialog() {
    dialogTab.value = info.value ? 'latest' : 'history'
    dialogOpen.value = true
    void loadHistory()
  }

  function openHistory() {
    dialogTab.value = 'history'
    dialogOpen.value = true
    void loadHistory()
  }

  function closeDialog() {
    // Allow closing the dialog anytime so downloads continue cleanly in the background.
    dialogOpen.value = false
  }

  function minimizeToBackground() {
    dialogOpen.value = false
    const toast = useToastStore()
    toast.show(t('更新已转入后台下载，可在右上角「下载管理」查看实时进度。', 'Update moved to background; monitor progress in Downloads at the top-right.'))
  }

  async function refreshAppVersion() {
    try {
      const health = await api.health()
      if (health?.version) appVersion.value = health.version
    } catch {
      // Keep bundled __APP_VERSION__ when health probe is unavailable (e.g. unit tests).
    }
  }

  async function checkUpdates(options?: { silent?: boolean }) {
    if (checking.value) return null
    const silent = options?.silent ?? false
    const toast = useToastStore()
    checking.value = true
    if (!silent) error.value = ''
    const trimmedMirror = mirror.value.trim()
    writeStored(STORAGE_KEYS.updateMirror, trimmedMirror || null)

    try {
      const result = await api.update.check(trimmedMirror || undefined, !silent)
      info.value = result
      lastCheckedAt.value = Date.now()
      if (result.currentVersion) appVersion.value = result.currentVersion
      if (!silent) {
        if (result.updateAvailable) {
          toast.show(t(`发现新版本 v${result.latestVersion}`, `Update available: v${result.latestVersion}`))
          dialogOpen.value = true
        } else {
          toast.show(t(`当前已是最新版本 v${result.currentVersion}`, `Already up to date (v${result.currentVersion})`))
        }
      }
      return result
    } catch (cause) {
      if (!silent) error.value = errorMessage(cause)
      return null
    } finally {
      checking.value = false
    }
  }

  async function waitForRestartedVersion(expectedVersion: string) {
    if (restarting.value) return
    const toast = useToastStore()
    restarting.value = true
    const deadline = Date.now() + 45_000
    while (Date.now() < deadline) {
      await new Promise((resolve) => window.setTimeout(resolve, 800))
      try {
        const health = await api.health()
        if (!expectedVersion || health.version === expectedVersion) {
          toast.show(t(`已重启至 v${health.version}，正在刷新界面…`, `Restarted to v${health.version}, reloading…`))
          window.setTimeout(() => window.location.reload(), 400)
          return
        }
      } catch {
        // Server is restarting; keep polling until it binds again.
      }
    }
    restarting.value = false
    toast.show(t('等待服务重启超时，请手动刷新页面。', 'Timed out waiting for restart; please reload manually.'))
  }

  async function pollProgressOnce() {
    try {
      const next = await api.update.progress()
      task.value = next
      if (next.status === 'restarting') {
        stopProgressPolling()
        applying.value = false
        const targetVer = next.version || info.value?.latestVersion || ''
        void waitForRestartedVersion(targetVer)
      } else if (next.status === 'completed') {
        stopProgressPolling()
        applying.value = false
        useToastStore().show(next.message || t('更新已完成', 'Update completed'))
      } else if (next.status === 'cancelled') {
        stopProgressPolling()
        applying.value = false
        cancelling.value = false
      } else if (next.status === 'failed') {
        stopProgressPolling()
        applying.value = false
        error.value = next.error || next.message || t('更新下载失败', 'Update download failed')
      }
    } catch {
      // If server just shut down to restart while installing, transition into restart polling.
      if (task.value && (task.value.status === 'installing' || task.value.status === 'restarting')) {
        stopProgressPolling()
        applying.value = false
        void waitForRestartedVersion(task.value.version || info.value?.latestVersion || '')
      }
    }
  }

  function startProgressPolling() {
    stopProgressPolling()
    if (typeof window === 'undefined') return
    progressTimer = window.setInterval(() => {
      void pollProgressOnce()
    }, 350)
  }

  async function applyUpdate() {
    if (applying.value || restarting.value || isDownloading.value) return false
    const toast = useToastStore()
    applying.value = true
    error.value = ''
    const trimmedMirror = mirror.value.trim()
    const installToUser = Boolean(info.value && !info.value.canSelfReplace)
    writeStored(STORAGE_KEYS.updateMirror, trimmedMirror || null)

    try {
      const res = await api.update.start({
        mirror: trimmedMirror || undefined,
        installToUser,
      })
      task.value = res.task
      startProgressPolling()
      toast.show(t('已开始下载更新，可随时取消或放到后台运行。', 'Update download started; you can cancel or minimize it anytime.'))
      return true
    } catch (cause) {
      applying.value = false
      error.value = errorMessage(cause)
      return false
    }
  }

  async function cancelUpdate() {
    if (cancelling.value || !canCancelDownload.value) return
    cancelling.value = true
    try {
      const res = await api.update.cancel()
      task.value = res.task
      stopProgressPolling()
      applying.value = false
      useToastStore().show(t('已取消更新下载', 'Update download cancelled'))
    } catch (cause) {
      error.value = errorMessage(cause)
    } finally {
      cancelling.value = false
    }
  }

  async function init() {
    if (initialized) return
    initialized = true
    await refreshAppVersion()
    if (typeof document !== 'undefined' && !visibilityBound) {
      visibilityBound = true
      document.addEventListener('visibilitychange', handleVisibilityChange)
    }
    // Reattach if an update download is already in progress on the server.
    try {
      const currentTask = await api.update.progress()
      if (currentTask && currentTask.status !== 'idle') {
        task.value = currentTask
        if (['starting', 'downloading', 'verifying', 'installing'].includes(currentTask.status)) {
          applying.value = true
          startProgressPolling()
        }
      }
    } catch { /* ignore */ }
    if (autoCheckEnabled.value) {
      void checkUpdates({ silent: true })
      startPolling()
    }
  }

  return {
    autoCheckEnabled,
    checkIntervalSeconds,
    mirror,
    appVersion,
    info,
    task,
    history,
    historyLoading,
    dialogTab,
    checking,
    applying,
    restarting,
    cancelling,
    error,
    dialogOpen,
    lastCheckedAt,
    hasUpdate,
    canOnlineUpdate,
    needsUserMigration,
    isDownloading,
    canCancelDownload,
    migrateCommand,
    setAutoCheckEnabled,
    setCheckIntervalSeconds,
    setMirror,
    loadHistory,
    openDialog,
    openHistory,
    closeDialog,
    minimizeToBackground,
    checkUpdates,
    applyUpdate,
    cancelUpdate,
    init,
    stopPolling,
    stopProgressPolling,
  }
})
