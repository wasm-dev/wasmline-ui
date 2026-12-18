<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import WlDataTable, { type TableColumn } from '../components/WlDataTable.vue'
import { getJson, uploadForm } from '../api/client'
import { useToastStore } from '../stores/toast'
import { formatBytes, formatTime, shortHash } from '../utils/format'

const router = useRouter()
const toast = useToastStore()
const jobs = ref<any[]>([])
const loading = ref(false)
const error = ref('')
const submitting = ref(false)
let timer: ReturnType<typeof setInterval> | undefined

const file = ref<File | null>(null)
const fileInput = ref<HTMLInputElement | null>(null)
const executionModel = ref('CORE_WASM')
const invocationProtocol = ref('WASMLINE_SERVICE')
const exportName = ref('')
const generations = ref('current')
const targetOptions = ['pulley32', 'pulley64', 'x86_64-linux', 'aarch64-linux', 'aarch64-android', 'aarch64-macos', 'x86_64-windows']
const targets = ref<string[]>(['pulley64', 'x86_64-linux'])
const backends = ref<string[]>(['CRANELIFT', 'PULLEY'])
const autoDownload = ref(true)
const publishRawWasm = ref(true)
const maxParallel = ref(2)

const columns: TableColumn[] = [
  { key: 'status', label: '状态' },
  { key: 'inputName', label: '输入' },
  { key: 'inputSize', label: '大小', align: 'right', format: (value) => formatBytes(value) },
  { key: 'createdAt', label: '创建时间', format: (value) => formatTime(value) },
  { key: 'request', label: '请求', format: (value) => `${value?.executionModel || 'CORE_WASM'} / ${(value?.generations || []).join(',') || 'current'}` },
  { key: 'id', label: 'ID', mono: true, format: (value) => shortHash(value, 12) },
]
const sortedJobs = computed(() => jobs.value)

const protocolOptions = computed(() => (executionModel.value === 'COMPONENT_MODEL' ? ['COMPONENT_EXPORT', 'WASMLINE_SERVICE'] : ['WASMLINE_SERVICE', 'RAW_EXPORT']))

function setModel() {
  if (!protocolOptions.value.includes(invocationProtocol.value)) invocationProtocol.value = protocolOptions.value[0]
}

function selectFile(selected: File | null) {
  if (!selected) return
  if (!selected.name.endsWith('.wasm')) {
    toast.show('请选择 .wasm 文件')
    return
  }
  file.value = selected
}

function onDrop(event: DragEvent) {
  selectFile(event.dataTransfer?.files?.[0] || null)
}

function onFileInput(event: Event) {
  const input = event.target as HTMLInputElement
  selectFile(input.files?.[0] || null)
}

