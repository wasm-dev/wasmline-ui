<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { getJson, putJson } from '../api/client'
import WlReveal from '../components/WlReveal.vue'
import { PRESETS, schemeFor, useThemeStore } from '../stores/theme'
import { useToastStore } from '../stores/toast'
import { formatBytes } from '../utils/format'

const theme = useThemeStore()
const toast = useToastStore()
const loading = ref(false)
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
    if (ui.defaultTargets) defaultTargets.value = ui.defaultTargets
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

async function saveUi() {
  try {
    await putJson('/api/settings', {
      defaultGenerations: defaultGenerations.value.trim(),
      defaultTargets: defaultTargets.value.split(',').map((item) => item.trim()).filter(Boolean),
      autoDownload: autoDownload.value,
    })
    toast.show('设置已保存')
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  }
}

function pickPalette(id: string, event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  theme.setAppearance(id, theme.tone, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}

onMounted(load)
</script>

<template>
  <div class="wl-page-head">
    <div>
      <div class="wl-section-index">Settings</div>
      <h1 class="wl-page-title">设置</h1>
      <p class="wl-section-desc">管理界面主题、认证 token、默认构建参数并查看服务端路径与签名/离线配置。</p>
    </div>
    <button class="wl-btn wl-btn-outlined" type="button" :disabled="loading" @click="load"><span v-if="loading" class="wl-spinner"></span>刷新</button>
  </div>
  <WlReveal :show="!!error"><div class="wl-alert">{{ error }}</div></WlReveal>

  <div class="wl-grid-2">
    <div class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>外观与主题</span><span class="wl-card-sub">{{ theme.paletteMeta(theme.palette).zh }} · {{ theme.tone === 'dark' ? '夜间' : '日间' }}</span></div>
      <div class="wl-row">
        <button class="wl-btn wl-btn-tonal" type="button" @click="theme.toggleTone()">切换昼夜</button>
        <span class="wl-card-sub">当前配色 {{ theme.palette }}</span>
      </div>
      <div class="wl-grid-3" style="grid-template-columns: repeat(3, minmax(0, 1fr));">
        <button v-for="preset in PRESETS" :key="preset.id" class="wl-card" type="button" :style="{ background: schemeFor(preset.id, theme.tone === 'dark').surface, borderColor: theme.palette === preset.id ? schemeFor(preset.id, theme.tone === 'dark').primary : undefined, cursor: 'pointer', padding: '10px' }" @click="pickPalette(preset.id, $event)">
          <div class="wl-row" style="gap: 4px;">
            <span style="width: 14px; height: 14px; border-radius: 50%; display: inline-block;" :style="{ background: schemeFor(preset.id, theme.tone === 'dark').primary }"></span>
            <span style="width: 14px; height: 14px; border-radius: 50%; display: inline-block;" :style="{ background: schemeFor(preset.id, theme.tone === 'dark').tertiary }"></span>
            <span style="width: 14px; height: 14px; border-radius: 50%; display: inline-block;" :style="{ background: schemeFor(preset.id, theme.tone === 'dark').secondary }"></span>
          </div>
          <div style="font-size: 12px; margin-top: 6px; color: schemeFor(preset.id, theme.tone === 'dark').onSurface;">{{ preset.zh }} · {{ preset.en }}</div>
        </button>
      </div>
      <div class="wl-info-box">全部文本使用寒蝉半圆体；主题切换复刻 450ms 软边圆形 View Transition，并在不支持时使用圆形过渡回退。</div>
    </div>

    <div class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>API 认证</span><span class="wl-card-sub">{{ status?.authEnabled ? '服务端已启用 Bearer token' : '服务端当前未启用认证' }}</span></div>
      <div class="wl-field">
        <label>WASMLINE_UI_TOKEN</label>
        <input v-model="token" class="wl-input" type="password" autocomplete="off" placeholder="输入服务端 --token 或 WASMLINE_UI_TOKEN" />
        <span class="wl-hint">仅保存在当前浏览器 localStorage，请求时作为 Authorization: Bearer 发送。</span>
      </div>
      <div class="wl-btn-row">
        <button class="wl-btn wl-btn-primary" type="button" @click="saveToken">保存 token</button>
        <button class="wl-btn wl-btn-text" type="button" @click="token = ''; saveToken()">清除</button>
      </div>
      <div class="wl-divider"></div>
      <div class="wl-card-title" style="margin: 0;"><span>默认构建参数</span></div>
      <div class="wl-form-grid">
        <div class="wl-field"><label>默认 generations</label><input v-model="defaultGenerations" class="wl-input" placeholder="current" /></div>
        <div class="wl-field"><label>默认 targets</label><input v-model="defaultTargets" class="wl-input" placeholder="pulley64, x86_64-linux" /></div>
        <div class="wl-field wl-span-2"><label class="wl-check-chip" style="width: fit-content;"><input v-model="autoDownload" type="checkbox" />默认自动下载缺失编译器</label></div>
      </div>
      <button class="wl-btn wl-btn-tonal" type="button" @click="saveUi">保存界面配置到服务端</button>
    </div>
  </div>

  <WlReveal :show="!!settings">
  <div v-if="settings" class="wl-grid-2">
    <div class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>服务信息</span><span class="wl-card-sub">wasmline-ui {{ settings.service.version }}</span></div>
      <dl class="wl-kv">
        <dt>buildHost</dt><dd>{{ settings.service.buildHost }}</dd>
        <dt>离线模式</dt><dd>{{ settings.service.offline ? '是（禁止下载编译器）' : '否' }}</dd>
        <dt>认证</dt><dd>{{ settings.service.authEnabled ? '已启用' : '未启用' }}</dd>
        <dt>签名密钥</dt><dd>{{ settings.service.signingConfigured ? '已配置（仅服务端持有）' : '未配置，/api/wlm/sign 不可用' }}</dd>
        <dt>可信公钥数</dt><dd>{{ settings.service.trustedKeyCount }}</dd>
        <dt>Wasmline 版本</dt><dd>{{ status?.catalog?.currentWasmlineVersion || '—' }}</dd>
        <dt>Profile / Generation</dt><dd>{{ status?.catalog?.profiles ?? '—' }} / {{ status?.catalog?.generations ?? '—' }}</dd>
      </dl>
    </div>
    <div class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>路径与缓存</span></div>
      <dl class="wl-kv">
        <dt>WASMLINE_HOME</dt><dd class="wl-break">{{ settings.paths.wasmlineHome }}</dd>
        <dt>dataDir</dt><dd class="wl-break">{{ settings.paths.dataDir }}</dd>
        <dt>cacheDir</dt><dd class="wl-break">{{ settings.paths.cacheDir }}</dd>
        <dt>artifactsDir</dt><dd class="wl-break">{{ settings.paths.artifactsDir }}</dd>
        <dt>packagesDir</dt><dd class="wl-break">{{ settings.paths.packagesDir }}</dd>
        <dt>编译器缓存占用</dt><dd>{{ formatBytes(status?.compilers?.cacheBytes) }}</dd>
        <dt>产物磁盘占用</dt><dd>{{ formatBytes(status?.artifacts?.bytesOnDisk) }}</dd>
      </dl>
    </div>
  </div>
  </WlReveal>
</template>
