import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { api } from '../api/services'
import { errorMessage } from '../api/client'
import type { UpdateCheckResult } from '../api/types'
import { useToastStore } from './toast'
import { readStored, STORAGE_KEYS, writeStored } from '../utils/storage'
import { t } from '../i18n'

export const UPDATE_CHECK_INTERVAL_OPTIONS = [30, 60, 300, 900, 1800, 3600] as const
export const DEFAULT_UPDATE_CHECK_INTERVAL_SECONDS = 60

function loadIntervalSeconds(): number {
  const raw = Number(readStored(STORAGE_KEYS.updateCheckInterval, String(DEFAULT_UPDATE_CHECK_INTERVAL_SECONDS)))
  if (!Number.isFinite(raw) || raw < 15 || raw > 86400) return DEFAULT_UPDATE_CHECK_INTERVAL_SECONDS
  return Math.round(raw)
}

export const useUpdateStore = defineStore('update', () => {
  // Real-time update checking is ON by default (stored '0' explicitly disables it).
  const autoCheckEnabled = ref(readStored(STORAGE_KEYS.autoCheckUpdates, '1') !== '0')
  const checkIntervalSeconds = ref(loadIntervalSeconds())
  const mirror = ref(readStored(STORAGE_KEYS.updateMirror, ''))
  const appVersion = ref(typeof __APP_VERSION__ !== 'undefined' ? __APP_VERSION__ : '0.1.9')
  const info = ref<UpdateCheckResult | null>(null)
  const checking = ref(false)
  const applying = ref(false)
  const restarting = ref(false)
  const error = ref('')
  const dialogOpen = ref(false)
  const lastCheckedAt = ref<number | null>(null)

  let initialized = false
  let pollTimer: number | undefined
  let visibilityBound = false

  const hasUpdate = computed(() => Boolean(info.value?.updateAvailable))
  const canOnlineUpdate = computed(() =>
    Boolean(info.value?.updateAvailable && (info.value.canSelfReplace || info.value.suggestedUserPath)),
  )
  const needsUserMigration = computed(() =>
    Boolean(info.value && !info.value.canSelfReplace && info.value.suggestedUserPath),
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

  function startPolling() {
    stopPolling()
    if (!autoCheckEnabled.value || typeof window === 'undefined') return
    const intervalMs = Math.max(15_000, checkIntervalSeconds.value * 1000)
    pollTimer = window.setInterval(() => {
      if (typeof document !== 'undefined' && document.visibilityState === 'hidden') return
      if (checking.value || applying.value || restarting.value) return
      void checkUpdates({ silent: true })
    }, intervalMs)
  }

  function handleVisibilityChange() {
    if (!autoCheckEnabled.value || typeof document === 'undefined' || document.visibilityState !== 'visible') return
    if (checking.value || applying.value || restarting.value) return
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

  function openDialog() {
    if (info.value) dialogOpen.value = true
  }

  function closeDialog() {
    if (!applying.value && !restarting.value) dialogOpen.value = false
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
      const result = await api.update.check(trimmedMirror || undefined)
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
    const toast = useToastStore()
    restarting.value = true
    const deadline = Date.now() + 45_000
    while (Date.now() < deadline) {
      await new Promise((resolve) => window.setTimeout(resolve, 800))
      try {
        const health = await api.health()
        if (health.version === expectedVersion) {
          toast.show(t(`已重启至 v${expectedVersion}，正在刷新界面…`, `Restarted to v${expectedVersion}, reloading…`))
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

  async function applyUpdate() {
    if (applying.value || restarting.value) return false
    const toast = useToastStore()
    applying.value = true
    error.value = ''
    const trimmedMirror = mirror.value.trim()
    const installToUser = Boolean(info.value && !info.value.canSelfReplace)
    writeStored(STORAGE_KEYS.updateMirror, trimmedMirror || null)

    try {
      const result = await api.update.apply({
        mirror: trimmedMirror || undefined,
        installToUser,
      })
      if (!result.updated) {
        toast.show(result.message)
        return false
      }
      toast.show(
        installToUser
          ? t(`已安装 v${result.newVersion} 至 ${result.installPath}，正在重启服务…`, `Installed v${result.newVersion} to ${result.installPath}, restarting…`)
          : t(`已下载并安装 v${result.newVersion}，正在重启服务…`, `Installed v${result.newVersion}, restarting server…`),
      )
      if (result.restarting) {
        void waitForRestartedVersion(result.newVersion)
      }
      return true
    } catch (cause) {
      error.value = errorMessage(cause)
      return false
    } finally {
      applying.value = false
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
    checking,
    applying,
    restarting,
    error,
    dialogOpen,
    lastCheckedAt,
    hasUpdate,
    canOnlineUpdate,
    needsUserMigration,
    migrateCommand,
    setAutoCheckEnabled,
    setCheckIntervalSeconds,
    setMirror,
    openDialog,
    closeDialog,
    checkUpdates,
    applyUpdate,
    init,
    stopPolling,
  }
})
