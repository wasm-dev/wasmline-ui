<script setup lang="ts">
import { computed } from 'vue'
import {
  WlBadge,
  WlChartCard,
  WlEmptyState,
  WlErrorState,
  WlKpiCard,
  WlTable,
  type TableColumn,
} from './ui'
import { formatBytes, shortHash } from '../utils/format'
import { useThemeStore } from '../stores/theme'

const props = defineProps<{ report: Record<string, any> | null }>()
const theme = useThemeStore()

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

const signatureBadge = computed<{ text: string; variant: 'success' | 'error' | 'warning' | 'neutral' }>(() => {
  const status = signature.value?.status
  if (status === 'valid') return { text: '签名有效', variant: 'success' }
  if (status === 'invalid') return { text: '签名无效', variant: 'error' }
  if (status === 'unknown_key') return { text: '未知公钥', variant: 'warning' }
  return { text: '未验证', variant: 'neutral' }
})

const targetColumns: TableColumn[] = [
  { key: 'format', label: '格式' },
  { key: 'label', label: '目标' },
  { key: 'variants', label: '变体数', format: (value: any[]) => String(value?.length || 0), align: 'right' },
  { key: 'profileIds', label: 'Profile IDs', format: (value: any[]) => (value || []).join(', '), mono: true },
  { key: 'sha256', label: 'SHA-256', format: (value: string) => shortHash(value, 20), mono: true },
  { key: 'sizeBytes', label: '大小', format: (value: number) => formatBytes(value), align: 'right', sortable: true },
  { key: 'compatible', label: '兼容性' },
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

const compositionParts = computed(() => {
  const c = composition.value
  if (!c) return []
  return [
    { name: '产物', value: c.artifactBytes || 0 },
    { name: 'Manifest', value: c.payloadBytes || 0 },
    { name: '签名', value: c.signatureBytes || 0 },
    { name: '其他', value: c.otherBytes || 0 },
  ].filter((item) => item.value > 0)
})

const compositionOption = computed(() => ({
  tooltip: { trigger: 'item', formatter: '{b}: {c} ({d}%)' },
  legend: { bottom: 0, left: 'center', itemGap: 12 },
  title: {
    text: formatBytes(props.report?.sizeBytes || 0),
    subtext: '文件大小',
    left: 'center',
    top: '27%',
    textAlign: 'center',
    textStyle: { fontSize: 16, fontWeight: 700, color: theme.scheme.onSurface || undefined },
    subtextStyle: { fontSize: 10, color: theme.scheme.onSurfaceVariant || undefined },
  },
  series: [
    {
      type: 'pie',
      radius: ['52%', '74%'],
      center: ['50%', '43%'],
      label: { show: false },
      labelLine: { show: false },
      data: compositionParts.value,
    },
  ],
}))

const sizeBarOption = computed(() => {
  const artifacts = composition.value?.artifacts || []
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' }, valueFormatter: (value: number) => formatBytes(value) },
    grid: { left: 8, right: 20, top: 8, bottom: 8, containLabel: true },
    xAxis: { type: 'value', axisLabel: { formatter: (value: number) => formatBytes(value) }, splitNumber: 3 },
    yAxis: {
      type: 'category',
      data: artifacts.map((item: any) => shortHash(item.sha256, 10)),
      axisLabel: { fontSize: 11, width: 96, overflow: 'truncate' },
    },
    series: [{ type: 'bar', data: artifacts.map((item: any) => item.sizeBytes), barMaxWidth: 16 }],
  }
})
</script>

