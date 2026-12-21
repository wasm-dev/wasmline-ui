<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { WlBadge, WlButton, WlCheckGroup, WlCheckbox, WlErrorState, WlFileDropzone, WlInput,
  WlNumberInput, WlPageHeader, WlSelect, WlTable, WlVerticalTabs, type TableColumn } from '../components/ui'
import AotGenerationSelector from '../components/AotGenerationSelector.vue'
import { api } from '../api/services'
import { useAsyncTask } from '../composables/useAsyncTask'
import { usePolling } from '../composables/usePolling'
import { useBuildForm } from '../features/builds/useBuildForm'
import { useToastStore } from '../stores/toast'
import { BACKEND_OPTIONS, isActiveBuild, statusLabel, statusVariant, TARGET_OPTIONS } from '../utils/build'
import { formatBytes, formatTime, shortHash } from '../utils/format'
import { t } from '../i18n'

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
  { id: 'create', label: t('新建构建', 'New build'), icon: 'plus' }, { id: 'history', label: t('任务记录', 'Job history'), icon: 'jobs', count: jobs.value.length },
])
const columns = computed<TableColumn[]>(() => [
  { key: 'status', label: t('状态', 'Status'), sortable: true, format: (value) => statusLabel(value) },
  { key: 'inputName', label: t('输入文件', 'Input file'), sortable: true },
  { key: 'inputSize', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'createdAt', label: t('创建时间', 'Created'), sortable: true, format: (value) => formatTime(value) },
  { key: 'request', label: t('配置', 'Config'), format: (value) => `${value?.executionModel || 'CORE_WASM'} / ${(value?.generations || []).join(', ') || 'current'}` },
  { key: 'id', label: t('任务 ID', 'Job ID'), mono: true, format: (value) => shortHash(value, 12) },
])
function loadJobs() { return resource.run() }
async function submit() {
  const result = await form.submit()
  if (result.ok) { toast.show(t('构建任务已提交，等待编译', 'Build job submitted; waiting for compilation')); await router.push(`/builds/${result.value.id}`) }
}
onMounted(loadJobs)
usePolling(loadJobs, 3000, () => activeCount.value > 0 && !loading.value)
</script>

