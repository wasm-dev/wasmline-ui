<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import WlDataTable, { type TableColumn } from '../components/WlDataTable.vue'
import WlReveal from '../components/WlReveal.vue'
import { downloadBlob, getJson, postJson, streamBuildLogs } from '../api/client'
import { useToastStore } from '../stores/toast'
import { formatBytes, formatTime, shortHash, triggerDownload } from '../utils/format'

const route = useRoute()
const router = useRouter()
const toast = useToastStore()
const job = ref<any>(null)
const logLines = ref<string[]>([])
const error = ref('')
const loading = ref(true)
const busy = ref(false)
let logController: AbortController | null = null
let pollTimer: ReturnType<typeof setInterval> | undefined
let logSource = ''

const signForm = ref({
  pluginId: '',
  version: '1.0.0',
  versionCode: 1,
  displayName: '',
  author: '',
  description: '',
  iconUrl: '',
  homePageUrl: '',
  publicKeyId: '',
})
const signing = ref(false)
const signResult = ref<any>(null)

const jobId = computed(() => String(route.params.id || ''))

const outputColumns: TableColumn[] = [
  { key: 'format', label: 'Format' },
  { key: 'normalizedTarget', label: 'Target', mono: true },
  { key: 'artifactBackend', label: 'Backend' },
  { key: 'aotCompatibilityProfileId', label: 'Profile', mono: true, format: (value) => shortHash(value, 18) },
  { key: 'sizeBytes', label: '大小', align: 'right', format: (value) => formatBytes(value) },
  { key: 'sha256', label: 'SHA-256', mono: true, format: (value) => shortHash(value, 18) },
]

const profileColumns: TableColumn[] = [
  { key: 'artifactBackend', label: 'Backend' },
  { key: 'wasmtimeVersion', label: 'Wasmtime' },
  { key: 'wasmtimeDistributionVersion', label: 'Distribution' },
  { key: 'wasmtimeSourceRevision', label: 'Revision', mono: true, format: (value) => shortHash(value, 14) },
  { key: 'id', label: 'Profile ID', mono: true, format: (value) => shortHash(value, 22) },
]

const provenanceColumns: TableColumn[] = [
  { key: 'profileId', label: 'Profile', mono: true, format: (value) => shortHash(value, 18) },
  { key: 'buildHost', label: 'Build host' },
  { key: 'wasmtimeVersion', label: 'Wasmtime' },
  { key: 'compilerArchiveSha256', label: 'Archive SHA-256', mono: true, format: (value) => shortHash(value, 16) },
  { key: 'compilerExecutableSha256', label: 'Executable SHA-256', mono: true, format: (value) => shortHash(value, 16) },
]

const record = computed(() => job.value?.record || null)
const outputs = computed(() => record.value?.compiledOutputs || [])
const profiles = computed(() => record.value?.resolvedProfiles || [])
const provenance = computed(() => record.value?.compilerProvenance || [])
const logsText = computed(() => logLines.value.join('\n'))

function statusClass(status: string) {
  if (status === 'succeeded') return 'wl-badge-success'
  if (status === 'failed') return 'wl-badge-error'
  if (status === 'running') return 'wl-badge-info'
  if (status === 'cancelled') return 'wl-badge-warning'
  return 'wl-badge-neutral'
}

