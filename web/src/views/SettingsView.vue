<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  WlBadge, WlButton, WlCheckGroup, WlEmptyState, WlErrorState, WlIcon, WlInput,
  WlPageHeader, WlPasswordInput, WlSelect, WlSkeleton, WlSlider, WlSwitch, WlTextTransition, WlVerticalTabs,
} from '../components/ui'
import AotGenerationSelector from '../components/AotGenerationSelector.vue'
import AuditLogPanel from '../components/AuditLogPanel.vue'
import CardStylePanel from '../components/CardStylePanel.vue'
import CustomPaletteDialog from '../components/CustomPaletteDialog.vue'
import MemoryCachePanel from '../components/MemoryCachePanel.vue'
import MotionSettingsPanel from '../components/MotionSettingsPanel.vue'
import ObservabilityPanel from '../components/ObservabilityPanel.vue'
import ServiceControlPanel from '../components/ServiceControlPanel.vue'
import WebhooksPanel from '../components/WebhooksPanel.vue'
import { api } from '../api/services'
import { joinErrorMessages } from '../api/client'
import { useAsyncTask } from '../composables/useAsyncTask'
import { useClipboard } from '../composables/useClipboard'
import { useTabQuery } from '../composables/useTabQuery'
import { useAboutStore } from '../stores/about'
import {
  FONT_SIZE_MAX, FONT_SIZE_MIN, PRESETS, schemeFor, useThemeStore, type FontPresetId,
} from '../stores/theme'
import { useToastStore } from '../stores/toast'
import { useUpdateStore } from '../stores/update'
import { recommendHostBuildPreset, splitValues, TARGET_OPTIONS } from '../utils/build'
import { formatBytes, formatTime } from '../utils/format'
import { readStored, STORAGE_KEYS, writeStored } from '../utils/storage'
import { readUiPreferences } from '../utils/preferences'
import { locale, t } from '../i18n'

const about = useAboutStore()
const theme = useThemeStore()
const toast = useToastStore()
const update = useUpdateStore()
const copy = useClipboard()
const activeTab = useTabQuery('appearance', [
  'appearance', 'motion', 'auth', 'defaults', 'service', 'webhooks', 'audit', 'observability', 'updates', 'storage',
])
const customDialogOpen = ref(false)
const packageUpgradeCommand = computed(() => {
  if (update.info?.packageManagerCommand) return update.info.packageManagerCommand
  const path = update.info?.installPath || ''
  if (path.includes('/Cellar/') || path.startsWith('/opt/homebrew/')) return 'brew upgrade wasmline-ui'
  if (path.startsWith('/usr/bin/') || path.startsWith('/bin/')) return 'yay -Syu wasmline-ui-bin'
  return ''
})

const settingsTask = useAsyncTask((signal) => api.settings.get(signal))
const statusTask = useAsyncTask((signal) => api.status(signal))
const catalogTask = useAsyncTask((signal) => api.catalog(signal))
const saving = useAsyncTask((signal, preferences: { defaultGenerations: string; defaultTargets: string[]; autoDownload: boolean }) => api.settings.save(preferences, signal))
const settings = settingsTask.data
const status = statusTask.data
const catalog = catalogTask.data
const loading = computed(() => settingsTask.pending.value || statusTask.pending.value)
const savingUi = saving.pending
const error = computed(() => joinErrorMessages(settingsTask.error.value, statusTask.error.value, saving.error.value, update.error))
const token = ref(readStored(STORAGE_KEYS.token))
const defaultGenerations = ref('current')
const defaultGenerationsValid = ref(true)
const defaultTargets = ref<string[]>(['pulley64', 'x86_64-linux'])
const autoDownload = ref(true)
const dirty = ref(false)
const presetsJustSaved = ref(false)
let presetsSavedTimer: number | undefined
let applying = false

const tabItems = computed(() => [
  { id: 'appearance', label: t('外观与字体', 'Appearance & font'), icon: 'sun' },
  { id: 'motion', label: t('动效配置', 'Motion'), icon: 'sliders' },
  { id: 'auth', label: t('API 认证', 'API auth'), icon: 'shield' },
  { id: 'defaults', label: t('构建预设', 'Build presets'), icon: 'build' },
  { id: 'service', label: t('服务与端口', 'Service & port'), icon: 'server' },
  { id: 'webhooks', label: 'Webhooks', icon: 'globe' },
  { id: 'audit', label: t('审计日志', 'Audit log'), icon: 'clock' },
  { id: 'observability', label: t('日志与指标', 'Logs & metrics'), icon: 'chart' },
  { id: 'updates', label: t('软件更新', 'Updates'), icon: 'arrow-up' },
  { id: 'storage', label: t('内存与缓存', 'Memory & cache'), icon: 'database' },
])

