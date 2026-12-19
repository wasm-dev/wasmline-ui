<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  WlBadge,
  WlButton,
  WlCheckGroup,
  WlCheckbox,
  WlErrorState,
  WlFileDropzone,
  WlInput,
  WlNumberInput,
  WlPageHeader,
  WlSelect,
  WlTable,
  type TableColumn,
} from '../components/ui'
import { getJson, uploadForm } from '../api/client'
import { useToastStore } from '../stores/toast'
import { formatBytes, formatTime, shortHash } from '../utils/format'

const router = useRouter()
const toast = useToastStore()
const jobs = ref<any[]>([])
const loading = ref(true)
const error = ref('')
const submitting = ref(false)
let timer: ReturnType<typeof setInterval> | undefined

const file = ref<File | null>(null)
const executionModel = ref('CORE_WASM')
const invocationProtocol = ref('WASMLINE_SERVICE')
const exportName = ref('')
const generations = ref('current')
const targetOptions = ['pulley32', 'pulley64', 'x86_64-linux', 'aarch64-linux', 'aarch64-android', 'aarch64-macos', 'x86_64-windows']
const backendOptions = ['CRANELIFT', 'PULLEY']
const targets = ref<string[]>(['pulley64', 'x86_64-linux'])
const backends = ref<string[]>(['CRANELIFT', 'PULLEY'])
const autoDownload = ref(true)
const publishRawWasm = ref(true)
const maxParallel = ref(2)

const columns: TableColumn[] = [
  { key: 'status', label: '状态', sortable: true },
  { key: 'inputName', label: '输入文件', sortable: true },
  { key: 'inputSize', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'createdAt', label: '创建时间', sortable: true, format: (value) => formatTime(value) },
  { key: 'request', label: '请求配置', format: (value) => `${value?.executionModel || 'CORE_WASM'} / ${(value?.generations || []).join(',') || 'current'}` },
  { key: 'id', label: 'ID', mono: true, format: (value) => shortHash(value, 12) },
]

const activeCount = computed(() => jobs.value.filter((job) => ['queued', 'running'].includes(job.status)).length)
const modelOptions = ['CORE_WASM', 'COMPONENT_MODEL']
const protocolOptions = computed(() =>
  executionModel.value === 'COMPONENT_MODEL'
    ? ['COMPONENT_EXPORT', 'WASMLINE_SERVICE']
    : ['WASMLINE_SERVICE', 'RAW_EXPORT'],
)

watch(executionModel, () => {
  if (!protocolOptions.value.includes(invocationProtocol.value)) {
    invocationProtocol.value = protocolOptions.value[0]
  }
})

function statusVariant(status: string): 'success' | 'error' | 'info' | 'warning' | 'neutral' {
  if (status === 'succeeded') return 'success'
  if (status === 'failed') return 'error'
  if (status === 'running') return 'info'
  if (status === 'cancelled') return 'warning'
  return 'neutral'
}

function onFileReject(message: string) {
  toast.show(message)
}

async function submit() {
  if (!file.value) {
    toast.show('请先选择 .wasm 文件')
    return
  }
  submitting.value = true
  error.value = ''
  try {
    const request = {
      executionModel: executionModel.value,
      invocationProtocol: invocationProtocol.value,
      exportName: exportName.value.trim() || undefined,
      generations: generations.value.split(',').map((item) => item.trim()).filter(Boolean),
      targets: targets.value,
      backends: backends.value,
      autoDownload: autoDownload.value,
      publishRawWasm: publishRawWasm.value,
      maxParallel: maxParallel.value,
    }
    const form = new FormData()
    form.append('file', file.value)
    form.append('request', JSON.stringify(request))
    const job = await uploadForm('/api/builds', form)
    toast.show('构建任务已提交')
    router.push(`/builds/${job.id}`)
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    submitting.value = false
  }
}

async function loadJobs(silent = false) {
  if (!silent) loading.value = true
  try {
    const data = await getJson('/api/builds')
    jobs.value = data.jobs || []
    error.value = ''
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  loadJobs()
  timer = setInterval(() => {
    if (jobs.value.some((job) => ['queued', 'running'].includes(job.status))) loadJobs(true)
  }, 3000)
})

onBeforeUnmount(() => {
  if (timer) clearInterval(timer)
})
</script>

