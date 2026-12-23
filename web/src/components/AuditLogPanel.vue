<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { WlBadge, WlButton, WlErrorState, WlSelect, WlTable, type TableColumn } from './ui'
import { api } from '../api/services'
import { useAsyncTask } from '../composables/useAsyncTask'
import { formatTime, shortHash, triggerDownload } from '../utils/format'
import { t } from '../i18n'

const resourceFilter = ref('')
const task = useAsyncTask((signal, resourceType: string) =>
  api.audit.list({ resourceType: resourceType || undefined, limit: 200 }, signal),
)

const entries = computed(() => task.data.value?.entries || [])
const resourceOptions = computed(() => [
  { label: t('全部资源', 'All resources'), value: '' },
  { label: 'job', value: 'job' },
  { label: 'artifact', value: 'artifact' },
  { label: 'package', value: 'package' },
  { label: 'key', value: 'key' },
  { label: 'preset', value: 'preset' },
  { label: 'webhook', value: 'webhook' },
  { label: 'storage', value: 'storage' },
  { label: 'settings', value: 'settings' },
])

const columns = computed<TableColumn[]>(() => [
  { key: 'timestamp', label: t('时间', 'Timestamp'), compact: true, sortable: true, format: (v) => formatTime(v) },
  { key: 'action', label: t('操作', 'Action'), sortable: true, compact: true },
  { key: 'resourceType', label: t('资源类型', 'Resource'), compact: true },
  { key: 'resourceId', label: t('资源 ID', 'Resource ID'), mono: true, format: (v) => v ? shortHash(String(v), 18) : '—' },
  { key: 'status', label: t('状态', 'Status'), compact: true },
  { key: 'detail', label: t('详情', 'Detail'), format: (v) => v ? JSON.stringify(v) : '—' },
])

function load() {
  return task.run(resourceFilter.value)
}

function exportJson() {
  const blob = new Blob([JSON.stringify(entries.value, null, 2)], { type: 'application/json' })
  triggerDownload(blob, `wasmline-audit-${new Date().toISOString().slice(0, 10)}.json`)
}

onMounted(load)
</script>

<template>
  <WlErrorState v-if="task.error.value" :title="t('审计日志加载失败', 'Failed to load audit log')" :message="task.error.value" @retry="load" />
  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('操作审计日志', 'Audit log') }}</h2>
        <span class="wl-section-sub">{{ t('记录构建、签名、删除、密钥、Webhook、维护清理与配置变更操作。', 'Records build, signing, deletion, key, webhook, maintenance cleanup, and settings mutations.') }}</span>
      </div>
      <div class="wl-btn-row-tight">
        <WlSelect :model-value="resourceFilter" :options="resourceOptions" @update:model-value="(v) => { resourceFilter = String(v); load() }" />
        <WlButton variant="outlined" size="sm" icon="download" :disabled="!entries.length" @click="exportJson">{{ t('导出 JSON', 'Export JSON') }}</WlButton>
        <WlButton variant="outlined" size="sm" icon="refresh" :loading="task.pending.value" @click="load">{{ t('刷新', 'Refresh') }}</WlButton>
      </div>
    </div>
    <WlTable
      :columns="columns"
      :rows="entries"
      row-key="id"
      :loading="task.pending.value"
      searchable
      :search-fields="['action', 'resourceType', 'resourceId', 'detail']"
      :page-size="20"
      :empty-text="t('暂无审计记录', 'No audit entries yet')"
    >
      <template #cell-action="{ row }"><WlBadge variant="neutral">{{ row.action }}</WlBadge></template>
      <template #cell-status="{ row }"><WlBadge :variant="row.status === 'ok' ? 'success' : 'error'" dot>{{ row.status }}</WlBadge></template>
    </WlTable>
  </section>
</template>
