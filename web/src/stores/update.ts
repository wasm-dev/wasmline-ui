import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { api } from '../api/services'
import { errorMessage } from '../api/client'
import type { UpdateCheckResult } from '../api/types'
import { useToastStore } from './toast'
import { readStored, STORAGE_KEYS, writeStored } from '../utils/storage'
import { t } from '../i18n'

export const useUpdateStore = defineStore('update', () => {
  const autoCheckEnabled = ref(readStored(STORAGE_KEYS.autoCheckUpdates, '0') === '1')
  const mirror = ref(readStored(STORAGE_KEYS.updateMirror, ''))
  const appVersion = ref(typeof __APP_VERSION__ !== 'undefined' ? __APP_VERSION__ : '0.1.6')
  const info = ref<UpdateCheckResult | null>(null)
  const checking = ref(false)
  const applying = ref(false)
  const restarting = ref(false)
  const error = ref('')
  const dialogOpen = ref(false)
  let initialized = false

  const hasUpdate = computed(() => Boolean(info.value?.updateAvailable))
  const migrateCommand = computed(() => {
    const trimmed = mirror.value.trim()
    return trimmed ? `wasmline-ui update --user --mirror ${trimmed}` : 'wasmline-ui update --user'
  })

  function setAutoCheckEnabled(enabled: boolean) {
    autoCheckEnabled.value = enabled
    writeStored(STORAGE_KEYS.autoCheckUpdates, enabled ? '1' : '0')
    if (!enabled) {
      info.value = null
      dialogOpen.value = false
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
      await new Promise((resolve) => window.setTimeout(resolve, 900))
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
    writeStored(STORAGE_KEYS.updateMirror, trimmedMirror || null)

    try {
      const result = await api.update.apply({ mirror: trimmedMirror || undefined })
      if (!result.updated) {
        toast.show(result.message)
        return false
      }
      toast.show(t(`已下载并安装 v${result.newVersion}，正在重启服务…`, `Installed v${result.newVersion}, restarting server…`))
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
    // Self-update checking is opt-in and OFF by default; only check silently when user enabled it.
    if (autoCheckEnabled.value) {
      void checkUpdates({ silent: true })
    }
  }

  return {
    autoCheckEnabled,
    mirror,
    appVersion,
    info,
    checking,
    applying,
    restarting,
    error,
    dialogOpen,
    hasUpdate,
    migrateCommand,
    setAutoCheckEnabled,
    setMirror,
    openDialog,
    closeDialog,
    checkUpdates,
    applyUpdate,
    init,
  }
})
