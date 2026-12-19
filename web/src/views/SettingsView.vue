<script setup lang="ts">
import { onMounted, ref } from 'vue'
import {
  WlBadge,
  WlButton,
  WlEmptyState,
  WlErrorState,
  WlIcon,
  WlInput,
  WlPageHeader,
  WlPasswordInput,
  WlSkeleton,
  WlSwitch,
} from '../components/ui'
import { getJson, putJson } from '../api/client'
import { PRESETS, schemeFor, useThemeStore } from '../stores/theme'
import { useToastStore } from '../stores/toast'
import { formatBytes } from '../utils/format'

const theme = useThemeStore()
const toast = useToastStore()
const loading = ref(true)
const savingUi = ref(false)
const error = ref('')
const settings = ref<any>(null)
const status = ref<any>(null)
const token = ref('')
const defaultGenerations = ref('current')
const defaultTargets = ref('pulley64, x86_64-linux')
const autoDownload = ref(true)

try {
  token.value = localStorage.getItem('wasmline_ui_token') || ''
} catch (_) {}

async function load() {
  loading.value = true
  error.value = ''
  try {
    const [settingsData, statusData] = await Promise.all([getJson('/api/settings'), getJson('/api/status')])
    settings.value = settingsData
    status.value = statusData
    const ui = settingsData.ui || {}
    if (ui.defaultGenerations) defaultGenerations.value = ui.defaultGenerations
    if (ui.defaultTargets) {
      defaultTargets.value = Array.isArray(ui.defaultTargets) ? ui.defaultTargets.join(', ') : String(ui.defaultTargets)
    }
    if (typeof ui.autoDownload === 'boolean') autoDownload.value = ui.autoDownload
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

function saveToken() {
  try {
    if (token.value.trim()) localStorage.setItem('wasmline_ui_token', token.value.trim())
    else localStorage.removeItem('wasmline_ui_token')
    toast.show('认证 token 已保存到浏览器本地')
  } catch (_) {}
}

function clearToken() {
  token.value = ''
  saveToken()
}

async function saveUi() {
  savingUi.value = true
  error.value = ''
  try {
    await putJson('/api/settings', {
      defaultGenerations: defaultGenerations.value.trim(),
      defaultTargets: defaultTargets.value.split(',').map((item) => item.trim()).filter(Boolean),
      autoDownload: autoDownload.value,
    })
    toast.show('默认构建参数已保存到服务端')
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    savingUi.value = false
  }
}

function pickPalette(id: string, event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  theme.setAppearance(id, theme.tone, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}

function toggleToneWithOrigin(event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  theme.toggleTone({ x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}

onMounted(load)
</script>

<template>
  <WlPageHeader
    eyebrow="Settings"
    title="设置"
    description="管理界面主题配色、API 认证 token、默认构建参数，并查看服务端路径与签名 / 离线运行配置。"
  >
    <template #actions>
      <WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">刷新</WlButton>
    </template>
  </WlPageHeader>

  <WlErrorState v-if="error" title="无法同步服务端配置" :message="error" @retry="load" />

  <div class="wl-grid-2">
    <section class="wl-card wl-card-spaced">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h2 class="wl-section-title">外观与主题</h2>
          <span class="wl-section-sub">
            {{ theme.paletteMeta(theme.palette).zh }} · {{ theme.tone === 'dark' ? '夜间模式' : '日间模式' }}
          </span>
        </div>
        <WlButton
          variant="tonal"
          size="sm"
          :icon="theme.tone === 'dark' ? 'sun' : 'moon'"
          @click="toggleToneWithOrigin"
        >
          {{ theme.tone === 'dark' ? '切换日间' : '切换夜间' }}
        </WlButton>
      </div>

      <div class="wl-palette-grid" role="radiogroup" aria-label="主题配色">
        <button
          v-for="preset in PRESETS"
          :key="preset.id"
          type="button"
          role="radio"
          class="wl-palette-card"
          :class="{ 'is-selected': theme.palette === preset.id }"
          :aria-checked="theme.palette === preset.id"
          :style="{
            background: schemeFor(preset.id, theme.tone === 'dark').surface,
            borderColor: theme.palette === preset.id ? schemeFor(preset.id, theme.tone === 'dark').primary : undefined,
            color: schemeFor(preset.id, theme.tone === 'dark').onSurface,
          }"
          @click="pickPalette(preset.id, $event)"
        >
          <div class="wl-palette-card-top">
            <span class="wl-palette-card-dots" aria-hidden="true">
              <span
                class="wl-palette-card-dot"
                :style="{ background: schemeFor(preset.id, theme.tone === 'dark').primary }"
              ></span>
              <span
                class="wl-palette-card-dot"
                :style="{ background: schemeFor(preset.id, theme.tone === 'dark').tertiary }"
              ></span>
              <span
                class="wl-palette-card-dot"
                :style="{ background: schemeFor(preset.id, theme.tone === 'dark').secondary }"
              ></span>
            </span>
            <span class="wl-palette-card-check" aria-hidden="true">
              <WlIcon name="check" :size="12" :stroke-width="3" />
            </span>
          </div>
          <span class="wl-palette-card-name">{{ preset.zh }} · {{ preset.en }}</span>
        </button>
      </div>

      <div class="wl-info-box">
        全部文本统一使用寒蝉半圆体；支持 450ms 软边圆形 View Transition 昼夜与配色切换，不支持的浏览器自动回退圆形过渡。
      </div>
    </section>

    <section class="wl-card wl-card-spaced">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h2 class="wl-section-title">API 认证</h2>
          <span class="wl-section-sub">
            {{ status?.authEnabled ? '服务端已启用 Bearer token 鉴权' : '服务端当前未启用鉴权' }}
          </span>
        </div>
        <WlBadge :variant="status?.authEnabled ? 'info' : 'neutral'" dot>
          {{ status?.authEnabled ? '已启用' : '未启用' }}
        </WlBadge>
      </div>

      <div class="wl-field">
        <label class="wl-field-label">WASMLINE_UI_TOKEN</label>
        <WlPasswordInput
          v-model="token"
          placeholder="输入服务端 --token 或 WASMLINE_UI_TOKEN"
          aria-label="WASMLINE_UI_TOKEN"
          @enter="saveToken"
        />
        <span class="wl-field-hint">仅保存在当前浏览器 localStorage，请求时通过 Authorization: Bearer 携带。</span>
      </div>

      <div class="wl-btn-row">
        <WlButton variant="primary" icon="check" @click="saveToken">保存 token</WlButton>
        <WlButton variant="text" :disabled="!token" @click="clearToken">清除</WlButton>
      </div>

      <div class="wl-divider"></div>

      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h2 class="wl-section-title">默认构建参数</h2>
          <span class="wl-section-sub">保存到服务端作为新建构建的默认预设</span>
        </div>
      </div>

      <div class="wl-form-grid">
        <div class="wl-field">
          <label class="wl-field-label">默认 generations</label>
          <WlInput v-model="defaultGenerations" placeholder="current" :disabled="savingUi" />
        </div>
        <div class="wl-field">
          <label class="wl-field-label">默认 targets</label>
          <WlInput v-model="defaultTargets" placeholder="pulley64, x86_64-linux" :disabled="savingUi" />
        </div>
        <div class="wl-field wl-span-2">
          <WlSwitch
            v-model="autoDownload"
            label="默认自动下载缺失编译器"
            description="提交构建任务时若目标编译器未缓存，自动从 catalog 源下载安装"
            :disabled="savingUi"
          />
        </div>
      </div>

      <div>
        <WlButton variant="tonal" icon="check" :loading="savingUi" @click="saveUi">
          保存界面配置到服务端
        </WlButton>
      </div>
    </section>
  </div>

  <div v-if="loading && !settings" class="wl-grid-2">
    <WlSkeleton variant="card" :count="5" />
    <WlSkeleton variant="card" :count="5" />
  </div>

  <Transition name="wl-page" mode="out-in">
    <div v-if="settings" key="settings-info" class="wl-grid-2">
      <section class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h2 class="wl-section-title">服务信息</h2>
            <span class="wl-section-sub">wasmline-ui {{ settings.service?.version }}</span>
          </div>
        </div>
        <dl class="wl-kv">
          <dt>buildHost</dt><dd>{{ settings.service?.buildHost || '—' }}</dd>
          <dt>离线模式</dt><dd>{{ settings.service?.offline ? '是（禁止下载编译器）' : '否' }}</dd>
          <dt>认证状态</dt><dd>{{ settings.service?.authEnabled ? '已启用' : '未启用' }}</dd>
          <dt>签名密钥</dt><dd>{{ settings.service?.signingConfigured ? '已配置（仅服务端持有）' : '未配置，/api/wlm/sign 不可用' }}</dd>
          <dt>可信公钥数</dt><dd>{{ settings.service?.trustedKeyCount ?? 0 }}</dd>
          <dt>Wasmline 版本</dt><dd>{{ status?.catalog?.currentWasmlineVersion || '—' }}</dd>
          <dt>Profile / Generation</dt><dd>{{ status?.catalog?.profiles ?? '—' }} / {{ status?.catalog?.generations ?? '—' }}</dd>
        </dl>
      </section>

      <section class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h2 class="wl-section-title">路径与缓存</h2>
            <span class="wl-section-sub">服务端工作目录与磁盘占用</span>
          </div>
        </div>
        <dl class="wl-kv">
          <dt>WASMLINE_HOME</dt><dd class="wl-mono">{{ settings.paths?.wasmlineHome || '—' }}</dd>
          <dt>dataDir</dt><dd class="wl-mono">{{ settings.paths?.dataDir || '—' }}</dd>
          <dt>cacheDir</dt><dd class="wl-mono">{{ settings.paths?.cacheDir || '—' }}</dd>
          <dt>artifactsDir</dt><dd class="wl-mono">{{ settings.paths?.artifactsDir || '—' }}</dd>
          <dt>packagesDir</dt><dd class="wl-mono">{{ settings.paths?.packagesDir || '—' }}</dd>
          <dt>编译器缓存占用</dt><dd>{{ formatBytes(status?.compilers?.cacheBytes) }}</dd>
          <dt>产物磁盘占用</dt><dd>{{ formatBytes(status?.artifacts?.bytesOnDisk) }}</dd>
        </dl>
      </section>
    </div>

    <WlEmptyState
      v-else-if="!loading"
      key="settings-empty"
      compact
      icon="settings"
      title="暂未获取到服务端运行信息"
      description="检查后端服务是否在线，或点击右上角刷新重试。"
    />
  </Transition>
</template>