<template>
  <Transition name="wl-page" mode="out-in">
    <WlEmptyState
      v-if="!report"
      key="empty"
      icon="manifest"
      title="尚未解析 manifest.wlm"
      description="上传本地 manifest.wlm 或填写 GitHub Release 地址，即可查看元数据、Ed25519 签名、产物组成与兼容矩阵。"
    />
    <div v-else :key="report.sha256 || 'report'" class="wl-stack-lg">
      <WlErrorState v-if="report.error" title="解析告警" :message="report.error" :show-retry="false" />

      <div class="wl-kpi-grid">
        <WlKpiCard label="文件大小" icon="file" :value="formatBytes(report.sizeBytes)" :sub="shortHash(report.sha256, 20)" />
        <WlKpiCard
          label="签名状态"
          icon="shield"
          :sub="`${signature?.algorithm || '未知算法'} · format v${signature?.formatVersion ?? '—'}`"
        >
          <template #value>
            <WlBadge :variant="signatureBadge.variant" dot>{{ signatureBadge.text }}</WlBadge>
          </template>
        </WlKpiCard>
        <WlKpiCard
          label="Profile 覆盖"
          icon="layers"
          :value="`${compatible.known} / ${compatible.known + compatible.unknown}`"
          :sub="`已知 ${compatible.known} · 未知 ${compatible.unknown}`"
        />
        <WlKpiCard
          label="产物数量 / 总大小"
          icon="package"
          :value="composition?.artifactCount ?? 0"
          :sub="formatBytes(composition?.artifactBytes)"
        />
        <WlKpiCard
          label="校验结果"
          icon="check"
          :sub="report.validationError || report.error || 'envelope 与 manifest 结构合法'"
        >
          <template #value>
            <WlBadge :variant="report.valid ? 'success' : 'error'" dot>
              {{ report.valid ? '有效' : '无效' }}
            </WlBadge>
          </template>
        </WlKpiCard>
      </div>

      <div class="wl-grid-2">
        <section class="wl-card wl-card-spaced">
          <div class="wl-section-head">
            <div class="wl-section-head-main">
              <h2 class="wl-section-title">Manifest 元数据</h2>
              <span class="wl-section-sub">{{ report.manifest?.pluginId || '未声明 pluginId' }}</span>
            </div>
          </div>
          <dl v-if="report.manifest" class="wl-kv">
            <dt>pluginId</dt><dd>{{ report.manifest.pluginId }}</dd>
            <dt>版本 / versionCode</dt><dd>{{ report.manifest.version }} · {{ report.manifest.versionCode }}</dd>
            <dt>显示名称</dt><dd>{{ report.manifest.displayName || '—' }}</dd>
            <dt>作者</dt><dd>{{ report.manifest.author || '—' }}</dd>
            <dt>描述</dt><dd>{{ report.manifest.description || '—' }}</dd>
            <dt>构建时间</dt><dd>{{ report.manifest.buildTimestamp ? new Date(report.manifest.buildTimestamp).toLocaleString() : '—' }}</dd>
            <dt>执行契约</dt><dd>{{ formatExecution(report.runtimeContract) }}</dd>
            <dt>签名公钥 ID</dt><dd class="wl-mono">{{ signature?.publicKeyId || '—' }}</dd>
            <dt>签名信封</dt><dd>{{ signature?.status || '—' }} · {{ formatBytes(signature?.envelopeSizeBytes) }}</dd>
          </dl>
          <WlEmptyState v-else compact icon="manifest" title="无 Manifest 内容" description="当前报告不包含可解析的 manifest 字段。" />
        </section>

        <div class="wl-stack">
          <WlChartCard
            title="大小组成"
            subtitle="envelope + artifacts"
            :option="compositionOption"
            :empty="compositionParts.length === 0"
            empty-title="暂无大小分布数据"
            height="230px"
            aria-label="wlm 大小组成"
          />
          <WlChartCard
            v-if="(composition?.artifacts || []).length > 0"
            title="单产物大小"
            subtitle="按产物摘要列出"
            :option="sizeBarOption"
            height="190px"
            aria-label="wlm 产物大小"
          />
        </div>
      </div>

      <section class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h2 class="wl-section-title">Profiles</h2>
            <span class="wl-section-sub">{{ (report.profiles || []).length }} 个</span>
          </div>
        </div>
        <WlTable
          :columns="profileColumns"
          :rows="report.profiles || []"
          row-key="id"
          empty-text="该 manifest 未声明 AOT profile"
          empty-description="此包可能仅包含纯 Wasm 产物或尚未绑定 AOT 兼容配置。"
        />
      </section>

      <section class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h2 class="wl-section-title">产物目标与变体</h2>
            <span class="wl-section-sub">{{ targetRows.length }} 个变体</span>
          </div>
        </div>
        <WlTable
          :columns="targetColumns"
          :rows="targetRows"
          searchable
          search-placeholder="搜索目标平台、格式或 SHA-256"
          empty-text="该 manifest 未声明产物目标"
          empty-description="manifest 中未找到可用的 target variants 记录。"
        >
          <template #cell-compatible="{ row }">
            <WlBadge :variant="row.compatible ? 'success' : 'warning'" dot>
              {{ row.compatible ? '可兼容' : '未知 Profile' }}
            </WlBadge>
          </template>
        </WlTable>
      </section>
    </div>
  </Transition>
</template>
