<script setup lang="ts">
import { computed } from 'vue'
import WlChart from './WlChart.vue'
import WlDataTable, { type TableColumn } from './WlDataTable.vue'
import WlReveal from './WlReveal.vue'
import { formatBytes, formatPercent, shortHash } from '../utils/format'

const props = defineProps<{ report: Record<string, any> }>()

function formatExecution(contract: Record<string, any> | undefined): string {
  if (!contract) return '—'
  const models: Record<number, string> = { 0: 'CORE_WASM', 1: 'COMPONENT_MODEL' }
  const protocols: Record<number, string> = { 0: 'WASMLINE_SERVICE', 1: 'COMPONENT_EXPORT', 2: 'RAW_EXPORT' }
  const model = typeof contract.executionModel === 'number' ? models[contract.executionModel] : contract.executionModel
  const protocol = typeof contract.invocationProtocol === 'number' ? protocols[contract.invocationProtocol] : contract.invocationProtocol
  return `${model || '—'} / ${protocol || '—'}${contract.exportName ? ` · export ${contract.exportName}` : ''}`
}


const signature = computed(() => props.report?.signature || null)
const composition = computed(() => props.report?.sizeComposition || null)
const compatible = computed(() => {
  const known = props.report?.compatibility?.knownProfileIds?.length || 0
  const unknown = props.report?.compatibility?.unknownProfileIds?.length || 0
  return { known, unknown }
})

const statusBadge = computed(() => {
  const status = signature.value?.status
  if (status === 'valid') return { text: '签名有效', cls: 'wl-badge-success' }
  if (status === 'invalid') return { text: '签名无效', cls: 'wl-badge-error' }
  if (status === 'unknown_key') return { text: '未知公钥', cls: 'wl-badge-warning' }
  return { text: '未验证', cls: 'wl-badge-neutral' }
})

const targetColumns: TableColumn[] = [
  { key: 'format', label: 'Format' },
  { key: 'label', label: 'Target' },
  { key: 'variants', label: 'Variants', format: (value: any[]) => String(value?.length || 0), align: 'right' },
  { key: 'profileIds', label: 'Profile IDs', format: (value: any[]) => (value || []).join(', '), mono: true },
  { key: 'sha256', label: 'SHA-256', format: (value: string) => shortHash(value, 20), mono: true },
  { key: 'sizeBytes', label: 'Size', format: (value: number) => formatBytes(value), align: 'right' },
  { key: 'compatible', label: '兼容' },
]

const targetRows = computed(() => {
  const rows: Record<string, any>[] = []
  for (const target of props.report?.targets || []) {
    for (const variant of target.variants || []) {
      rows.push({
        format: target.format,
        label: target.label,
        variants: target.variants,
        profileIds: variant.aotCompatibilityProfileIds,
        sha256: variant.sha256,
        sizeBytes: variant.sizeBytes,
        compatible: variant.compatible,
      })
    }
  }
  return rows
})

const profileColumns: TableColumn[] = [
  { key: 'id', label: 'Profile ID', mono: true },
  { key: 'artifactBackend', label: 'Backend' },
  { key: 'wasmtimeVersion', label: 'Wasmtime' },
  { key: 'wasmtimeDistributionVersion', label: 'Distribution' },
  { key: 'known', label: 'Catalog', format: (value: boolean) => (value ? '已知' : '未知') },
]

const compositionOption = computed(() => {
  const c = composition.value
  if (!c) return {}
  return {
    tooltip: { trigger: 'item', valueFormatter: (value: number) => formatBytes(value) },
    legend: { bottom: 0, textStyle: { fontSize: 11 } },
    series: [
      {
        type: 'pie',
        radius: ['46%', '72%'],
        center: ['50%', '44%'],
        label: { formatter: '{b}\n{d}%', fontSize: 11 },
        data: [
          { name: 'Artifacts', value: c.artifactBytes || 0 },
          { name: 'Manifest', value: c.payloadBytes || 0 },
          { name: 'Signature', value: c.signatureBytes || 0 },
          { name: 'Other', value: c.otherBytes || 0 },
        ].filter((item) => item.value > 0),
      },
    ],
  }
})

const sizeBarOption = computed(() => {
  const c = composition.value
  const artifacts = c?.artifacts || []
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' } },
    grid: { left: 12, right: 18, top: 12, bottom: 28, containLabel: true },
    xAxis: { type: 'value', axisLabel: { formatter: (value: number) => formatBytes(value) } },
    yAxis: {
      type: 'category',
      data: artifacts.map((item: any) => shortHash(item.sha256, 10)),
      axisLabel: { fontSize: 11 },
    },
    series: [{ type: 'bar', data: artifacts.map((item: any) => item.sizeBytes), barMaxWidth: 18 }],
  }
})
</script>

