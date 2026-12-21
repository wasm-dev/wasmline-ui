<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { WlBadge, WlButton, WlCheckGroup, WlCheckbox, WlErrorState, WlFileDropzone, WlInput,
  WlNumberInput, WlPageHeader, WlSelect, WlTable, WlVerticalTabs, type TableColumn } from '../components/ui'
import { api } from '../api/services'
import { useAsyncTask } from '../composables/useAsyncTask'
import { usePolling } from '../composables/usePolling'
import { useBuildForm } from '../features/builds/useBuildForm'
import { useToastStore } from '../stores/toast'
import { BACKEND_OPTIONS, isActiveBuild, statusLabel, statusVariant, TARGET_OPTIONS } from '../utils/build'
import { formatBytes, formatTime, shortHash } from '../utils/format'

const router = useRouter()
const toast = useToastStore()
const activeTab = ref('create')
const resource = useAsyncTask((signal) => api.builds.list(signal))
const jobs = computed(() => resource.data.value?.jobs || [])
const loading = resource.pending
const activeCount = computed(() => jobs.value.filter((job) => isActiveBuild(job.status)).length)
const form = useBuildForm()
const { file, executionModel, invocationProtocol, exportName, generations, targets, backends,
  autoDownload, publishRawWasm, maxParallel, protocolOptions, setModel, setProtocol, submitting } = form
const error = computed(() => form.error.value || resource.error.value)
const defaultsError = form.defaults.error
const tabItems = computed(() => [
  { id: 'create', label: '新建构建', icon: 'plus' }, { id: 'history', label: '任务记录', icon: 'jobs', count: jobs.value.length },
])
const columns: TableColumn[] = [
  { key: 'status', label: '状态', sortable: true, format: (value) => statusLabel(value) },
  { key: 'inputName', label: '输入文件', sortable: true },
  { key: 'inputSize', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'createdAt', label: '创建时间', sortable: true, format: (value) => formatTime(value) },
  { key: 'request', label: '配置', format: (value) => `${value?.executionModel || 'CORE_WASM'} / ${(value?.generations || []).join(', ') || 'current'}` },
  { key: 'id', label: '任务 ID', mono: true, format: (value) => shortHash(value, 12) },
]
function loadJobs() { return resource.run() }
async function submit() {
  const result = await form.submit()
  if (result.ok) { toast.show('构建任务已提交，等待编译'); await router.push(`/builds/${result.value.id}`) }
}
onMounted(loadJobs)
usePolling(loadJobs, 3000, () => activeCount.value > 0 && !loading.value)
</script>