const fontPresetOptions = computed(() => [
  { label: t('寒蝉半圆体 ChillRound（默认首选）', 'ChillRound (Default)'), value: 'chillround' },
  { label: t('系统默认无衬线 (System UI)', 'System UI sans-serif'), value: 'system' },
  { label: t('系统圆体 (UI Rounded)', 'System rounded'), value: 'rounded' },
  { label: t('等宽开发字体 (Monospace)', 'Monospace'), value: 'mono' },
  { label: t('自定义字体（本机已安装字体名）', 'Custom installed font'), value: 'custom' },
])

const appearanceSummary = computed(() => {
  const meta = theme.paletteMeta(theme.palette)
  const card = theme.cardStyleMeta(theme.cardStyle)
  const cardLabel = locale.value === 'en' ? card.en : card.zh
  return `${locale.value === 'en' ? meta.en : meta.zh} · ${theme.tone === 'dark' ? t('夜间', 'Dark') : t('日间', 'Light')} · ${cardLabel} · ${theme.fontSize}px`
})

const customSeedHexes = computed(() =>
  theme.customSeeds.map((value) => `#${value.toString(16).padStart(6, '0').toUpperCase()}`),
)

watch([defaultGenerations, defaultTargets, autoDownload], () => {
  if (!applying) {
    dirty.value = true
    presetsJustSaved.value = false
  }
}, { flush: 'sync', deep: true })