async function loadJob() {
  try {
    const data = await getJson(`/api/builds/${jobId.value}`)
    const wasActive = ['queued', 'running'].includes(job.value?.status)
    job.value = data
    if (!signForm.value.pluginId) signForm.value.pluginId = data.inputName?.replace(/\.wasm$/i, '') || ''
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

async function connectLogs() {
  logController?.abort()
  logController = new AbortController()
  logSource = ''
  try {
    await streamBuildLogs(jobId.value, (line) => {
      if (line === logSource) return
      logSource = line
      logLines.value.push(line)
    }, logController.signal)
  } catch (err) {
    if (!logController?.signal.aborted) {
      const message = err instanceof Error ? err.message : String(err)
      if (logLines.value.length === 0 && job.value?.logs) {
        logLines.value = String(job.value.logs).split('\n').filter(Boolean)
      }
      error.value = `日志流中断：${message}，可刷新页面重试`
    }
  }
}

async function downloadOutput(row: Record<string, any>) {
  try {
    const blob = await downloadBlob(`/api/artifacts/${row.sha256}/download`)
    const extension = row.format === 'RAW_WASM' ? 'wasm' : row.format === 'PWASM' ? 'pwasm' : 'cwasm'
    triggerDownload(blob, `${row.sha256}.${extension}`)
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  }
}

async function cancel() {
  busy.value = true
  try {
    await postJson(`/api/builds/${jobId.value}/cancel`)
    toast.show('已请求取消构建')
    await loadJob()
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    busy.value = false
  }
}

async function retry() {
  busy.value = true
  try {
    const created = await postJson(`/api/builds/${jobId.value}/retry`)
    toast.show('已重新提交构建')
    router.push(`/builds/${created.id}`)
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    busy.value = false
  }
}

async function signManifest() {
  signing.value = true
  signResult.value = null
  error.value = ''
  try {
    const payload = {
      buildId: jobId.value,
      pluginId: signForm.value.pluginId,
      version: signForm.value.version,
      versionCode: Number(signForm.value.versionCode || 1),
      displayName: signForm.value.displayName || undefined,
      author: signForm.value.author || undefined,
      description: signForm.value.description || undefined,
      iconUrl: signForm.value.iconUrl || undefined,
      homePageUrl: signForm.value.homePageUrl || undefined,
      publicKeyId: signForm.value.publicKeyId || undefined,
    }
    signResult.value = await postJson('/api/wlm/sign', payload)
    toast.show('manifest.wlm 已签名并保存')
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    signing.value = false
  }
}

watch(jobId, async () => {
  logLines.value = []
  job.value = null
  signResult.value = null
  loading.value = true
  await loadJob()
  connectLogs()
})

onMounted(async () => {
  await loadJob()
  connectLogs()
  pollTimer = setInterval(async () => {
    if (!job.value || ['queued', 'running'].includes(job.value.status)) await loadJob()
  }, 2000)
})
onBeforeUnmount(() => {
  logController?.abort()
  if (pollTimer) clearInterval(pollTimer)
})
</script>

<template>
  <div class="wl-page-head">
    <div>
      <div class="wl-section-index"><router-link to="/builds">← 返回构建中心</router-link></div>
      <h1 class="wl-page-title">构建详情 <span class="wl-mono" style="font-size: 16px;">{{ shortHash(jobId, 16) }}</span></h1>
      <p class="wl-section-desc">查看输入、编译单元、编译器来源、构建日志，并在构建成功后生成和签名 manifest.wlm。</p>
    </div>
    <div class="wl-btn-row" v-if="job">
      <span class="wl-badge" :class="statusClass(job.status)">{{ job.status }}</span>
      <button class="wl-btn wl-btn-outlined" type="button" :disabled="busy || !['queued', 'running'].includes(job.status)" @click="cancel">取消任务</button>
      <button class="wl-btn wl-btn-tonal" type="button" :disabled="busy" @click="retry">重试</button>
      <button class="wl-btn wl-btn-outlined" type="button" @click="loadJob">刷新</button>
    </div>
  </div>
  <WlReveal :show="!!error"><div class="wl-alert">{{ error }}</div></WlReveal>
  <div v-if="loading && !job" class="wl-info-box">加载中…</div>
  <template v-if="job">
    <div class="wl-kpi-grid">
      <div class="wl-kpi-card"><span class="wl-kpi-label">输入文件</span><span class="wl-kpi-value" style="font-size: 16px;">{{ job.inputName }}</span><span class="wl-kpi-sub">{{ formatBytes(job.inputSize) }}</span></div>
      <div class="wl-kpi-card"><span class="wl-kpi-label">SHA-256</span><span class="wl-kpi-value wl-mono" style="font-size: 14px;">{{ shortHash(job.inputSha256, 28) }}</span><span class="wl-kpi-sub">输入内容摘要</span></div>
      <div class="wl-kpi-card"><span class="wl-kpi-label">创建时间</span><span class="wl-kpi-value" style="font-size: 15px;">{{ formatTime(job.createdAt) }}</span><span class="wl-kpi-sub">更新 {{ formatTime(job.updatedAt) }}</span></div>
      <div class="wl-kpi-card"><span class="wl-kpi-label">输出单元</span><span class="wl-kpi-value">{{ outputs.length }}</span><span class="wl-kpi-sub">{{ profiles.length }} profile(s)</span></div>
    </div>

    <WlReveal :show="!!job.error"><div v-if="job.error" class="wl-alert">{{ job.error }}</div></WlReveal>

    <div class="wl-grid-2" style="grid-template-columns: 1fr 1.2fr;">
      <div class="wl-card wl-card-spaced">
        <div class="wl-card-title" style="margin: 0;"><span>构建日志</span><span class="wl-card-sub">{{ logLines.length }} 行</span></div>
        <div class="wl-log">{{ logsText || '等待日志输出…' }}</div>
        <div class="wl-info-box">SSE 实时日志：/api/builds/{{ jobId }}/logs/stream</div>
      </div>
      <div class="wl-card wl-card-spaced">
        <div class="wl-card-title" style="margin: 0;"><span>请求与执行契约</span></div>
        <dl class="wl-kv">
          <dt>执行模型</dt><dd>{{ record?.runtimeContract?.executionModel || job.request?.executionModel || 'CORE_WASM' }}</dd>
          <dt>调用协议</dt><dd>{{ record?.runtimeContract?.invocationProtocol || job.request?.invocationProtocol || 'WASMLINE_SERVICE' }}</dd>
          <dt>导出名</dt><dd>{{ record?.runtimeContract?.exportName || job.request?.exportName || '—' }}</dd>
          <dt>Generations</dt><dd>{{ (record?.selectedAotGenerations || []).join(', ') || (job.request?.generations || ['current']).join(', ') }}</dd>
          <dt>Requested targets</dt><dd>{{ (record?.requestedTargets || job.request?.targets || []).join(', ') || '默认全部' }}</dd>
          <dt>Compile options</dt><dd>{{ record?.compileOptions ? '已记录' : '—' }}</dd>
        </dl>
        <div v-if="record" class="wl-code-block">{{ JSON.stringify(record.compileOptions, null, 2) }}</div>
      </div>
    </div>

    <WlReveal :show="!!record">
    <div v-if="record" class="wl-stack" style="gap: 24px;">
      <div class="wl-card wl-card-spaced">
        <div class="wl-card-title" style="margin: 0;"><span>编译产物</span><span class="wl-card-sub">{{ outputs.length }} 个</span></div>
        <WlDataTable :columns="outputColumns" :rows="outputs" searchable empty-text="没有编译产物">
          <template #cell-format="{ row }">
            <span class="wl-badge" :class="row.format === 'RAW_WASM' ? 'wl-badge-neutral' : row.format === 'PWASM' ? 'wl-badge-info' : 'wl-badge-primary'">{{ row.format }}</span>
          </template>
          <template #cell-sha256="{ row }">
            <button class="wl-btn wl-btn-text wl-btn-sm wl-mono" type="button" style="padding: 0;" @click.stop="downloadOutput(row)">{{ shortHash(row.sha256, 18) }}</button>
          </template>
        </WlDataTable>
      </div>
      <div class="wl-grid-2">
        <div class="wl-card wl-card-spaced">
          <div class="wl-card-title" style="margin: 0;"><span>Resolved Profiles</span><span class="wl-card-sub">{{ profiles.length }}</span></div>
          <WlDataTable :columns="profileColumns" :rows="profiles" row-key="id" />
        </div>
        <div class="wl-card wl-card-spaced">
          <div class="wl-card-title" style="margin: 0;"><span>Compiler Provenance</span><span class="wl-card-sub">{{ provenance.length }}</span></div>
          <WlDataTable :columns="provenanceColumns" :rows="provenance" row-key="profileId" />
        </div>
      </div>
    </div>
    </WlReveal>

    <WlReveal :show="job.status === 'succeeded' && !!record">
    <div v-if="job.status === 'succeeded' && record" class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>生成并签名 manifest.wlm</span><span class="wl-card-sub">Ed25519 · 需要服务端配置签名密钥</span></div>
      <div class="wl-form-grid">
        <div class="wl-field"><label>pluginId</label><input v-model="signForm.pluginId" class="wl-input" placeholder="crow.wasmline.demo" /></div>
        <div class="wl-field"><label>version</label><input v-model="signForm.version" class="wl-input" /></div>
        <div class="wl-field"><label>versionCode</label><input v-model.number="signForm.versionCode" class="wl-input" type="number" min="0" /></div>
        <div class="wl-field"><label>displayName</label><input v-model="signForm.displayName" class="wl-input" /></div>
        <div class="wl-field"><label>author</label><input v-model="signForm.author" class="wl-input" /></div>
        <div class="wl-field"><label>publicKeyId (可选)</label><input v-model="signForm.publicKeyId" class="wl-input" /></div>
        <div class="wl-field wl-span-2"><label>description</label><input v-model="signForm.description" class="wl-input" /></div>
      </div>
      <div class="wl-btn-row">
        <button class="wl-btn wl-btn-primary" type="button" :disabled="signing || !signForm.pluginId || !signForm.version" @click="signManifest">
          <span v-if="signing" class="wl-spinner" aria-hidden="true"></span>{{ signing ? '签名中…' : '签名 manifest.wlm' }}
        </button>
        <a v-if="signResult" class="wl-btn wl-btn-outlined" :href="signResult.downloadUrl" target="_blank" rel="noreferrer">下载 manifest.wlm</a>
      </div>
      <div v-if="signResult" class="wl-info-box">
        <div>SHA-256: <span class="wl-mono">{{ signResult.sha256 }}</span></div>
        <div>大小: {{ formatBytes(signResult.sizeBytes) }} · 公钥: <span class="wl-mono">{{ signResult.publicKeyHex }}</span></div>
      </div>
    </div>
    </WlReveal>
  </template>
</template>
