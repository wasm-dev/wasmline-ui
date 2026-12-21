<script setup lang="ts">
import { computed, ref } from 'vue'
import { WlBadge, WlChartCard, WlEmptyState, WlErrorState, WlKpiCard, WlTable, WlVerticalTabs, type TableColumn } from './ui'
import type { ManifestInspection, RuntimeContract } from '../api/types'
import { horizontalBars } from '../features/analysis/charts'
import { formatBytes, formatTime, shortHash } from '../utils/format'

const props = defineProps<{ report: ManifestInspection | null }>()
const activeTab = ref('metadata')
const signature = computed(() => props.report?.signature)
const composition = computed(() => props.report?.sizeComposition)
const known = computed(() => props.report?.compatibility?.knownProfileIds.length || 0)
const unknown = computed(() => props.report?.compatibility?.unknownProfileIds.length || 0)
const signatureBadge = computed(() => {
  const status = signature.value?.status
  return status === 'valid' ? { text: '签名有效', variant: 'success' as const } : status === 'invalid' ? { text: '签名无效', variant: 'error' as const } : status === 'unknown_key' ? { text: '未知公钥', variant: 'warning' as const } : { text: '未验证', variant: 'neutral' as const }
})
function formatExecution(contract?: RuntimeContract) {
  if (!contract) return '—'
  const models = ['CORE_WASM', 'COMPONENT_MODEL']
  const protocols = ['WASMLINE_SERVICE', 'COMPONENT_EXPORT', 'RAW_EXPORT']
  const model = typeof contract.executionModel === 'number' ? models[contract.executionModel] || contract.executionModel : contract.executionModel
  const protocol = typeof contract.invocationProtocol === 'number' ? protocols[contract.invocationProtocol] || contract.invocationProtocol : contract.invocationProtocol
  return `${model} / ${protocol}${contract.exportName ? ` · ${contract.exportName}` : ''}`
}
const targetRows = computed(() => (props.report?.targets || []).flatMap((target) => (target.variants || []).map((variant) => ({
  format: target.format, label: target.label, variants: target.variants, profileIds: variant.aotCompatibilityProfileIds,
  sha256: variant.sha256, sizeBytes: variant.sizeBytes, compatible: variant.compatible,
}))))
const profileColumns: TableColumn[] = [{ key: 'id', label: 'Profile ID', mono: true }, { key: 'artifactBackend', label: 'Backend' }, { key: 'wasmtimeVersion', label: 'Wasmtime' }, { key: 'wasmtimeDistributionVersion', label: 'Distribution' }, { key: 'known', label: 'Catalog', format: (value) => value ? '已知' : '未知' }]
const targetColumns: TableColumn[] = [{ key: 'format', label: '格式' }, { key: 'label', label: '目标' }, { key: 'variants', label: '变体数', align: 'right', format: (value) => String(value?.length || 0) }, { key: 'profileIds', label: 'Profile IDs', mono: true, format: (value) => (value || []).join(', ') }, { key: 'sha256', label: 'SHA-256', mono: true, format: (value) => shortHash(value, 20) }, { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) }, { key: 'compatible', label: '兼容性' }]
const tabItems = computed(() => [{ id: 'metadata', label: '元数据', icon: 'manifest' }, { id: 'profiles', label: 'Profiles', icon: 'shield', count: props.report?.profiles?.length || 0 }, { id: 'targets', label: '产物目标', icon: 'package', count: targetRows.value.length }, { id: 'size', label: '大小组成', icon: 'chart' }])
const compositionParts = computed(() => {
  const value = composition.value
  return value ? [{ name: '引用产物', value: value.artifactBytes }, { name: 'Manifest payload', value: value.payloadBytes }, { name: '签名', value: value.signatureBytes }, { name: '其他信封字段', value: value.otherBytes }].filter((part) => part.value > 0) : []
})
const compositionOption = computed(() => horizontalBars(compositionParts.value))
const artifactOption = computed(() => horizontalBars([...(composition.value?.artifacts || [])].sort((a, b) => b.sizeBytes - a.sizeBytes).map((artifact) => ({ name: shortHash(artifact.sha256, 12), value: artifact.sizeBytes }))))
</script>