<template>
  <div v-if="!report" class="wl-state-box">
    <div class="wl-state-title">尚未解析 manifest.wlm</div>
    <div class="wl-state-hint">上传 manifest.wlm 或填写 GitHub Release 地址查看元数据、签名、产物与兼容矩阵。</div>
  </div>
  <WlReveal :show="!!report">
  <div v-if="report" class="wl-stack wl-wlm-panel">
    <div v-if="report.error" class="wl-alert">{{ report.error }}</div>
    <div class="wl-kpi-grid">
      <div class="wl-kpi-card">
        <span class="wl-kpi-label">文件大小</span>
        <span class="wl-kpi-value">{{ formatBytes(report.sizeBytes) }}</span>
        <span class="wl-kpi-sub wl-mono">{{ shortHash(report.sha256, 20) }}</span>
      </div>
      <div class="wl-kpi-card">
        <span class="wl-kpi-label">签名状态</span>
        <span class="wl-kpi-value" style="font-size: 18px;"><span class="wl-badge" :class="statusBadge.cls">{{ statusBadge.text }}</span></span>
        <span class="wl-kpi-sub">{{ signature?.algorithm || '—' }} · format v{{ signature?.formatVersion ?? '—' }}</span>
      </div>
      <div class="wl-kpi-card">
        <span class="wl-kpi-label">Profile 覆盖</span>
        <span class="wl-kpi-value">{{ compatible.known }} / {{ compatible.known + compatible.unknown }}</span>
        <span class="wl-kpi-sub">已知 {{ compatible.known }} · 未知 {{ compatible.unknown }}</span>
      </div>
      <div class="wl-kpi-card">
        <span class="wl-kpi-label">产物数量 / 总大小</span>
        <span class="wl-kpi-value">{{ composition?.artifactCount ?? 0 }}</span>
        <span class="wl-kpi-sub">{{ formatBytes(composition?.artifactBytes) }}</span>
      </div>
      <div class="wl-kpi-card">
        <span class="wl-kpi-label">校验结果</span>
        <span class="wl-kpi-value" style="font-size: 18px;">
          <span class="wl-badge" :class="report.valid ? 'wl-badge-success' : 'wl-badge-error'">{{ report.valid ? '有效' : '无效' }}</span>
        </span>
        <span class="wl-kpi-sub">{{ report.validationError || report.error || 'envelope 与 manifest 结构合法' }}</span>
      </div>
    </div>

    <div class="wl-grid-2">
      <div class="wl-card wl-card-spaced">
        <div class="wl-card-title" style="margin: 0;"><span>Manifest 元数据</span><span class="wl-card-sub">{{ report.manifest?.pluginId || '—' }}</span></div>
        <dl class="wl-kv" v-if="report.manifest">
          <dt>pluginId</dt><dd>{{ report.manifest.pluginId }}</dd>
          <dt>version / versionCode</dt><dd>{{ report.manifest.version }} · {{ report.manifest.versionCode }}</dd>
          <dt>displayName</dt><dd>{{ report.manifest.displayName || '—' }}</dd>
          <dt>author</dt><dd>{{ report.manifest.author || '—' }}</dd>
          <dt>description</dt><dd>{{ report.manifest.description || '—' }}</dd>
          <dt>buildTimestamp</dt><dd>{{ report.manifest.buildTimestamp ? new Date(report.manifest.buildTimestamp).toLocaleString() : '—' }}</dd>
          <dt>runtimeContract</dt><dd>{{ formatExecution(report.runtimeContract) }}</dd>
          <dt>签名公钥 ID</dt><dd>{{ signature?.publicKeyId || '—' }}</dd>
          <dt>签名状态</dt><dd>{{ signature?.status || '—' }} · {{ formatBytes(signature?.envelopeSizeBytes) }}</dd>
        </dl>
        <div v-else class="wl-info-box">没有可展示的 manifest 内容。</div>
      </div>
      <div class="wl-card wl-card-spaced">
        <div class="wl-card-title" style="margin: 0;"><span>大小组成</span><span class="wl-card-sub">envelope + artifacts</span></div>
        <WlChart :option="compositionOption" height="240px" aria-label="wlm size composition" />
        <div v-if="(composition?.artifacts || []).length > 0">
          <WlChart :option="sizeBarOption" height="200px" aria-label="artifact sizes" />
        </div>
      </div>
    </div>

    <div class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>Profiles</span><span class="wl-card-sub">{{ (report.profiles || []).length }} 个</span></div>
      <WlDataTable :columns="profileColumns" :rows="report.profiles || []" row-key="id" empty-text="该 manifest 未声明 AOT profile" />
    </div>

    <div class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>Artifact Targets &amp; Variants</span><span class="wl-card-sub">{{ targetRows.length }} 个变体</span></div>
      <WlDataTable :columns="targetColumns" :rows="targetRows" searchable empty-text="该 manifest 未声明 artifact target">
        <template #cell-compatible="{ row }">
          <span class="wl-badge" :class="row.compatible ? 'wl-badge-success' : 'wl-badge-warning'">{{ row.compatible ? '可兼容' : '未知 Profile' }}</span>
        </template>
      </WlDataTable>
    </div>
  </div>
  </WlReveal>
</template>
