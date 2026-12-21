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
const tabItems = [{ id: 'appearance', label: '外观', icon: 'sun' }, { id: 'auth', label: 'API 认证', icon: 'shield' }, { id: 'defaults', label: '构建预设', icon: 'build' }, { id: 'service', label: '服务信息', icon: 'server' }]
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
  if (!writeStored(STORAGE_KEYS.token, value || null)) { toast.show('浏览器禁止本地存储，token 未保存'); return }
  token.value = value
  toast.show(value ? 'API token 已保存到当前浏览器' : 'API token 已清除')
  void load()
}
function clearToken() { token.value = ''; saveToken() }
async function saveUi() {
  if (savingUi.value) return
  const result = await saving.run({ defaultGenerations: defaultGenerations.value.trim() || 'current', defaultTargets: splitValues(defaultTargets.value), autoDownload: autoDownload.value })
  if (result.ok) { dirty.value = false; toast.show('构建预设已保存到服务端'); await load() }
}
function pickPalette(id: string, event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  theme.setAppearance(id, theme.tone, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}
function applyCustom() {
  customError.value = ''
  if (!theme.setCustomSeeds(customColors.value)) { customError.value = '三个色值都必须是 #RRGGBB 格式'; return }
  toast.show('自定义配色已应用到当前界面')
}
onMounted(load)
</script>

<template>
  <WlPageHeader eyebrow="Settings" title="设置" description="调整界面外观与 API 认证，保存新建构建的预设，读取当前服务端配置。"><template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">刷新服务信息</WlButton></template></WlPageHeader>
  <WlErrorState v-if="error" title="设置请求失败" :message="error" @retry="load" />
  <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-settings-tabs-collapsed" aria-label="设置类别">
    <section v-if="activeTab === 'appearance'" class="wl-card wl-card-spaced">
      <div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">外观与主题</h2><span class="wl-section-sub">{{ theme.paletteMeta(theme.palette).zh }} · {{ theme.tone === 'dark' ? '夜间' : '日间' }}</span></div><WlButton variant="tonal" size="sm" :icon="theme.tone === 'dark' ? 'sun' : 'moon'" @click="theme.toggleTone()">切换明暗</WlButton></div>
      <div class="wl-palette-grid" role="group" aria-label="主题配色"><button v-for="preset in PRESETS" :key="preset.id" type="button" class="wl-palette-card" :class="{ 'is-selected': theme.palette === preset.id }" :aria-pressed="theme.palette === preset.id"
        :style="{ background: schemeFor(preset.id, theme.tone === 'dark').surface, color: schemeFor(preset.id, theme.tone === 'dark').onSurface, borderColor: theme.palette === preset.id ? schemeFor(preset.id, theme.tone === 'dark').primary : undefined }" @click="pickPalette(preset.id, $event)"><div class="wl-palette-card-top"><span class="wl-palette-card-dots" aria-hidden="true"><span class="wl-palette-card-dot" :style="{ background: schemeFor(preset.id, theme.tone === 'dark').primary }"></span><span class="wl-palette-card-dot" :style="{ background: schemeFor(preset.id, theme.tone === 'dark').tertiary }"></span><span class="wl-palette-card-dot" :style="{ background: schemeFor(preset.id, theme.tone === 'dark').secondary }"></span></span><span class="wl-palette-card-check" aria-hidden="true"><WlIcon v-if="theme.palette === preset.id" name="check" :size="12" /></span></div><span class="wl-palette-card-name">{{ preset.zh }} · {{ preset.en }}</span></button></div>
      <div class="wl-form-section"><h3 class="wl-form-section-title">自定义配色</h3><div class="wl-grid-3"><div v-for="(_, index) in customColors" :key="index" class="wl-field"><label class="wl-field-label">{{ ['主色', '辅助色', '第三色'][index] }}</label><WlInput :model-value="customColors[index]" :aria-label="['自定义主色', '自定义辅助色', '自定义第三色'][index]" placeholder="#006A6B" @update:model-value="customColors[index] = String($event)" /></div></div><p v-if="customError" class="wl-field-error" role="alert">{{ customError }}</p><div><WlButton variant="tonal" icon="check" @click="applyCustom">应用自定义配色</WlButton></div></div>
      <p class="wl-info-box">保留寒蝉半圆体、圆角和当前配色。开启系统“减少动画”时不播放主题切换动画。</p>
    </section>
    <section v-else-if="activeTab === 'auth'" class="wl-card wl-card-spaced"><div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">API 认证</h2><span class="wl-section-sub">配置 token 后，health 之外的所有 API 都要求认证。</span></div><WlBadge :variant="status?.authEnabled ? 'info' : 'neutral'">{{ status ? status.authEnabled ? '已启用' : '未启用' : '状态未知' }}</WlBadge></div><div class="wl-field"><label class="wl-field-label">WASMLINE_UI_TOKEN</label><WlPasswordInput v-model="token" aria-label="API token" placeholder="输入当前服务端配置的 token" autocomplete="off" @enter="saveToken" /><span class="wl-field-hint">只保存到当前浏览器 localStorage，API 请求通过 Authorization: Bearer 携带。不保存签名私钥或 GitHub token。</span></div><div class="wl-form-actions"><WlButton variant="text" :disabled="!token" @click="clearToken">清除 token</WlButton><WlButton variant="primary" icon="check" @click="saveToken">保存 token</WlButton></div></section>
    <section v-else-if="activeTab === 'defaults'" class="wl-card wl-card-spaced"><div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">新建构建预设</h2><span class="wl-section-sub">只影响之后打开的构建表单，不更改已经提交的任务。</span></div><WlBadge v-if="dirty" variant="warning">未保存</WlBadge></div><div class="wl-form-grid"><div class="wl-field"><label class="wl-field-label">默认 generations</label><WlInput v-model="defaultGenerations" aria-label="默认 generations" placeholder="current" :disabled="savingUi" /></div><div class="wl-field"><label class="wl-field-label">默认 targets</label><WlInput v-model="defaultTargets" aria-label="默认 targets" placeholder="pulley64, x86_64-linux" :disabled="savingUi" /></div><div class="wl-field wl-span-2"><WlSwitch v-model="autoDownload" label="自动下载缺失编译器" description="服务端离线时仍禁止下载。" :disabled="savingUi" /></div></div><p class="wl-info-box">预设保存在服务端 SQLite 的 ui 设置中，不修改监听地址、密钥、离线模式或运行时配置。刷新不会覆盖未保存的输入。</p><div class="wl-form-actions"><p>构建中心会读取这些预设。</p><WlButton variant="primary" icon="check" :loading="savingUi" @click="saveUi">保存构建预设</WlButton></div></section>
    <template v-else>
      <WlSkeleton v-if="loading && !settings" variant="card" :count="5" />
      <template v-if="settings"><section class="wl-card wl-card-spaced"><h2 class="wl-section-title">运行中的服务</h2><dl class="wl-kv"><dt>版本</dt><dd>{{ settings.service.version }}</dd><dt>Build host</dt><dd>{{ settings.service.buildHost }}</dd><dt>离线模式</dt><dd>{{ settings.service.offline ? '禁止远程下载' : '在线' }}</dd><dt>API 认证</dt><dd>{{ settings.service.authEnabled ? '开启' : '关闭' }}</dd><dt>签名密钥</dt><dd>{{ settings.service.signingConfigured ? '已配置，仅服务端持有' : '未配置' }}</dd><dt>可信公钥</dt><dd>{{ settings.service.trustedKeyCount }}</dd><dt>Wasmline</dt><dd>{{ status?.catalog.currentWasmlineVersion || '—' }}</dd></dl></section><section class="wl-card wl-card-spaced"><h2 class="wl-section-title">路径与缓存</h2><dl class="wl-kv"><dt>Wasmline home</dt><dd>{{ settings.paths.wasmlineHome }}</dd><dt>Data</dt><dd>{{ settings.paths.dataDir }}</dd><dt>Compiler cache</dt><dd>{{ settings.paths.cacheDir }}</dd><dt>Artifacts</dt><dd>{{ settings.paths.artifactsDir }}</dd><dt>Packages</dt><dd>{{ settings.paths.packagesDir }}</dd><dt>编译器缓存大小</dt><dd>{{ status ? formatBytes(status.compilers.cacheBytes) : '—' }}</dd><dt>产物磁盘占用</dt><dd>{{ status ? formatBytes(status.artifacts.bytesOnDisk) : '—' }}</dd></dl></section></template>
      <WlEmptyState v-else-if="!loading" compact icon="settings" title="没有读取到服务信息" description="检查服务是否在线以及 API token，然后刷新。" />
    </template>
  </WlVerticalTabs>
</template>