<template>
  <WlPageHeader eyebrow="Build Center" title="构建中心" description="上传 Wasm，选择执行契约与编译目标。任务提交后可查看日志、下载 AOT 产物并签名。">
    <template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" @click="loadJobs">刷新任务</WlButton></template>
  </WlPageHeader>
  <WlErrorState v-if="error" title="构建请求失败" :message="error" :show-retry="!!resource.error.value" @retry="loadJobs" />
  <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-builds-tabs-collapsed" aria-label="构建中心视图">
    <template v-if="activeTab === 'create'">
      <section class="wl-card wl-card-spaced">
        <div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">配置新的构建任务</h2><p class="wl-section-sub">文件 → 执行契约 → 编译目标</p></div><WlBadge variant="neutral">{{ targets.length || '默认' }} 个目标</WlBadge></div>
        <div v-if="defaultsError" class="wl-info-box">无法读取已保存的默认参数，当前使用页面中的配置。{{ defaultsError }}</div>
        <div class="wl-form-section">
          <span class="wl-form-section-title">1. 输入文件</span>
          <WlFileDropzone v-model="file" accept=".wasm" icon="upload" title="选择或拖放 .wasm / component.wasm"
            hint="服务端检查模块格式和上传大小" :disabled="submitting" @reject="toast.show" />
        </div>
        <div class="wl-form-section">
          <span class="wl-form-section-title">2. 执行契约</span>
          <div class="wl-form-grid">
            <div class="wl-field"><label class="wl-field-label">执行模型</label><WlSelect :model-value="executionModel" :options="['CORE_WASM', 'COMPONENT_MODEL']" aria-label="执行模型" :disabled="submitting" @update:model-value="setModel" /></div>
            <div class="wl-field"><label class="wl-field-label">调用协议</label><WlSelect :model-value="invocationProtocol" :options="protocolOptions" aria-label="调用协议" :disabled="submitting" @update:model-value="setProtocol" /></div>
            <div class="wl-field"><label class="wl-field-label">导出名（可选）</label><WlInput v-model="exportName" aria-label="导出名" placeholder="例如 run / service" clearable :disabled="submitting" /></div>
            <div class="wl-field"><label class="wl-field-label">AOT generations</label><WlInput v-model="generations" aria-label="AOT generations" placeholder="current 或 current, latest" :disabled="submitting" /></div>
          </div>
          <p class="wl-field-hint">Generation 和 Profile 由服务端 catalog 解析；不会修改已发布的兼容历史。</p>
        </div>
        <div class="wl-form-section">
          <span class="wl-form-section-title">3. 编译目标与选项</span>
          <div class="wl-field"><label class="wl-field-label">目标平台 · 已选 {{ targets.length }}</label><WlCheckGroup v-model="targets" :options="TARGET_OPTIONS" :disabled="submitting" aria-label="目标平台" /></div>
          <div class="wl-field"><label class="wl-field-label">Backend · 已选 {{ backends.length }}</label><WlCheckGroup v-model="backends" :options="BACKEND_OPTIONS" :disabled="submitting" aria-label="Backend" /></div>
          <p v-if="!targets.length || !backends.length" class="wl-info-box">未选择的目标或 Backend 将使用服务端默认集合，而不是跳过编译。</p>
          <div class="wl-form-grid">
            <div class="wl-field"><label class="wl-field-label">单任务并发编译数</label><WlNumberInput v-model="maxParallel" :min="1" :max="16" :disabled="submitting" aria-label="单任务并发编译数" /></div>
            <div class="wl-field"><label class="wl-field-label">附加选项</label><div class="wl-stack"><WlCheckbox v-model="autoDownload" label="自动下载缺失编译器" :disabled="submitting" /><WlCheckbox v-model="publishRawWasm" label="同时发布原始 Wasm" :disabled="submitting" /></div></div>
          </div>
        </div>
        <div class="wl-form-actions"><p>编译参数由服务端固定。提交成功仅表示任务已进入队列。</p><WlButton variant="primary" icon="build" :loading="submitting" :disabled="!file" @click="submit">{{ submitting ? '正在提交…' : '提交构建' }}</WlButton></div>
      </section>
    </template>
    <section v-else class="wl-card wl-card-spaced">
      <div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">构建任务</h2><p class="wl-section-sub">{{ jobs.length }} 条记录 · {{ activeCount }} 个活跃任务</p></div><WlBadge v-if="activeCount" variant="info" dot>自动刷新</WlBadge></div>
      <WlTable :columns="columns" :rows="jobs" row-key="id" :loading="loading" searchable search-placeholder="搜索任务、状态或输入文件" :page-size="15" clickable-rows aria-label="构建任务"
        empty-icon="build" empty-text="还没有构建任务" empty-description="选择文件并提交任务后，可在这里查看执行状态。" @row-click="(row) => router.push(`/builds/${row.id}`)">
        <template #cell-status="{ row }"><WlBadge :variant="statusVariant(row.status)" dot>{{ statusLabel(row.status) }}</WlBadge></template>
        <template #empty-action><WlButton variant="primary" size="sm" icon="plus" @click="activeTab = 'create'">新建构建</WlButton></template>
      </WlTable>
    </section>
  </WlVerticalTabs>
</template>
