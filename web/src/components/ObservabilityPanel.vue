<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { WlBadge, WlButton, WlErrorState, WlKpiCard, WlSelect } from './ui'
import { api } from '../api/services'
import { useAsyncTask } from '../composables/useAsyncTask'
import { useClipboard } from '../composables/useClipboard'
import { formatBytes } from '../utils/format'
import { t } from '../i18n'

const copy = useClipboard()
const lineCount = ref('150')
const metricsTask = useAsyncTask((signal) => api.metrics(signal))
const logsTask = useAsyncTask((signal, lines: number) => api.service.logs(lines, signal))

const metrics = computed(() => metricsTask.data.value)
const logs = computed(() => logsTask.data.value)
const error = computed(() => [metricsTask.error.value, logsTask.error.value].filter(Boolean).join('\n'))
const lineOptions = [
  { label: '100', value: '100' },
  { label: '150', value: '150' },
  { label: '300', value: '300' },
  { label: '500', value: '500' },
]

function formatUptime(seconds: number): string {
  const d = Math.floor(seconds / 86400)
  const h = Math.floor((seconds % 86400) / 3600)
  const m = Math.floor((seconds % 3600) / 60)
  if (d > 0) return `${d}d ${h}h ${m}m`
  if (h > 0) return `${h}h ${m}m`
  return `${m}m ${seconds % 60}s`
}

async function load() {
  await Promise.all([metricsTask.run(), logsTask.run(Number(lineCount.value) || 150)])
}

onMounted(load)
</script>

<template>
  <WlErrorState v-if="error" :title="t('指标或日志读取失败', 'Failed to load metrics or logs')" :message="error" @retry="load" />

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('实时运行指标', 'Runtime metrics') }}</h2>
        <span class="wl-section-sub">{{ t('同时提供 Prometheus 文本暴露端点 /api/metrics?format=prometheus', 'Also exposed in Prometheus format at /api/metrics?format=prometheus') }}</span>
      </div>
      <div class="wl-btn-row-tight">
        <WlButton variant="text" size="sm" icon="copy" @click="copy('/api/metrics?format=prometheus', 'Prometheus endpoint')">Prometheus URL</WlButton>
        <WlButton variant="outlined" size="sm" icon="refresh" :loading="metricsTask.pending.value" @click="load">{{ t('刷新', 'Refresh') }}</WlButton>
      </div>
    </div>
    <div v-if="metrics" class="wl-kpi-grid wl-kpi-grid-3">
      <WlKpiCard :label="t('运行时长', 'Uptime')" icon="clock" :value="formatUptime(metrics.uptimeSeconds)" :sub="`PID ${metrics.pid} · v${metrics.version}`" />
      <WlKpiCard :label="t('进程常驻内存 (RSS)', 'Process RSS')" icon="server" :value="metrics.rssBytes != null ? formatBytes(metrics.rssBytes) : '—'" :sub="`${metrics.activeSlots} / ${metrics.maxConcurrentJobs} ${t('编译槽位', 'build slots')}`" />
      <WlKpiCard :label="t('AOT 缓存命中', 'AOT cache hits')" icon="sparkles" :value="metrics.aotCacheHits" :sub="t('本次启动以来复用已验证产物次数', 'Verified artifact reuses since startup')" />
      <WlKpiCard :label="t('构建成功率', 'Build jobs')" icon="jobs" :value="`${metrics.jobs.succeeded} / ${metrics.jobs.total}`" :sub="t(`失败 ${metrics.jobs.failed} · 活跃 ${metrics.jobs.active}`, `Failed ${metrics.jobs.failed} · Active ${metrics.jobs.active}`)" />
      <WlKpiCard :label="t('产物磁盘占用', 'Artifacts on disk')" icon="package" :value="formatBytes(metrics.artifacts.bytesOnDisk)" :sub="`${metrics.artifacts.count} ${t('件产物', 'artifacts')} · ${metrics.packages} ${t('签名包', 'packages')}`" />
      <WlKpiCard :label="t('编译器缓存', 'Compiler cache')" icon="database" :value="formatBytes(metrics.compilerCacheBytes)" :sub="`${metrics.analyses.count} ${t('条分析缓存', 'cached analyses')}`" />
    </div>
  </section>

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('后台服务日志', 'Daemon service logs') }}</h2>
        <span class="wl-section-sub">{{ logs?.source || 'journalctl / launchd' }}</span>
      </div>
      <div class="wl-btn-row-tight">
        <WlSelect :model-value="lineCount" :options="lineOptions" @update:model-value="(v) => { lineCount = String(v); logsTask.run(Number(lineCount)) }" />
        <WlButton variant="text" size="sm" icon="copy" :disabled="!logs?.lines.length" @click="copy(logs!.lines.join('\n'), t('服务日志', 'Service logs'))">{{ t('复制日志', 'Copy logs') }}</WlButton>
        <WlButton variant="outlined" size="sm" icon="refresh" :loading="logsTask.pending.value" @click="logsTask.run(Number(lineCount))">{{ t('刷新日志', 'Reload logs') }}</WlButton>
      </div>
    </div>
    <div v-if="logs?.note" class="wl-info-box" style="margin-bottom: 12px;">
      <WlBadge :variant="logs.available ? 'info' : 'neutral'">{{ logs.source }}</WlBadge>
      {{ logs.note }}
    </div>
    <div class="wl-log" role="log" :aria-label="t('后台服务日志', 'Daemon service logs')">
      <template v-if="logs?.lines.length">{{ logs.lines.join('\n') }}</template>
      <div v-else class="wl-log-empty">{{ t('暂无可读取的后台服务日志', 'No daemon service logs available') }}</div>
    </div>
  </section>
</template>
