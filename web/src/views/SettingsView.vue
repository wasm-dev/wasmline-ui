<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { WlBadge, WlButton, WlEmptyState, WlErrorState, WlIcon, WlInput, WlPageHeader, WlPasswordInput, WlSkeleton, WlSwitch, WlVerticalTabs } from '../components/ui'
import { api } from '../api/services'
import { joinErrorMessages } from '../api/client'
import { useAsyncTask } from '../composables/useAsyncTask'
import { useClipboard } from '../composables/useClipboard'
import { PRESETS, schemeFor, useThemeStore } from '../stores/theme'
import { useToastStore } from '../stores/toast'
import { splitValues } from '../utils/build'
import { formatBytes, formatTime } from '../utils/format'
import { readStored, STORAGE_KEYS, writeStored } from '../utils/storage'
import { readUiPreferences } from '../utils/preferences'
import { locale, t } from '../i18n'

const theme = useThemeStore()
const toast = useToastStore()
const copy = useClipboard()
const activeTab = ref('appearance')
const settingsTask = useAsyncTask((signal) => api.settings.get(signal))
const statusTask = useAsyncTask((signal) => api.status(signal))
const saving = useAsyncTask((signal, preferences: { defaultGenerations: string; defaultTargets: string[]; autoDownload: boolean }) => api.settings.save(preferences, signal))
const updateCheckTask = useAsyncTask((signal, mirror?: string) => api.update.check(mirror, signal))
const updateApplyTask = useAsyncTask((signal, payload: { mirror?: string; force?: boolean }) => api.update.apply(payload, signal))
const settings = settingsTask.data
const status = statusTask.data
const updateInfo = updateCheckTask.data
const loading = computed(() => settingsTask.pending.value || statusTask.pending.value)
const savingUi = saving.pending
const checkingUpdate = updateCheckTask.pending
const applyingUpdate = updateApplyTask.pending
const restartingAfterUpdate = ref(false)
const updateMirror = ref(readStored(STORAGE_KEYS.updateMirror))
const error = computed(() => joinErrorMessages(settingsTask.error.value, statusTask.error.value, saving.error.value, updateCheckTask.error.value, updateApplyTask.error.value))
const token = ref(readStored(STORAGE_KEYS.token))
const defaultGenerations = ref('current')
const defaultTargets = ref('pulley64, x86_64-linux')
const autoDownload = ref(true)
const dirty = ref(false)
const customColors = ref(theme.customSeeds.map((value) => `#${value.toString(16).padStart(6, '0').toUpperCase()}`))
const customError = ref('')
let applying = false
const tabItems = computed(() => [
  { id: 'appearance', label: t('外观', 'Appearance'), icon: 'sun' }, { id: 'auth', label: t('API 认证', 'API auth'), icon: 'shield' },
  { id: 'defaults', label: t('构建预设', 'Build presets'), icon: 'build' }, { id: 'service', label: t('服务信息', 'Service info'), icon: 'server' },
])
const appearanceSummary = computed(() => {
  const meta = theme.paletteMeta(theme.palette)
  return `${locale.value === 'en' ? meta.en : meta.zh} · ${theme.tone === 'dark' ? t('夜间', 'Dark') : t('日间', 'Light')}`
})
watch([defaultGenerations, defaultTargets, autoDownload], () => { if (!applying) dirty.value = true }, { flush: 'sync' })
async function load() {
  const [result] = await Promise.all([settingsTask.run(), statusTask.run()])
  if (!result.ok || dirty.value) return
  applying = true
  const preferences = readUiPreferences(result.value.ui)
  if (preferences?.defaultGenerations) defaultGenerations.value = splitValues(preferences.defaultGenerations).join(', ')
  if (preferences?.defaultTargets) defaultTargets.value = splitValues(preferences.defaultTargets).join(', ')
  if (typeof preferences?.autoDownload === 'boolean') autoDownload.value = preferences.autoDownload
  applying = false
}
function saveToken() {
  const value = token.value.trim()
  if (!writeStored(STORAGE_KEYS.token, value || null)) { toast.show(t('浏览器禁止本地存储，token 未保存', 'Browser storage is unavailable; token was not saved')); return }
  token.value = value
  toast.show(value ? t('API token 已保存到当前浏览器', 'API token saved to this browser') : t('API token 已清除', 'API token cleared'))
  void load()
}
function clearToken() { token.value = ''; saveToken() }
async function saveUi() {
  if (savingUi.value) return
  const result = await saving.run({ defaultGenerations: defaultGenerations.value.trim() || 'current', defaultTargets: splitValues(defaultTargets.value), autoDownload: autoDownload.value })
  if (result.ok) { dirty.value = false; toast.show(t('构建预设已保存到服务端', 'Build presets saved to the server')); await load() }
}
function pickPalette(id: string, event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  theme.setAppearance(id, theme.tone, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}
function applyCustom() {
  customError.value = ''
  if (!theme.setCustomSeeds(customColors.value)) { customError.value = t('三个色值都必须是 #RRGGBB 格式', 'All three colors must use #RRGGBB format'); return }
  toast.show(t('自定义配色已应用到当前界面', 'Custom colors applied to the current interface'))
}
async function checkUpdates() {
  const mirror = updateMirror.value.trim()
  writeStored(STORAGE_KEYS.updateMirror, mirror || null)
  const result = await updateCheckTask.run(mirror || undefined)
  if (result.ok) {
    toast.show(result.value.updateAvailable
      ? t(`发现新版本 v${result.value.latestVersion}`, `Update available: v${result.value.latestVersion}`)
      : t(`当前已是最新版本 v${result.value.currentVersion}`, `Already up to date (v${result.value.currentVersion})`))
  }
}
async function waitForRestartedVersion(expectedVersion: string) {
  restartingAfterUpdate.value = true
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
  restartingAfterUpdate.value = false
  toast.show(t('等待服务重启超时，请手动刷新页面。', 'Timed out waiting for restart; please reload manually.'))
}
async function applyUpdate() {
  if (applyingUpdate.value || restartingAfterUpdate.value) return
  const mirror = updateMirror.value.trim()
  writeStored(STORAGE_KEYS.updateMirror, mirror || null)
  const result = await updateApplyTask.run({ mirror: mirror || undefined })
  if (!result.ok) return
  if (!result.value.updated) {
    toast.show(result.value.message)
    return
  }
  toast.show(t(`已下载并安装 v${result.value.newVersion}，正在重启服务…`, `Installed v${result.value.newVersion}, restarting server…`))
  if (result.value.restarting) {
    void waitForRestartedVersion(result.value.newVersion)
  }
}
const migrateCommand = computed(() => {
  const mirror = updateMirror.value.trim()
  return mirror ? `wasmline-ui update --user --mirror ${mirror}` : 'wasmline-ui update --user'
})
onMounted(load)
</script>

<template>
  <WlPageHeader eyebrow="Settings" :title="t('设置', 'Settings')" :description="t('调整界面外观与 API 认证，保存新建构建的预设，读取当前服务端配置。', 'Adjust appearance and API authentication, save presets for new builds, and read the current server configuration.')"><template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">{{ t('刷新服务信息', 'Refresh service info') }}</WlButton></template></WlPageHeader>
  <WlErrorState v-if="error" :title="t('设置请求失败', 'Settings request failed')" :message="error" @retry="load" />
  <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-settings-tabs-collapsed" :aria-label="t('设置类别', 'Settings categories')">
    <section v-if="activeTab === 'appearance'" class="wl-card wl-card-spaced">
      <div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('外观与主题', 'Appearance & theme') }}</h2><span class="wl-section-sub">{{ appearanceSummary }}</span></div><WlButton variant="tonal" size="sm" :icon="theme.tone === 'dark' ? 'sun' : 'moon'" @click="theme.toggleTone()">{{ t('切换明暗', 'Toggle theme') }}</WlButton></div>
      <div class="wl-palette-grid" role="group" :aria-label="t('主题配色', 'Color theme')"><button v-for="preset in PRESETS" :key="preset.id" type="button" class="wl-palette-card" :class="{ 'is-selected': theme.palette === preset.id }" :aria-pressed="theme.palette === preset.id"
        :style="{ background: schemeFor(preset.id, theme.tone === 'dark').surface, color: schemeFor(preset.id, theme.tone === 'dark').onSurface, borderColor: theme.palette === preset.id ? schemeFor(preset.id, theme.tone === 'dark').primary : undefined }" @click="pickPalette(preset.id, $event)"><div class="wl-palette-card-top"><span class="wl-palette-card-dots" aria-hidden="true"><span class="wl-palette-card-dot" :style="{ background: schemeFor(preset.id, theme.tone === 'dark').primary }"></span><span class="wl-palette-card-dot" :style="{ background: schemeFor(preset.id, theme.tone === 'dark').tertiary }"></span><span class="wl-palette-card-dot" :style="{ background: schemeFor(preset.id, theme.tone === 'dark').secondary }"></span></span><span class="wl-palette-card-check" aria-hidden="true"><WlIcon v-if="theme.palette === preset.id" name="check" :size="12" /></span></div><span class="wl-palette-card-name">{{ locale === 'en' ? preset.en : `${preset.zh} · ${preset.en}` }}</span></button></div>
      <div class="wl-form-section"><h3 class="wl-form-section-title">{{ t('自定义配色', 'Custom colors') }}</h3><div class="wl-grid-3"><div v-for="(_, index) in customColors" :key="index" class="wl-field"><label class="wl-field-label">{{ [t('主色', 'Primary'), t('辅助色', 'Secondary'), t('第三色', 'Tertiary')][index] }}</label><WlInput :model-value="customColors[index]" :aria-label="[t('自定义主色', 'Custom primary'), t('自定义辅助色', 'Custom secondary'), t('自定义第三色', 'Custom tertiary')][index]" placeholder="#006A6B" @update:model-value="customColors[index] = String($event)" /></div></div><p v-if="customError" class="wl-field-error" role="alert">{{ customError }}</p><div><WlButton variant="tonal" icon="check" @click="applyCustom">{{ t('应用自定义配色', 'Apply custom colors') }}</WlButton></div></div>
      <p class="wl-info-box">{{ t('保留寒蝉半圆体、圆角和当前配色。开启系统“减少动画”时不播放主题切换动画。', 'Keeps ChillRound, rounded corners, and the current palette. Theme transitions are skipped when the system Reduce Motion setting is on.') }}</p>
    </section>
    <section v-else-if="activeTab === 'auth'" class="wl-card wl-card-spaced"><div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('API 认证', 'API authentication') }}</h2><span class="wl-section-sub">{{ t('配置 token 后，health 之外的所有 API 都要求认证。', 'Once a token is configured, every API except health requires authentication.') }}</span></div><WlBadge :variant="status?.authEnabled ? 'info' : 'neutral'">{{ status ? status.authEnabled ? t('已启用', 'Enabled') : t('未启用', 'Disabled') : t('状态未知', 'Unknown') }}</WlBadge></div><div class="wl-field"><label class="wl-field-label">WASMLINE_UI_TOKEN</label><WlPasswordInput v-model="token" aria-label="API token" :placeholder="t('输入当前服务端配置的 token', 'Enter the token configured on the server')" autocomplete="off" @enter="saveToken" /><span class="wl-field-hint">{{ t('只保存到当前浏览器 localStorage，API 请求通过 Authorization: Bearer 携带。不保存签名私钥或 GitHub token。', 'Stored only in this browser’s localStorage and sent with API requests as Authorization: Bearer. Signing private keys and GitHub tokens are never stored.') }}</span></div><div class="wl-form-actions"><WlButton variant="text" :disabled="!token" @click="clearToken">{{ t('清除 token', 'Clear token') }}</WlButton><WlButton variant="primary" icon="check" @click="saveToken">{{ t('保存 token', 'Save token') }}</WlButton></div></section>
    <section v-else-if="activeTab === 'defaults'" class="wl-card wl-card-spaced"><div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('新建构建预设', 'New build presets') }}</h2><span class="wl-section-sub">{{ t('只影响之后打开的构建表单，不更改已经提交的任务。', 'Only affects build forms opened later; submitted jobs are not changed.') }}</span></div><WlBadge v-if="dirty" variant="warning">{{ t('未保存', 'Unsaved') }}</WlBadge></div><div class="wl-form-grid"><div class="wl-field"><label class="wl-field-label">{{ t('默认 generations', 'Default generations') }}</label><WlInput v-model="defaultGenerations" :aria-label="t('默认 generations', 'Default generations')" placeholder="current" :disabled="savingUi" /></div><div class="wl-field"><label class="wl-field-label">{{ t('默认 targets', 'Default targets') }}</label><WlInput v-model="defaultTargets" :aria-label="t('默认 targets', 'Default targets')" placeholder="pulley64, x86_64-linux" :disabled="savingUi" /></div><div class="wl-field wl-span-2"><WlSwitch v-model="autoDownload" :label="t('自动下载缺失编译器', 'Auto-download missing compilers')" :description="t('服务端离线时仍禁止下载。', 'Downloads remain disabled when the server is offline.')" :disabled="savingUi" /></div></div><p class="wl-info-box">{{ t('预设保存在服务端 SQLite 的 ui 设置中，不修改监听地址、密钥、离线模式或运行时配置。刷新不会覆盖未保存的输入。', 'Presets are stored in the ui setting in server SQLite and do not change listen address, keys, offline mode, or runtime configuration. Refreshing never overwrites unsaved input.') }}</p><div class="wl-form-actions"><p>{{ t('构建中心会读取这些预设。', 'Build Center reads these presets.') }}</p><WlButton variant="primary" icon="check" :loading="savingUi" @click="saveUi">{{ t('保存构建预设', 'Save build presets') }}</WlButton></div></section>
    <template v-else>
      <WlSkeleton v-if="loading && !settings" variant="card" :count="5" />
      <template v-if="settings">
        <section class="wl-card wl-card-spaced">
          <div class="wl-section-head">
            <div class="wl-section-head-main">
              <h2 class="wl-section-title">{{ t('软件更新（自更新）', 'Software update (self-update)') }}</h2>
              <span class="wl-section-sub">{{ t('直接从 GitHub Release 下载并原子替换当前二进制，无需通过 yay / 包管理器更新。', 'Downloads and atomically replaces the current binary from GitHub Releases without needing yay or a system package manager.') }}</span>
            </div>
            <WlBadge v-if="updateInfo" :variant="updateInfo.updateAvailable ? 'primary' : 'success'" dot>
              {{ updateInfo.updateAvailable ? t(`可更新至 v${updateInfo.latestVersion}`, `Update to v${updateInfo.latestVersion}`) : t('已是最新', 'Up to date') }}
            </WlBadge>
          </div>
          <div class="wl-field">
            <label class="wl-field-label">{{ t('GitHub 下载镜像前缀（可选）', 'GitHub download mirror prefix (optional)') }}</label>
            <WlInput v-model="updateMirror" :aria-label="t('GitHub 下载镜像前缀', 'GitHub download mirror prefix')" placeholder="https://ghfast.top/" clearable :disabled="checkingUpdate || applyingUpdate || restartingAfterUpdate" />
            <span class="wl-field-hint">{{ t('留空直连 GitHub；填写后会拼接在下载链接前，下载后仍按 Release 提供的 SHA-256 校验。', 'Leave blank to download directly from GitHub; when set, prepended to download URLs while still verifying SHA-256 checksums.') }}</span>
          </div>
          <dl v-if="updateInfo" class="wl-kv">
            <dt>{{ t('当前 / 最新版本', 'Current / Latest') }}</dt><dd>v{{ updateInfo.currentVersion }} → v{{ updateInfo.latestVersion }}</dd>
            <dt>{{ t('安装路径', 'Install path') }}</dt><dd class="wl-mono">{{ updateInfo.installPath }}</dd>
            <dt>{{ t('目标平台资产', 'Release asset') }}</dt><dd class="wl-mono">{{ updateInfo.assetName }}<template v-if="updateInfo.assetSize"> · {{ formatBytes(updateInfo.assetSize) }}</template></dd>
            <dt v-if="updateInfo.publishedAt">{{ t('发布时间', 'Published') }}</dt><dd v-if="updateInfo.publishedAt">{{ formatTime(updateInfo.publishedAt) }}</dd>
          </dl>
          <div v-if="updateInfo && !updateInfo.canSelfReplace" class="wl-info-box">
            {{ t(`当前二进制位于系统目录（${updateInfo.installPath}），普通用户无写权限。在终端执行一次以下命令迁移到用户目录（${updateInfo.suggestedUserPath || '~/.local/bin/wasmline-ui'}），之后即可在终端或网页一键自更新：`, `Current binary lives in a system directory (${updateInfo.installPath}) and is not user-writable. Run the command below once to install into your user bin (${updateInfo.suggestedUserPath || '~/.local/bin/wasmline-ui'}) for one-click CLI and Web self-updates:`) }}
            <div class="wl-row" style="margin-top: 8px;">
              <code class="wl-mono">{{ migrateCommand }}</code>
              <WlButton variant="outlined" size="sm" icon="copy" @click="copy(migrateCommand, t('迁移命令', 'Migration command'))">{{ t('复制命令', 'Copy command') }}</WlButton>
            </div>
          </div>
          <div class="wl-form-actions">
            <div class="wl-btn-row">
              <WlButton v-if="updateInfo?.releaseUrl" variant="text" icon="external" :href="updateInfo.releaseUrl" target="_blank">{{ t('查看 Release 说明', 'View release notes') }}</WlButton>
            </div>
            <div class="wl-btn-row">
              <WlButton variant="outlined" icon="refresh" :loading="checkingUpdate" :disabled="settings.service.offline || applyingUpdate || restartingAfterUpdate" @click="checkUpdates">{{ t('检查更新', 'Check for updates') }}</WlButton>
              <WlButton v-if="updateInfo?.updateAvailable && updateInfo.canSelfReplace" variant="primary" icon="download" :loading="applyingUpdate || restartingAfterUpdate" @click="applyUpdate">{{ restartingAfterUpdate ? t('正在重启服务…', 'Restarting…') : t(`立即更新到 v${updateInfo.latestVersion}`, `Update to v${updateInfo.latestVersion}`) }}</WlButton>
            </div>
          </div>
        </section>
        <section class="wl-card wl-card-spaced"><h2 class="wl-section-title">{{ t('运行中的服务', 'Running service') }}</h2><dl class="wl-kv"><dt>{{ t('版本', 'Version') }}</dt><dd>{{ settings.service.version }}</dd><dt>Build host</dt><dd>{{ settings.service.buildHost }}</dd><dt>{{ t('离线模式', 'Offline mode') }}</dt><dd>{{ settings.service.offline ? t('禁止远程下载', 'Remote downloads disabled') : t('在线', 'Online') }}</dd><dt>{{ t('API 认证', 'API auth') }}</dt><dd>{{ settings.service.authEnabled ? t('开启', 'On') : t('关闭', 'Off') }}</dd><dt>{{ t('签名密钥', 'Signing key') }}</dt><dd>{{ settings.service.signingConfigured ? t('已配置，仅服务端持有', 'Configured, server-side only') : t('未配置', 'Not configured') }}</dd><dt>{{ t('可信公钥', 'Trusted keys') }}</dt><dd>{{ settings.service.trustedKeyCount }}</dd><dt>Wasmline</dt><dd>{{ status?.catalog.currentWasmlineVersion || '—' }}</dd></dl></section>
        <section class="wl-card wl-card-spaced"><h2 class="wl-section-title">{{ t('路径与缓存', 'Paths & cache') }}</h2><dl class="wl-kv"><dt>Wasmline home</dt><dd>{{ settings.paths.wasmlineHome }}</dd><dt>Data</dt><dd>{{ settings.paths.dataDir }}</dd><dt>Compiler cache</dt><dd>{{ settings.paths.cacheDir }}</dd><dt>Artifacts</dt><dd>{{ settings.paths.artifactsDir }}</dd><dt>Packages</dt><dd>{{ settings.paths.packagesDir }}</dd><dt>{{ t('编译器缓存大小', 'Compiler cache size') }}</dt><dd>{{ status ? formatBytes(status.compilers.cacheBytes) : '—' }}</dd><dt>{{ t('产物磁盘占用', 'Artifact disk usage') }}</dt><dd>{{ status ? formatBytes(status.artifacts.bytesOnDisk) : '—' }}</dd></dl></section>
      </template>
      <WlEmptyState v-else-if="!loading" compact icon="settings" :title="t('没有读取到服务信息', 'No service information loaded')" :description="t('检查服务是否在线以及 API token，然后刷新。', 'Check whether the service is online and the API token, then refresh.')" />
    </template>
  </WlVerticalTabs>
</template>