<template>
  <WlEmptyState v-if="!report" icon="manifest" title="尚未解析 manifest.wlm" description="上传本地文件或解析 GitHub 地址后，查看元数据、签名、产物与兼容信息。" />
  <div v-else class="wl-stack-lg">
    <WlErrorState v-if="report.error || report.validationError" title="Manifest 检查告警" :message="report.error || report.validationError || ''" :show-retry="false" />
    <div class="wl-kpi-grid"><WlKpiCard label="Manifest 文件大小" icon="file" :value="formatBytes(report.sizeBytes)" :sub="shortHash(report.sha256, 24)" /><WlKpiCard label="签名状态" icon="shield" :sub="`${signature?.algorithm || '未知算法'} · format ${signature?.formatVersion ?? '—'}`"><template #value><WlBadge :variant="signatureBadge.variant" dot>{{ signatureBadge.text }}</WlBadge></template></WlKpiCard><WlKpiCard label="已知 / 声明 Profiles" icon="layers" :value="report.manifest ? `${known} / ${known + unknown}` : '—'" :sub="report.manifest ? `未知 ${unknown}` : 'Manifest 尚未解析'" /><WlKpiCard label="引用产物" icon="package" :value="composition ? composition.artifactCount : '—'" :sub="composition ? formatBytes(composition.artifactBytes) : '尚未解析产物'" /><WlKpiCard label="结构校验" icon="check" :sub="report.validationError || report.error || '信封与 Manifest 结构检查'"><template #value><WlBadge :variant="report.valid ? 'success' : 'error'" dot>{{ report.valid ? '有效' : '无效' }}</WlBadge></template></WlKpiCard></div>
    <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-report-tabs-collapsed" aria-label="Manifest 报告视图">
      <section v-if="activeTab === 'metadata'" class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">Manifest 元数据</h2><span class="wl-section-sub">{{ report.manifest?.pluginId || '未提供 pluginId' }}</span></div><dl v-if="report.manifest" class="wl-kv"><dt>pluginId</dt><dd>{{ report.manifest.pluginId }}</dd><dt>版本 / versionCode</dt><dd>{{ report.manifest.version }} · {{ report.manifest.versionCode }}</dd><dt>显示名称</dt><dd>{{ report.manifest.displayName || '—' }}</dd><dt>作者</dt><dd>{{ report.manifest.author || '—' }}</dd><dt>描述</dt><dd>{{ report.manifest.description || '—' }}</dd><dt>构建时间</dt><dd>{{ formatTime(report.manifest.buildTimestamp) }}</dd><dt>执行契约</dt><dd>{{ formatExecution(report.runtimeContract) }}</dd><dt>公钥 ID</dt><dd>{{ signature?.publicKeyId || '—' }}</dd><dt>信封大小</dt><dd>{{ formatBytes(signature?.envelopeSizeBytes) }}</dd></dl><WlEmptyState v-else compact icon="manifest" title="没有可解析的 Manifest 元数据" description="检查文件格式和上面的校验告警。" /></section>
      <section v-else-if="activeTab === 'profiles'" class="wl-card wl-card-spaced"><h2 class="wl-section-title">声明的 Profiles</h2><WlTable :columns="profileColumns" :rows="report.profiles || []" row-key="id" searchable :page-size="15" aria-label="Manifest Profiles" empty-text="没有声明 AOT Profiles" empty-description="包可能仅引用原始 Wasm。" /></section>
      <section v-else-if="activeTab === 'targets'" class="wl-card wl-card-spaced"><h2 class="wl-section-title">产物目标与变体</h2><WlTable :columns="targetColumns" :rows="targetRows" searchable :page-size="15" aria-label="Manifest 产物目标" search-placeholder="搜索目标、格式或 SHA-256" empty-text="没有声明产物目标"><template #cell-compatible="{ row }"><WlBadge :variant="row.compatible ? 'success' : 'warning'" dot>{{ row.compatible ? '已知 Profile' : '包含未知 Profile' }}</WlBadge></template></WlTable></section>
      <template v-else><p class="wl-info-box">引用产物是 Manifest 描述的外部文件，不包含在 .wlm 本体中；以下分别显示这些大小，不将它们当成 .wlm 文件占比。</p><WlChartCard title="Manifest 与引用产物大小" subtitle="按服务端报告的字节数列出" :option="compositionOption" :empty="!compositionParts.length" height="260px" unit="bytes" /><WlChartCard title="引用产物大小" subtitle="按大小降序" :option="artifactOption" :empty="!composition?.artifacts.length" height="300px" unit="bytes" /></template>
    </WlVerticalTabs>
  </div>
</template>