async function submit() {
  if (!file.value) {
    toast.show('请先选择 wasm 文件')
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

async function loadJobs() {
  loading.value = true
  try {
    const data = await getJson('/api/builds')
    jobs.value = data.jobs || []
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  loadJobs()
  timer = setInterval(() => {
    if (jobs.value.some((job) => ['queued', 'running'].includes(job.status))) loadJobs()
  }, 3000)
})
onBeforeUnmount(() => { if (timer) clearInterval(timer) })
</script>

<template>
  <div class="wl-page-head">
    <div>
      <div class="wl-section-index">Build Center</div>
      <h1 class="wl-page-title">构建中心</h1>
      <p class="wl-section-desc">上传 .wasm / component.wasm，选择执行模型、AOT generation、backend 与目标平台，生成 `.cwasm` / `.pwasm` 与构建记录。</p>
    </div>
    <button class="wl-btn wl-btn-outlined" type="button" :disabled="loading" @click="loadJobs"><span v-if="loading" class="wl-spinner"></span>刷新任务</button>
  </div>

  <div v-if="error" class="wl-alert">{{ error }}</div>

  <div class="wl-grid-2" style="grid-template-columns: 0.9fr 1.1fr;">
    <div class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>新建构建</span><span class="wl-card-sub">上传后进入任务队列</span></div>
      <div class="wl-dropzone" @click="fileInput?.click()" @dragover.prevent @drop.prevent="onDrop">
        <input ref="fileInput" type="file" accept=".wasm" @change="onFileInput" />
        <svg class="wl-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 16V4M7.5 8.5L11.3 4.7Q12 4 12.7 4.7L16.5 8.5M4 16v3q0 1 1 1h14q1 0 1-1v-3" /></svg>
        <span class="wl-dropzone-title">{{ file ? file.name : '拖放或点击选择 .wasm / component.wasm' }}</span>
        <span class="wl-card-sub">{{ file ? formatBytes(file.size) : '最大 256 MiB · 上传先校验魔数与格式' }}</span>
      </div>
      <div class="wl-form-grid">
        <div class="wl-field">
          <label>执行模型</label>
          <select v-model="executionModel" class="wl-select" @change="setModel">
            <option value="CORE_WASM">CORE_WASM</option>
            <option value="COMPONENT_MODEL">COMPONENT_MODEL</option>
          </select>
        </div>
        <div class="wl-field">
          <label>调用协议</label>
          <select v-model="invocationProtocol" class="wl-select">
            <option v-for="option in protocolOptions" :key="option" :value="option">{{ option }}</option>
          </select>
        </div>
        <div class="wl-field">
          <label>导出名（可选）</label>
          <input v-model="exportName" class="wl-input" placeholder="例如 run / service" />
        </div>
        <div class="wl-field">
          <label>AOT generations</label>
          <input v-model="generations" class="wl-input" placeholder="current 或 current,latest 或 1.0.0" />
        </div>
        <div class="wl-field wl-span-2">
          <label>目标平台</label>
          <div class="wl-check-row">
            <label v-for="option in targetOptions" :key="option" class="wl-check-chip"><input v-model="targets" type="checkbox" :value="option" />{{ option }}</label>
          </div>
        </div>
        <div class="wl-field wl-span-2">
          <label>Backends</label>
          <div class="wl-check-row">
            <label class="wl-check-chip"><input v-model="backends" type="checkbox" value="CRANELIFT" />CRANELIFT</label>
            <label class="wl-check-chip"><input v-model="backends" type="checkbox" value="PULLEY" />PULLEY</label>
          </div>
        </div>
        <div class="wl-field">
          <label>并发编译数</label>
          <input v-model.number="maxParallel" class="wl-input" type="number" min="1" max="16" />
        </div>
        <div class="wl-field">
          <label>选项</label>
          <div class="wl-check-row">
            <label class="wl-check-chip"><input v-model="autoDownload" type="checkbox" />自动下载编译器</label>
            <label class="wl-check-chip"><input v-model="publishRawWasm" type="checkbox" />发布 raw wasm</label>
          </div>
        </div>
      </div>
      <button class="wl-btn wl-btn-primary wl-btn-block" type="button" :disabled="submitting || !file" @click="submit">
        <span v-if="submitting" class="wl-spinner" aria-hidden="true"></span>
        {{ submitting ? '提交中…' : '提交构建' }}
      </button>
    </div>

    <div class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>构建任务</span><span class="wl-card-sub">{{ jobs.length }} 条</span></div>
      <WlDataTable :columns="columns" :rows="sortedJobs" row-key="id" searchable search-placeholder="搜索任务、状态或输入名" :page-size="12" empty-text="还没有构建任务" @row-click="(row) => router.push(`/builds/${row.id}`)">
        <template #cell-status="{ row }">
          <span class="wl-badge" :class="row.status === 'succeeded' ? 'wl-badge-success' : row.status === 'failed' ? 'wl-badge-error' : row.status === 'running' ? 'wl-badge-info' : row.status === 'cancelled' ? 'wl-badge-warning' : 'wl-badge-neutral'">{{ row.status }}</span>
        </template>
      </WlDataTable>
    </div>
  </div>
</template>