<template>
  <WlPageHeader
    eyebrow="Build Center"
    title="构建中心"
    description="上传 .wasm / component.wasm，选择执行模型、AOT generation、backend 与目标平台，生成 .cwasm / .pwasm 与构建记录。"
  >
    <template #actions>
      <WlButton variant="outlined" icon="refresh" :loading="loading" @click="loadJobs()">刷新任务</WlButton>
    </template>
  </WlPageHeader>

  <WlErrorState v-if="error" title="构建服务请求异常" :message="error" @retry="loadJobs()" />

  <div class="wl-builds-layout">
    <section class="wl-card wl-card-spaced">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h2 class="wl-section-title">新建构建</h2>
          <span class="wl-section-sub">按步骤配置文件、执行契约与编译目标</span>
        </div>
      </div>

      <div class="wl-form-section">
        <span class="wl-form-section-title">1. 上传输入文件</span>
        <WlFileDropzone
          v-model="file"
          accept=".wasm"
          icon="upload"
          title="拖放或点击选择 .wasm / component.wasm"
          hint="最大 256 MiB · 上传时自动校验魔数与模块格式"
          :disabled="submitting"
          @reject="onFileReject"
        />
      </div>

      <div class="wl-form-section">
        <span class="wl-form-section-title">2. 执行配置</span>
        <div class="wl-form-grid">
          <div class="wl-field">
            <label class="wl-field-label">执行模型</label>
            <WlSelect
              :model-value="executionModel"
              :options="modelOptions"
              aria-label="执行模型"
              :disabled="submitting"
              @update:model-value="executionModel = String($event)"
            />
          </div>
          <div class="wl-field">
            <label class="wl-field-label">调用协议</label>
            <WlSelect
              :model-value="invocationProtocol"
              :options="protocolOptions"
              aria-label="调用协议"
              :disabled="submitting"
              @update:model-value="invocationProtocol = String($event)"
            />
          </div>
          <div class="wl-field">
            <label class="wl-field-label">导出名（可选）</label>
            <WlInput v-model="exportName" placeholder="例如 run / service" :disabled="submitting" clearable />
          </div>
          <div class="wl-field">
            <label class="wl-field-label">AOT generations</label>
            <WlInput v-model="generations" placeholder="current 或 current,latest" :disabled="submitting" />
          </div>
        </div>
      </div>

      <div class="wl-form-section">
        <span class="wl-form-section-title">3. 目标与编译选项</span>
        <div class="wl-field">
          <label class="wl-field-label">目标平台（已选 {{ targets.length }} 项）</label>
          <WlCheckGroup v-model="targets" :options="targetOptions" :disabled="submitting" aria-label="目标平台" />
        </div>
        <div class="wl-field">
          <label class="wl-field-label">Backends</label>
          <WlCheckGroup v-model="backends" :options="backendOptions" :disabled="submitting" aria-label="Backends" />
        </div>
        <div class="wl-form-grid">
          <div class="wl-field">
            <label class="wl-field-label">并发编译数</label>
            <WlNumberInput v-model="maxParallel" :min="1" :max="16" :disabled="submitting" aria-label="并发编译数" />
          </div>
          <div class="wl-field">
            <label class="wl-field-label">附加开关</label>
            <div class="wl-stack">
              <WlCheckbox v-model="autoDownload" label="自动下载缺失编译器" :disabled="submitting" />
              <WlCheckbox v-model="publishRawWasm" label="同时发布 raw wasm" :disabled="submitting" />
            </div>
          </div>
        </div>
      </div>

      <WlButton
        variant="primary"
        icon="build"
        block
        :loading="submitting"
        :disabled="!file"
        @click="submit"
      >
        {{ submitting ? '正在提交构建…' : '提交构建' }}
      </WlButton>
    </section>

    <section class="wl-card wl-card-spaced">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h2 class="wl-section-title">构建任务</h2>
          <span class="wl-section-sub">共 {{ jobs.length }} 条 · 活跃 {{ activeCount }} 条</span>
        </div>
        <WlBadge v-if="activeCount > 0" variant="info" dot>轮询刷新中</WlBadge>
      </div>

      <WlTable
        :columns="columns"
        :rows="jobs"
        row-key="id"
        :loading="loading && jobs.length === 0"
        searchable
        search-placeholder="搜索任务 ID、状态或输入名"
        :page-size="12"
        clickable-rows
        empty-icon="build"
        empty-text="还没有构建任务"
        empty-description="在左侧上传 .wasm 文件并提交，即可实时查看编译日志与产物。"
        @row-click="(row) => router.push(`/builds/${row.id}`)"
      >
        <template #cell-status="{ row }">
          <WlBadge :variant="statusVariant(row.status)" dot>{{ row.status }}</WlBadge>
        </template>
      </WlTable>
    </section>
  </div>
</template>
