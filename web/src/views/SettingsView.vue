<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { WlBadge, WlButton, WlEmptyState, WlErrorState, WlIcon, WlInput, WlPageHeader, WlPasswordInput, WlSkeleton, WlSwitch, WlVerticalTabs } from '../components/ui'
import { api } from '../api/services'
import { joinErrorMessages } from '../api/client'
import { useAsyncTask } from '../composables/useAsyncTask'
import { PRESETS, schemeFor, useThemeStore } from '../stores/theme'
import { useToastStore } from '../stores/toast'
import { splitValues } from '../utils/build'
import { formatBytes } from '../utils/format'
import { readStored, STORAGE_KEYS, writeStored } from '../utils/storage'
import { readUiPreferences } from '../utils/preferences'
import { locale, t } from '../i18n'

const theme = useThemeStore()
const toast = useToastStore()
const activeTab = ref('appearance')
const settingsTask = useAsyncTask((signal) => api.settings.get(signal))
const statusTask = useAsyncTask((signal) => api.status(signal))
const saving = useAsyncTask((signal, preferences: { defaultGenerations: string; defaultTargets: string[]; autoDownload: boolean }) => api.settings.save(preferences, signal))
const settings = settingsTask.data
const status = statusTask.data
const loading = computed(() => settingsTask.pending.value || statusTask.pending.value)
const savingUi = saving.pending
const error = computed(() => joinErrorMessages(settingsTask.error.value, statusTask.error.value, saving.error.value))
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
      <template v-if="settings"><section class="wl-card wl-card-spaced"><h2 class="wl-section-title">{{ t('运行中的服务', 'Running service') }}</h2><dl class="wl-kv"><dt>{{ t('版本', 'Version') }}</dt><dd>{{ settings.service.version }}</dd><dt>Build host</dt><dd>{{ settings.service.buildHost }}</dd><dt>{{ t('离线模式', 'Offline mode') }}</dt><dd>{{ settings.service.offline ? t('禁止远程下载', 'Remote downloads disabled') : t('在线', 'Online') }}</dd><dt>{{ t('API 认证', 'API auth') }}</dt><dd>{{ settings.service.authEnabled ? t('开启', 'On') : t('关闭', 'Off') }}</dd><dt>{{ t('签名密钥', 'Signing key') }}</dt><dd>{{ settings.service.signingConfigured ? t('已配置，仅服务端持有', 'Configured, server-side only') : t('未配置', 'Not configured') }}</dd><dt>{{ t('可信公钥', 'Trusted keys') }}</dt><dd>{{ settings.service.trustedKeyCount }}</dd><dt>Wasmline</dt><dd>{{ status?.catalog.currentWasmlineVersion || '—' }}</dd></dl></section><section class="wl-card wl-card-spaced"><h2 class="wl-section-title">{{ t('路径与缓存', 'Paths & cache') }}</h2><dl class="wl-kv"><dt>Wasmline home</dt><dd>{{ settings.paths.wasmlineHome }}</dd><dt>Data</dt><dd>{{ settings.paths.dataDir }}</dd><dt>Compiler cache</dt><dd>{{ settings.paths.cacheDir }}</dd><dt>Artifacts</dt><dd>{{ settings.paths.artifactsDir }}</dd><dt>Packages</dt><dd>{{ settings.paths.packagesDir }}</dd><dt>{{ t('编译器缓存大小', 'Compiler cache size') }}</dt><dd>{{ status ? formatBytes(status.compilers.cacheBytes) : '—' }}</dd><dt>{{ t('产物磁盘占用', 'Artifact disk usage') }}</dt><dd>{{ status ? formatBytes(status.artifacts.bytesOnDisk) : '—' }}</dd></dl></section></template>
      <WlEmptyState v-else-if="!loading" compact icon="settings" :title="t('没有读取到服务信息', 'No service information loaded')" :description="t('检查服务是否在线以及 API token，然后刷新。', 'Check whether the service is online and the API token, then refresh.')" />
    </template>
  </WlVerticalTabs>
</template>