async function load() {
  const [result] = await Promise.all([settingsTask.run(), statusTask.run(), catalogTask.run()])
  if (!result.ok || dirty.value) return
  applying = true
  const preferences = readUiPreferences(result.value.ui)
  if (preferences?.defaultGenerations) defaultGenerations.value = splitValues(preferences.defaultGenerations).join(', ')
  if (preferences?.defaultTargets) {
    const parsed = splitValues(preferences.defaultTargets).filter((item) => TARGET_OPTIONS.includes(item))
    if (parsed.length) defaultTargets.value = parsed
  }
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

const hostRecommendation = computed(() =>
  recommendHostBuildPreset(settings.value?.service.buildHost || status.value?.buildHost, settings.value?.service.offline ?? status.value?.offline),
)

function applyHostRecommendedPresets() {
  const rec = hostRecommendation.value
  defaultGenerations.value = rec.defaultGenerations
  defaultTargets.value = [...rec.defaultTargets]
  autoDownload.value = rec.autoDownload
  dirty.value = true
  const modeText = rec.autoDownload ? t('自动下载开启', 'auto-download on') : t('离线模式关闭下载', 'offline mode')
  toast.show(
    t(
      `已按本机（${rec.hostLabel} · ${modeText}）应用推荐预设：${rec.defaultGenerations} / ${rec.defaultTargets.join(', ')}`,
      `Applied host preset (${rec.hostLabel} · ${modeText}): ${rec.defaultGenerations} / ${rec.defaultTargets.join(', ')}`,
    ),
  )
}

async function saveUi() {
  if (savingUi.value) return
  const rec = hostRecommendation.value
  const hadEmptyGen = !defaultGenerations.value.trim()
  const hadEmptyTargets = defaultTargets.value.length === 0
  const nextGen = hadEmptyGen ? rec.defaultGenerations : defaultGenerations.value.trim()
  const nextTargets = hadEmptyTargets ? [...rec.defaultTargets] : [...new Set(defaultTargets.value)]

  const result = await saving.run({
    defaultGenerations: nextGen,
    defaultTargets: nextTargets,
    autoDownload: autoDownload.value,
  })
  if (result.ok) {
    applying = true
    defaultGenerations.value = nextGen
    defaultTargets.value = nextTargets
    applying = false
    dirty.value = false
    presetsJustSaved.value = true
    window.clearTimeout(presetsSavedTimer)
    presetsSavedTimer = window.setTimeout(() => {
      presetsJustSaved.value = false
    }, 1800)

    if (hadEmptyGen || hadEmptyTargets) {
      toast.show(
        t(
          `未勾选默认项，已自动采用本机推荐配置（${nextGen} / ${nextTargets.join(', ')}）并保存到服务端`,
          `Selection was empty; automatically applied host-recommended preset (${nextGen} / ${nextTargets.join(', ')}) and saved`,
        ),
      )
    } else {
      toast.show(t('构建预设已保存到服务端', 'Build presets saved to the server'))
    }
    await load()
  }
}

function pickPalette(id: string, event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  theme.setAppearance(id, theme.tone, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}

function toggleToneFromSettings(event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  theme.toggleTone({ x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}

function resetFontDefaults() {
  theme.resetTypography()
  toast.show(t('字体与字号已恢复默认（寒蝉半圆体 · 14px）', 'Typography restored to defaults (ChillRound · 14px)'))
}

const updateIntervalOptions = computed(() => [
  { label: t('30 秒（高频测试）', '30 seconds (Fast testing)'), value: '30' },
  { label: t('1 分钟（高频）', '1 minute (Frequent)'), value: '60' },
  { label: t('5 分钟（推荐默认）', '5 minutes (Default)'), value: '300' },
  { label: t('15 分钟', '15 minutes'), value: '900' },
  { label: t('30 分钟', '30 minutes'), value: '1800' },
  { label: t('1 小时', '1 hour'), value: '3600' },
])

function toggleAutoUpdateCheck(enabled: boolean) {
  update.setAutoCheckEnabled(enabled)
  if (enabled) {
    toast.show(t('已开启实时更新检查，正在检测最新版本…', 'Live update check enabled; checking latest release…'))
    void update.checkUpdates({ silent: true })
  } else {
    toast.show(t('已关闭自动更新检查', 'Automatic update check disabled'))
  }
}

function changeUpdateInterval(raw: string | number) {
  const seconds = Number(raw)
  if (!Number.isFinite(seconds) || seconds < 15) return
  update.setCheckIntervalSeconds(seconds)
  toast.show(
    seconds < 60
      ? t(`更新检查频率已调整为每 ${seconds} 秒`, `Update check interval set to every ${seconds}s`)
      : t(`更新检查频率已调整为每 ${Math.round(seconds / 60)} 分钟`, `Update check interval set to every ${Math.round(seconds / 60)} min`),
  )
}

onMounted(load)
onBeforeUnmount(() => {
  window.clearTimeout(presetsSavedTimer)
})
</script>

<template>
  <WlPageHeader eyebrow="Settings" :title="t('设置', 'Settings')" :description="t('调整外观与字体、动效、API 认证、构建预设、端口服务、软件更新与缓存。', 'Configure appearance & typography, motion, API auth, build presets, service & port, updates, and memory/cache.')"><template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">{{ t('刷新服务信息', 'Refresh service info') }}</WlButton></template></WlPageHeader>
  <WlErrorState v-if="error" :title="t('设置请求失败', 'Settings request failed')" :message="error" @retry="load" />
  <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-settings-tabs-collapsed" :aria-label="t('设置类别', 'Settings categories')">
    <!-- 1. Appearance & Typography -->
    <template v-if="activeTab === 'appearance'">
      <section class="wl-card wl-card-spaced">
        <div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('外观与主题', 'Appearance & theme') }}</h2><span class="wl-section-sub"><WlTextTransition :text="appearanceSummary" /></span></div><WlButton variant="tonal" size="sm" :icon="theme.tone === 'dark' ? 'sun' : 'moon'" @click="toggleToneFromSettings">{{ t('切换明暗', 'Toggle theme') }}</WlButton></div>
        <div class="wl-palette-grid" role="group" :aria-label="t('主题配色', 'Color theme')"><button v-for="preset in PRESETS" :key="preset.id" type="button" class="wl-palette-card" :class="{ 'is-selected': theme.palette === preset.id }" :aria-pressed="theme.palette === preset.id"
          :style="{ background: schemeFor(preset.id, theme.tone === 'dark').surface, color: schemeFor(preset.id, theme.tone === 'dark').onSurface, borderColor: theme.palette === preset.id ? schemeFor(preset.id, theme.tone === 'dark').primary : undefined }" @click="pickPalette(preset.id, $event)"><div class="wl-palette-card-top"><span class="wl-palette-card-dots" aria-hidden="true"><span class="wl-palette-card-dot" :style="{ background: schemeFor(preset.id, theme.tone === 'dark').primary }"></span><span class="wl-palette-card-dot" :style="{ background: schemeFor(preset.id, theme.tone === 'dark').tertiary }"></span><span class="wl-palette-card-dot" :style="{ background: schemeFor(preset.id, theme.tone === 'dark').secondary }"></span></span><span class="wl-palette-card-check" aria-hidden="true"><WlIcon v-if="theme.palette === preset.id" name="check" :size="12" /></span></div><span class="wl-palette-card-name">{{ locale === 'en' ? preset.en : `${preset.zh} · ${preset.en}` }}</span></button></div>

        <div class="wl-custom-palette-bar">
          <div class="wl-custom-palette-info">
            <div class="wl-row">
              <h3 class="wl-form-section-title">{{ t('自定义配色', 'Custom palette') }}</h3>
              <WlBadge v-if="theme.palette === 'custom'" variant="primary" dot>{{ t('使用中', 'Active') }}</WlBadge>
            </div>
            <p class="wl-section-sub">{{ t('在调色盘弹窗中可视化调配主色、辅助色与第三色，支持一键和谐配色与实时预览。', 'Visually craft primary, secondary, and tertiary colors in the palette studio with live preview.') }}</p>
            <div class="wl-custom-palette-chips">
              <span v-for="(hex, idx) in customSeedHexes" :key="idx" class="wl-custom-color-chip">
                <i :style="{ background: hex }" aria-hidden="true"></i>
                <span>{{ [t('主色', 'Primary'), t('辅色', 'Secondary'), t('第三色', 'Tertiary')][idx] }}</span>
                <span class="wl-mono">{{ hex }}</span>
              </span>
            </div>
          </div>
          <WlButton variant="tonal" icon="palette" @click="customDialogOpen = true">{{ t('调配自定义配色', 'Open color studio') }}</WlButton>
        </div>
      </section>

      <CardStylePanel />

      <section class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h2 class="wl-section-title">{{ t('字体与字号', 'Font family & size') }}</h2>
            <span class="wl-section-sub">{{ t('默认首选寒蝉半圆体（ChillRound），支持切换系统字体或输入自定义字体，字号限制在安全范围内以保持界面整齐。', 'Defaults to ChillRound; switch to system or custom installed fonts with safe font-size limits.') }}</span>
          </div>
          <WlButton variant="text" size="sm" icon="reset" @click="resetFontDefaults">{{ t('恢复默认字体', 'Reset font') }}</WlButton>
        </div>

        <div class="wl-form-grid">
          <div class="wl-field">
            <label class="wl-field-label">{{ t('界面字体', 'Interface font') }}</label>
            <WlSelect
              :model-value="theme.fontPreset"
              :options="fontPresetOptions"
              :aria-label="t('界面字体', 'Interface font')"
              @update:model-value="theme.setFontPreset($event as FontPresetId)"
            />
          </div>
          <div class="wl-field">
            <div class="wl-spread">
              <label class="wl-field-label">{{ t('基础字号（限制 13px–18px）', 'Base font size (13px–18px)') }}</label>
              <span class="wl-motion-value wl-mono">{{ theme.fontSize }} px</span>
            </div>
            <WlSlider
              :model-value="theme.fontSize"
              :min="FONT_SIZE_MIN"
              :max="FONT_SIZE_MAX"
              :step="1"
              :aria-label="t('基础字号', 'Base font size')"
              @update:model-value="theme.setFontSize($event)"
            />
          </div>
        </div>

        <Transition name="wl-panel">
          <div v-if="theme.fontPreset === 'custom'" class="wl-field">
            <label class="wl-field-label">{{ t('自定义字体名称', 'Custom font family name') }}</label>
            <WlInput
              :model-value="theme.customFont"
              :aria-label="t('自定义字体名称', 'Custom font family name')"
              :placeholder="t('例如：LXGW WenKai, HarmonyOS Sans SC, Inter', 'e.g. Inter, JetBrains Mono, LXGW WenKai')"
              clearable
              @update:model-value="theme.setCustomFont(String($event))"
            />
            <span class="wl-field-hint">{{ t('填写本机已安装的字体名称（支持逗号分隔多个备选字体），缺失时自动回退寒蝉半圆体。', 'Enter locally installed font names (comma-separated); falls back to ChillRound if unavailable.') }}</span>
          </div>
        </Transition>

        <div class="wl-typography-preview">
          <strong class="wl-section-title">{{ t('字体实时预览 · wasmline-ui AOT 兼容矩阵 0123456789', 'Live typography preview · wasmline-ui AOT Matrix 0123456789') }}</strong>
          <span class="wl-section-sub">{{ t('寒蝉半圆体与自定义字号会在全站卡片、表格、按钮和图表中同步生效。', 'Selected font family and base size apply harmoniously across cards, tables, buttons, and charts.') }}</span>
        </div>
      </section>
    </template>

    <!-- 2. Motion Studio -->
    <MotionSettingsPanel v-else-if="activeTab === 'motion'" />

    <!-- 3. API Auth -->
    <section v-else-if="activeTab === 'auth'" class="wl-card wl-card-spaced">
      <div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('API 认证', 'API authentication') }}</h2><span class="wl-section-sub">{{ t('配置 token 后，health 之外的所有 API 都要求认证。', 'Once a token is configured, every API except health requires authentication.') }}</span></div><WlBadge :variant="status?.authEnabled ? 'info' : 'neutral'">{{ status ? status.authEnabled ? t('已启用', 'Enabled') : t('未启用', 'Disabled') : t('状态未知', 'Unknown') }}</WlBadge></div>
      <div class="wl-field"><label class="wl-field-label">WASMLINE_UI_TOKEN</label><WlPasswordInput v-model="token" aria-label="API token" :placeholder="t('输入当前服务端配置的 token', 'Enter the token configured on the server')" autocomplete="off" @enter="saveToken" /><span class="wl-field-hint">{{ t('只保存到当前浏览器 localStorage，API 请求通过 Authorization: Bearer 携带。不保存签名私钥或 GitHub token。', 'Stored only in this browser’s localStorage and sent with API requests as Authorization: Bearer. Signing private keys and GitHub tokens are never stored.') }}</span></div>
      <div class="wl-form-actions"><WlButton variant="text" :disabled="!token" @click="clearToken">{{ t('清除 token', 'Clear token') }}</WlButton><WlButton variant="primary" icon="check" @click="saveToken">{{ t('保存 token', 'Save token') }}</WlButton></div>
    </section>

    <!-- 4. Build Presets -->
    <section v-else-if="activeTab === 'defaults'" class="wl-card wl-card-spaced">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h2 class="wl-section-title">{{ t('新建构建预设', 'New build presets') }}</h2>
          <span class="wl-section-sub">{{ t('所有选项均来自 wasmline 固定支持的策略与目标集合，只影响之后打开的构建表单。', 'All choices come from wasmline’s supported strategies and targets; only affects newly opened build forms.') }}</span>
        </div>
        <div class="wl-btn-row-tight">
          <Transition name="wl-pill-pop">
            <WlBadge v-if="dirty" variant="warning">{{ t('未保存', 'Unsaved') }}</WlBadge>
          </Transition>
          <WlButton
            variant="tonal"
            size="sm"
            icon="wand"
            :disabled="savingUi"
            :title="t(`检测本机：${hostRecommendation.hostLabel} → ${hostRecommendation.defaultTargets.join(', ')}`, `Detected host: ${hostRecommendation.hostLabel} → ${hostRecommendation.defaultTargets.join(', ')}`)"
            @click="applyHostRecommendedPresets"
          >
            {{ t('根据本机推荐', 'Host recommended') }}
          </WlButton>
        </div>
      </div>
      <div class="wl-form-section">
        <div class="wl-field">
          <label class="wl-field-label">{{ t('默认 AOT generations', 'Default AOT generations') }}</label>
          <AotGenerationSelector
            v-model="defaultGenerations"
            :catalog="catalog"
            :disabled="savingUi"
            show-select-all
            :aria-label="t('默认 AOT generations', 'Default AOT generations')"
            @validity-change="(valid) => { defaultGenerationsValid = valid }"
          />
        </div>
        <div class="wl-field">
          <label class="wl-field-label">
            {{ t('默认编译目标（Targets）· 已选 ', 'Default targets · ') }}<WlTextTransition :text="defaultTargets.length" kind="number" />{{ t(' 项', ' selected') }}
          </label>
          <WlCheckGroup v-model="defaultTargets" :options="TARGET_OPTIONS" :disabled="savingUi" show-select-all :aria-label="t('默认 targets', 'Default targets')" />
        </div>
        <div class="wl-field">
          <WlSwitch v-model="autoDownload" :label="t('自动下载缺失编译器', 'Auto-download missing compilers')" :description="t('服务端离线时仍禁止下载。', 'Downloads remain disabled when the server is offline.')" :disabled="savingUi" />
        </div>
      </div>
      <p class="wl-info-box">{{ t('预设保存在服务端 SQLite 的 ui 设置中，不修改监听地址、密钥、离线模式或运行时配置。未勾选任何项直接保存时将自动采用本机推荐配置。', 'Presets are saved in server SQLite ui settings. Saving with an empty selection automatically falls back to host-recommended defaults.') }}</p>
      <div class="wl-form-actions">
        <p>{{ t('构建中心会读取这些预设。', 'Build Center reads these presets.') }}</p>
        <WlButton
          variant="primary"
          :icon="presetsJustSaved ? 'check' : 'save'"
          :loading="savingUi"
          :disabled="!defaultGenerationsValid"
          @click="saveUi"
        >
          {{ savingUi ? t('保存中…', 'Saving…') : presetsJustSaved ? t('已保存', 'Saved') : t('保存构建预设', 'Save build presets') }}
        </WlButton>
      </div>
    </section>

    <!-- 5. Service & Port (dedicated, clean, zero clutter) -->
    <template v-else-if="activeTab === 'service'">
      <ServiceControlPanel @updated="load" />
      <section v-if="settings" class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <h2 class="wl-section-title">{{ t('服务运行环境', 'Service runtime environment') }}</h2>
          <WlButton variant="text" size="sm" icon="info" @click="about.show">{{ t('关于 wasmline-ui', 'About wasmline-ui') }}</WlButton>
        </div>
        <dl class="wl-kv">
          <div class="wl-kv-item"><dt>{{ t('版本', 'Version') }}</dt><dd class="wl-mono">v{{ settings.service.version }}</dd></div>
          <div class="wl-kv-item"><dt>Build host</dt><dd><WlBadge variant="primary">{{ settings.service.buildHost }}</WlBadge></dd></div>
          <div class="wl-kv-item"><dt>{{ t('离线模式', 'Offline mode') }}</dt><dd><WlBadge :variant="settings.service.offline ? 'warning' : 'success'" dot>{{ settings.service.offline ? t('禁止远程下载', 'Remote downloads disabled') : t('在线', 'Online') }}</WlBadge></dd></div>
          <div class="wl-kv-item"><dt>{{ t('API 认证', 'API auth') }}</dt><dd><WlBadge :variant="settings.service.authEnabled ? 'info' : 'neutral'">{{ settings.service.authEnabled ? t('开启', 'On') : t('关闭', 'Off') }}</WlBadge></dd></div>
          <div class="wl-kv-item"><dt>{{ t('签名密钥', 'Signing key') }}</dt><dd>{{ settings.service.signingConfigured ? t('已配置，仅服务端持有', 'Configured, server-side only') : t('未配置', 'Not configured') }}</dd></div>
          <div class="wl-kv-item"><dt>{{ t('可信公钥', 'Trusted keys') }}</dt><dd>{{ settings.service.trustedKeyCount }}</dd></div>
          <div class="wl-kv-item"><dt>Wasmline</dt><dd><template v-if="status?.catalog.currentWasmlineVersion">{{ status.catalog.currentWasmlineVersion }}</template><span v-else class="wl-kv-empty">{{ t('未加载', 'Not loaded') }}</span></dd></div>
        </dl>
      </section>
    </template>

    <!-- 6. Software Updates (dedicated tab) -->
    <template v-else-if="activeTab === 'updates'">
      <WlSkeleton v-if="loading && !settings" variant="card" :count="3" />
      <section v-else-if="settings" class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h2 class="wl-section-title">{{ t('软件更新（在线自更新）', 'Software update (self-update)') }}</h2>
            <span class="wl-section-sub">{{ t('默认开启自动检测（优先读取静态 latest.json 更新清单与服务端缓存，不走 GitHub REST API、无 60 次/小时限流）。支持查看下载进度、取消下载或转入后台更新。', 'Automatic checks are ON by default (reads static latest.json feeds with server-side caching instead of GitHub REST API, avoiding 60 req/hr limits). Supports live download speed/progress, cancellation, and background downloading.') }}</span>
          </div>
          <WlBadge v-if="update.info" :variant="update.info.updateAvailable ? 'primary' : 'success'" dot>
            {{ update.info.updateAvailable ? t(`可更新至 v${update.info.latestVersion}`, `Update to v${update.info.latestVersion}`) : t('已是最新', 'Up to date') }}
          </WlBadge>
        </div>

        <div class="wl-form-section">
          <WlSwitch
            :model-value="update.autoCheckEnabled"
            :label="t('启用实时自动检测更新（默认开启）', 'Enable live automatic update checks (on by default)')"
            :description="t('按设定频率检测新版本并拉取更新日志，不会未经确认自动替换或重启程序。', 'Checks for releases at the configured interval; never installs or restarts without your confirmation.')"
            :disabled="settings.service.offline"
            @update:model-value="toggleAutoUpdateCheck"
          />
          <div class="wl-form-grid">
            <div class="wl-field">
              <label class="wl-field-label">{{ t('检测频率', 'Check interval') }}</label>
              <WlSelect
                :model-value="String(update.checkIntervalSeconds)"
                :options="updateIntervalOptions"
                :disabled="!update.autoCheckEnabled || settings.service.offline"
                :aria-label="t('更新检测频率', 'Update check interval')"
                @update:model-value="changeUpdateInterval"
              />
              <span class="wl-field-hint">{{ t('服务端优先读取静态 latest.json 与短期缓存（默认 5 分钟），不消耗 GitHub REST API 限流配额。', 'Server reads static latest.json feeds with short-TTL caching (default 5 minutes), avoiding GitHub REST API rate limits.') }}</span>
            </div>
            <div class="wl-field">
              <label class="wl-field-label">{{ t('GitHub 下载镜像前缀（可选）', 'GitHub download mirror prefix (optional)') }}</label>
              <WlInput :model-value="update.mirror" :aria-label="t('GitHub 下载镜像前缀', 'GitHub download mirror prefix')" placeholder="https://ghfast.top/" clearable :disabled="update.checking || update.isDownloading || update.restarting" @update:model-value="update.setMirror(String($event))" />
              <span class="wl-field-hint">{{ t('留空直连 GitHub；填写后会同时加速 GitHub 更新检查与安装包下载，下载后仍按清单/Release 的 SHA-256 强校验。', 'Leave blank for direct GitHub access; prepended to GitHub check and download URLs while enforcing SHA-256 verification.') }}</span>
            </div>
          </div>
        </div>

        <dl v-if="update.info" class="wl-kv">
          <div class="wl-kv-item"><dt>{{ t('当前 / 最新版本', 'Current / Latest') }}</dt><dd class="wl-mono">v{{ update.info.currentVersion }} → v{{ update.info.latestVersion }}</dd></div>
          <div v-if="update.info.publishedAt" class="wl-kv-item"><dt>{{ t('发布时间', 'Published') }}</dt><dd>{{ formatTime(update.info.publishedAt) }}</dd></div>
          <div class="wl-kv-item is-wide"><dt>{{ t('目标平台资产', 'Release asset') }}</dt><dd class="wl-mono">{{ update.info.assetName }}<template v-if="update.info.assetSize"> · {{ formatBytes(update.info.assetSize) }}</template></dd></div>
          <div class="wl-kv-item is-wide"><dt>{{ t('当前安装路径', 'Current path') }}</dt><dd class="wl-mono">{{ update.info.installPath }}</dd></div>
        </dl>

        <div v-if="update.needsUserMigration && update.info" class="wl-info-box">
          {{ t(`检测到当前通过系统包管理器安装在 ${update.info.installPath}，推荐直接使用系统包管理器升级以避免与 ~/.local/bin/wasmline-ui 双份冲突；如需立即体验新版本，也可在更新窗口中确认「强制在线更新」：`, `Detected a system package-manager installation at ${update.info.installPath}. Upgrading with your package manager is recommended to avoid duplicate binaries, or choose Force online update inside the update dialog:`) }}
          <div v-if="packageUpgradeCommand" class="wl-row" style="margin-top: 8px;">
            <code class="wl-mono">{{ packageUpgradeCommand }}</code>
            <WlButton variant="outlined" size="sm" icon="copy" @click="copy(packageUpgradeCommand, t('包管理器升级命令', 'Package upgrade command'))">{{ t('复制命令', 'Copy command') }}</WlButton>
          </div>
        </div>

        <div class="wl-form-actions">
          <div class="wl-btn-row">
            <WlButton variant="text" icon="clock" @click="update.openHistory">{{ t('版本更新历史', 'Release history') }}</WlButton>
            <WlButton :href="update.info?.releaseUrl || 'https://github.com/wasm-dev/wasmline-ui/releases'" variant="text" icon="external" target="_blank">GitHub Releases</WlButton>
          </div>
          <div class="wl-btn-row">
            <WlButton variant="outlined" icon="refresh" :loading="update.checking" :disabled="settings.service.offline || update.isDownloading || update.restarting" @click="update.checkUpdates()">{{ t('手动检查更新', 'Check for updates') }}</WlButton>
            <WlButton v-if="update.canOnlineUpdate && update.info" variant="primary" icon="download" :loading="update.isDownloading || update.restarting" @click="update.openDialog">{{ t(`查看并更新到 v${update.info.latestVersion}`, `Review & update to v${update.info.latestVersion}`) }}</WlButton>
          </div>
        </div>
      </section>
      <WlEmptyState v-else-if="!loading" compact icon="arrow-up" :title="t('没有读取到更新信息', 'No update information loaded')" :description="t('检查服务是否在线以及 API token，然后刷新。', 'Check whether the service is online and the API token, then refresh.')" />
    </template>

    <!-- Webhooks, Audit Log, Observability -->
    <template v-else-if="activeTab === 'webhooks'">
      <WebhooksPanel />
    </template>
    <template v-else-if="activeTab === 'audit'">
      <AuditLogPanel />
    </template>
    <template v-else-if="activeTab === 'observability'">
      <ObservabilityPanel />
    </template>

    <!-- 7. Memory, Cache & Storage Paths -->
    <template v-else>
      <MemoryCachePanel @cleaned="load" />
      <section v-if="settings" class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h2 class="wl-section-title">{{ t('数据与缓存目录', 'Data & cache paths') }}</h2>
            <span class="wl-section-sub">{{ t('服务端当前运行的数据、缓存与产物存储路径', 'Active server paths for data, compiler caches, and artifacts') }}</span>
          </div>
        </div>
        <dl class="wl-kv">
          <div class="wl-kv-item"><dt>{{ t('编译器缓存大小', 'Compiler cache size') }}</dt><dd><template v-if="status">{{ formatBytes(status.compilers.cacheBytes) }}</template><span v-else class="wl-kv-empty">{{ t('未加载', 'Not loaded') }}</span></dd></div>
          <div class="wl-kv-item"><dt>{{ t('产物磁盘占用', 'Artifact disk usage') }}</dt><dd><template v-if="status">{{ formatBytes(status.artifacts.bytesOnDisk) }}</template><span v-else class="wl-kv-empty">{{ t('未加载', 'Not loaded') }}</span></dd></div>
          <div class="wl-kv-item is-wide"><dt>Wasmline home</dt><dd class="wl-inline-digest"><span class="wl-mono">{{ settings.paths.wasmlineHome }}</span><WlButton variant="text" size="sm" icon="copy" :aria-label="t('复制路径', 'Copy path')" @click="copy(settings.paths.wasmlineHome, 'Wasmline home')" /></dd></div>
          <div class="wl-kv-item is-wide"><dt>Data</dt><dd class="wl-inline-digest"><span class="wl-mono">{{ settings.paths.dataDir }}</span><WlButton variant="text" size="sm" icon="copy" :aria-label="t('复制路径', 'Copy path')" @click="copy(settings.paths.dataDir, 'Data dir')" /></dd></div>
          <div class="wl-kv-item is-wide"><dt>Compiler cache</dt><dd class="wl-inline-digest"><span class="wl-mono">{{ settings.paths.cacheDir }}</span><WlButton variant="text" size="sm" icon="copy" :aria-label="t('复制路径', 'Copy path')" @click="copy(settings.paths.cacheDir, 'Compiler cache')" /></dd></div>
          <div class="wl-kv-item is-wide"><dt>Artifacts</dt><dd class="wl-inline-digest"><span class="wl-mono">{{ settings.paths.artifactsDir }}</span><WlButton variant="text" size="sm" icon="copy" :aria-label="t('复制路径', 'Copy path')" @click="copy(settings.paths.artifactsDir, 'Artifacts dir')" /></dd></div>
          <div class="wl-kv-item is-wide"><dt>Packages</dt><dd class="wl-inline-digest"><span class="wl-mono">{{ settings.paths.packagesDir }}</span><WlButton variant="text" size="sm" icon="copy" :aria-label="t('复制路径', 'Copy path')" @click="copy(settings.paths.packagesDir, 'Packages dir')" /></dd></div>
        </dl>
      </section>
    </template>
  </WlVerticalTabs>

  <CustomPaletteDialog :open="customDialogOpen" @close="customDialogOpen = false" />
</template>