<template>
  <WlPageHeader eyebrow="Build Center" :title="t('构建中心', 'Build Center')" :description="t('上传 Wasm，选择执行契约与编译目标。任务提交后可查看日志、下载 AOT 产物并签名。', 'Upload Wasm and choose the runtime contract and compilation targets. After submission, view logs, download AOT artifacts, and sign.')">
    <template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" @click="loadJobs">{{ t('刷新任务', 'Refresh jobs') }}</WlButton></template>
  </WlPageHeader>
  <WlErrorState v-if="error" :title="t('构建请求失败', 'Build request failed')" :message="error" :show-retry="!!resource.error.value" @retry="loadJobs" />
  <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-builds-tabs-collapsed" :aria-label="t('构建中心视图', 'Build Center views')">
    <template v-if="activeTab === 'create'">
      <section class="wl-card wl-card-spaced">
        <div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('配置新的构建任务', 'Configure a new build job') }}</h2><p class="wl-section-sub">{{ t('文件 → 执行契约 → 编译目标', 'File → Runtime contract → Compilation targets') }}</p></div><WlBadge variant="neutral">{{ targets.length ? t(`${targets.length} 个目标`, `${targets.length} targets`) : t('默认目标', 'Default targets') }}</WlBadge></div>
        <div v-if="defaultsError" class="wl-info-box">{{ t('无法读取已保存的默认参数，当前使用页面中的配置。', 'Could not read saved defaults; using the configuration on this page.') }}{{ defaultsError }}</div>
        <div class="wl-form-section">
          <span class="wl-form-section-title">{{ t('1. 输入文件', '1. Input file') }}</span>
          <WlFileDropzone v-model="file" accept=".wasm" icon="upload" :title="t('选择或拖放 .wasm / component.wasm', 'Select or drop .wasm / component.wasm')"
            :hint="t('服务端检查模块格式和上传大小', 'The server checks module format and upload size')" :disabled="submitting" @reject="toast.show" />
        </div>
        <div class="wl-form-section">
          <span class="wl-form-section-title">{{ t('2. 执行契约', '2. Runtime contract') }}</span>
          <div class="wl-form-grid">
            <div class="wl-field"><label class="wl-field-label">{{ t('执行模型', 'Execution model') }}</label><WlSelect :model-value="executionModel" :options="['CORE_WASM', 'COMPONENT_MODEL']" :aria-label="t('执行模型', 'Execution model')" :disabled="submitting" @update:model-value="setModel" /></div>
            <div class="wl-field"><label class="wl-field-label">{{ t('调用协议', 'Invocation protocol') }}</label><WlSelect :model-value="invocationProtocol" :options="protocolOptions" :aria-label="t('调用协议', 'Invocation protocol')" :disabled="submitting" @update:model-value="setProtocol" /></div>
            <div class="wl-field"><label class="wl-field-label">{{ t('导出名（可选）', 'Export name (optional)') }}</label><WlInput v-model="exportName" :aria-label="t('导出名', 'Export name')" :placeholder="t('例如 run / service', 'e.g. run / service')" clearable :disabled="submitting" /></div>
            <div class="wl-field wl-span-2"><label class="wl-field-label">AOT generations</label><AotGenerationSelector v-model="generations" aria-label="AOT generations" :disabled="submitting" /></div>
          </div>
          <p class="wl-field-hint">{{ t('Generation 和 Profile 由服务端 catalog 解析；不会修改已发布的兼容历史。', 'Generations and Profiles are resolved by the server catalog; published compatibility history is never modified.') }}</p>
        </div>
        <div class="wl-form-section">
          <span class="wl-form-section-title">{{ t('3. 编译目标与选项', '3. Targets and options') }}</span>
          <div class="wl-field"><label class="wl-field-label">{{ t(`目标平台 · 已选 ${targets.length}`, `Targets · ${targets.length} selected`) }}</label><WlCheckGroup v-model="targets" :options="TARGET_OPTIONS" :disabled="submitting" show-select-all :aria-label="t('目标平台', 'Targets')" /></div>
          <div class="wl-field"><label class="wl-field-label">{{ t(`Backend · 已选 ${backends.length}`, `Backend · ${backends.length} selected`) }}</label><WlCheckGroup v-model="backends" :options="BACKEND_OPTIONS" :disabled="submitting" aria-label="Backend" /></div>
          <p v-if="!targets.length || !backends.length" class="wl-info-box">{{ t('未选择的目标或 Backend 将使用服务端默认集合，而不是跳过编译。', 'Empty target or Backend selections fall back to the server defaults instead of skipping compilation.') }}</p>
          <div class="wl-form-grid">
            <div class="wl-field"><label class="wl-field-label">{{ t('单任务并发编译数', 'Parallel compilations per job') }}</label><WlNumberInput v-model="maxParallel" :min="1" :max="16" :disabled="submitting" :aria-label="t('单任务并发编译数', 'Parallel compilations per job')" /></div>
            <div class="wl-field"><label class="wl-field-label">{{ t('附加选项', 'Extra options') }}</label><div class="wl-stack"><WlCheckbox v-model="autoDownload" :label="t('自动下载缺失编译器', 'Auto-download missing compilers')" :disabled="submitting" /><WlCheckbox v-model="publishRawWasm" :label="t('同时发布原始 Wasm', 'Also publish raw Wasm')" :disabled="submitting" /></div></div>
          </div>
        </div>
        <div class="wl-form-actions"><p>{{ t('编译参数由服务端固定。提交成功仅表示任务已进入队列。', 'Compilation parameters are fixed by the server. A successful submission only means the job entered the queue.') }}</p><WlButton variant="primary" icon="build" :loading="submitting" :disabled="!file" @click="submit">{{ submitting ? t('正在提交…', 'Submitting…') : t('提交构建', 'Submit build') }}</WlButton></div>
      </section>
    </template>
    <section v-else class="wl-card wl-card-spaced">
      <div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('构建任务', 'Build jobs') }}</h2><p class="wl-section-sub">{{ t(`${jobs.length} 条记录 · ${activeCount} 个活跃任务`, `${jobs.length} records · ${activeCount} active`) }}</p></div><WlBadge v-if="activeCount" variant="info" dot>{{ t('自动刷新', 'Auto-refresh') }}</WlBadge></div>
      <WlTable :columns="columns" :rows="jobs" row-key="id" :loading="loading" searchable :search-placeholder="t('搜索任务、状态或输入文件', 'Search job, status, or input file')" :page-size="15" clickable-rows :aria-label="t('构建任务', 'Build jobs')"
        empty-icon="build" :empty-text="t('还没有构建任务', 'No build jobs yet')" :empty-description="t('选择文件并提交任务后，可在这里查看执行状态。', 'Select a file and submit a job to see its status here.')" @row-click="(row) => router.push(`/builds/${row.id}`)">
        <template #cell-status="{ row }"><WlBadge :variant="statusVariant(row.status)" dot>{{ statusLabel(row.status) }}</WlBadge></template>
        <template #empty-action><WlButton variant="primary" size="sm" icon="plus" @click="activeTab = 'create'">{{ t('新建构建', 'New build') }}</WlButton></template>
      </WlTable>
    </section>
  </WlVerticalTabs>
</template>
