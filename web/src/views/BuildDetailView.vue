<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import {
  WlBadge,
  WlButton,
  WlErrorState,
  WlInput,
  WlKpiCard,
  WlNumberInput,
  WlPageHeader,
  WlSkeleton,
  WlTable,
  type TableColumn,
} from '../components/ui'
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
  { key: 'format', label: '格式' },
  { key: 'normalizedTarget', label: 'Target', mono: true },
  { key: 'artifactBackend', label: 'Backend' },
  { key: 'aotCompatibilityProfileId', label: 'Profile', mono: true, format: (value) => shortHash(value, 18) },
  { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'sha256', label: 'SHA-256 / 下载', mono: true },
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

function statusVariant(status: string): 'success' | 'error' | 'info' | 'warning' | 'neutral' {
  if (status === 'succeeded') return 'success'
  if (status === 'failed') return 'error'
  if (status === 'running') return 'info'
  if (status === 'cancelled') return 'warning'
  return 'neutral'
}

function formatBadgeVariant(format: string): 'neutral' | 'info' | 'primary' {
  if (format === 'RAW_WASM') return 'neutral'
  if (format === 'PWASM') return 'info'
  return 'primary'
}

async function loadJob() {
  try {
    const data = await getJson(`/api/builds/${jobId.value}`)
    job.value = data
    error.value = ''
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
    await streamBuildLogs(
      jobId.value,
      (line) => {
        if (line === logSource) return
        logSource = line
        logLines.value.push(line)
      },
      logController.signal,
    )
  } catch (err) {
    if (!logController?.signal.aborted) {
      const message = err instanceof Error ? err.message : String(err)
      if (logLines.value.length === 0 && job.value?.logs) {
        logLines.value = String(job.value.logs).split('\n').filter(Boolean)
      }
      error.value = `日志流中断：${message}，可点击刷新重试`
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

async function copyText(text: string, label: string) {
  if (!text) return
  try {
    await navigator.clipboard.writeText(text)
    toast.show(`已复制${label}`)
  } catch (_) {
    toast.show('复制失败，请手动复制')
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
  <WlPageHeader
    back-to="/builds"
    back-label="返回构建中心"
    title="构建详情"
    description="查看输入摘要、编译单元、编译器来源、实时构建日志，并在构建成功后签名生成 manifest.wlm。"
  >
    <template #title-extra>
      <WlBadge variant="neutral">{{ shortHash(jobId, 16) }}</WlBadge>
      <WlBadge v-if="job" :variant="statusVariant(job.status)" dot>{{ job.status }}</WlBadge>
    </template>
    <template #actions>
      <template v-if="job">
        <WlButton
          variant="outlined"
          icon="close"
          :disabled="busy || !['queued', 'running'].includes(job.status)"
          @click="cancel"
        >
          取消任务
        </WlButton>
        <WlButton variant="tonal" icon="refresh" :loading="busy" @click="retry">重试</WlButton>
      </template>
      <WlButton variant="outlined" icon="refresh" :loading="loading" @click="loadJob">刷新</WlButton>
    </template>
  </WlPageHeader>

  <WlErrorState v-if="error" title="获取构建详情失败" :message="error" @retry="loadJob" />

  <template v-if="loading && !job">
    <WlSkeleton variant="kpi" :count="4" />
    <div class="wl-detail-split">
      <WlSkeleton variant="card" :count="6" />
      <WlSkeleton variant="card" :count="6" />
    </div>
  </template>

  <Transition name="wl-page" mode="out-in">
    <div v-if="job" :key="job.id" class="wl-stack-lg">
      <div class="wl-kpi-grid">
        <WlKpiCard label="输入文件" :value="job.inputName" size="sm" :sub="formatBytes(job.inputSize)" />
        <WlKpiCard
          label="SHA-256"
          :value="shortHash(job.inputSha256, 28)"
          :title="job.inputSha256"
          size="mono"
          sub="输入内容摘要"
        />
        <WlKpiCard
          label="创建时间"
          :value="formatTime(job.createdAt)"
          size="sm"
          :sub="`更新于 ${formatTime(job.updatedAt)}`"
        />
        <WlKpiCard label="输出单元" :value="outputs.length" :sub="`${profiles.length} 个已解析 Profile`" />
      </div>

      <WlErrorState v-if="job.error" title="构建执行失败" :message="job.error" :show-retry="false" />

      <div class="wl-detail-split">
        <section class="wl-card wl-card-spaced">
          <div class="wl-section-head">
            <div class="wl-section-head-main">
              <h2 class="wl-section-title">构建日志</h2>
              <span class="wl-section-sub">{{ logLines.length }} 行 · SSE 实时日志</span>
            </div>
            <WlButton
              variant="text"
              size="sm"
              icon="copy"
              :disabled="logLines.length === 0"
              @click="copyText(logsText, '构建日志')"
            >
              复制日志
            </WlButton>
          </div>
          <div class="wl-log" role="log" aria-live="polite">
            <template v-if="logsText">{{ logsText }}</template>
            <div v-else class="wl-log-empty">等待构建日志输出…</div>
          </div>
          <div class="wl-info-box">日志流地址：<code>/api/builds/{{ jobId }}/logs/stream</code></div>
        </section>

        <section class="wl-card wl-card-spaced">
          <div class="wl-section-head">
            <div class="wl-section-head-main">
              <h2 class="wl-section-title">请求与执行契约</h2>
              <span class="wl-section-sub">编译配置快照</span>
            </div>
          </div>
          <dl class="wl-kv">
            <dt>执行模型</dt><dd>{{ record?.runtimeContract?.executionModel || job.request?.executionModel || 'CORE_WASM' }}</dd>
            <dt>调用协议</dt><dd>{{ record?.runtimeContract?.invocationProtocol || job.request?.invocationProtocol || 'WASMLINE_SERVICE' }}</dd>
            <dt>导出名</dt><dd>{{ record?.runtimeContract?.exportName || job.request?.exportName || '—' }}</dd>
            <dt>Generations</dt><dd>{{ (record?.selectedAotGenerations || []).join(', ') || (job.request?.generations || ['current']).join(', ') }}</dd>
            <dt>请求目标</dt><dd>{{ (record?.requestedTargets || job.request?.targets || []).join(', ') || '默认全部' }}</dd>
            <dt>编译选项</dt><dd>{{ record?.compileOptions ? '已记录' : '尚未生成' }}</dd>
          </dl>
          <div v-if="record?.compileOptions" class="wl-code-block">{{ JSON.stringify(record.compileOptions, null, 2) }}</div>
        </section>
      </div>

      <Transition name="wl-page">
        <div v-if="record" class="wl-stack-lg">
          <section class="wl-card wl-card-spaced">
            <div class="wl-section-head">
              <div class="wl-section-head-main">
                <h2 class="wl-section-title">编译产物</h2>
                <span class="wl-section-sub">{{ outputs.length }} 个单元</span>
              </div>
            </div>
            <WlTable
              :columns="outputColumns"
              :rows="outputs"
              searchable
              search-placeholder="搜索目标平台、格式或摘要"
              empty-text="没有编译产物"
              empty-description="此构建记录未产生可下载的产物文件。"
            >
              <template #cell-format="{ row }">
                <WlBadge :variant="formatBadgeVariant(row.format)">{{ row.format }}</WlBadge>
              </template>
              <template #cell-sha256="{ row }">
                <WlButton variant="text" size="sm" icon="download" @click.stop="downloadOutput(row)">
                  {{ shortHash(row.sha256, 18) }}
                </WlButton>
              </template>
            </WlTable>
          </section>

          <div class="wl-grid-2">
            <section class="wl-card wl-card-spaced">
              <div class="wl-section-head">
                <div class="wl-section-head-main">
                  <h2 class="wl-section-title">Resolved Profiles</h2>
                  <span class="wl-section-sub">{{ profiles.length }} 个</span>
                </div>
              </div>
              <WlTable :columns="profileColumns" :rows="profiles" row-key="id" empty-text="暂无已解析 Profile" />
            </section>

            <section class="wl-card wl-card-spaced">
              <div class="wl-section-head">
                <div class="wl-section-head-main">
                  <h2 class="wl-section-title">Compiler Provenance</h2>
                  <span class="wl-section-sub">{{ provenance.length }} 条来源记录</span>
                </div>
              </div>
              <WlTable :columns="provenanceColumns" :rows="provenance" row-key="profileId" empty-text="暂无编译器来源记录" />
            </section>
          </div>
        </div>
      </Transition>

      <Transition name="wl-page">
        <section v-if="job.status === 'succeeded' && record" class="wl-card wl-card-spaced">
          <div class="wl-section-head">
            <div class="wl-section-head-main">
              <h2 class="wl-section-title">生成并签名 manifest.wlm</h2>
              <span class="wl-section-sub">Ed25519 · 需要服务端配置签名密钥</span>
            </div>
          </div>

          <div class="wl-form-grid">
            <div class="wl-field">
              <label class="wl-field-label">pluginId</label>
              <WlInput v-model="signForm.pluginId" placeholder="crow.wasmline.demo" :disabled="signing" />
            </div>
            <div class="wl-field">
              <label class="wl-field-label">version</label>
              <WlInput v-model="signForm.version" placeholder="1.0.0" :disabled="signing" />
            </div>
            <div class="wl-field">
              <label class="wl-field-label">versionCode</label>
              <WlNumberInput v-model="signForm.versionCode" :min="0" :disabled="signing" aria-label="versionCode" />
            </div>
            <div class="wl-field">
              <label class="wl-field-label">displayName</label>
              <WlInput v-model="signForm.displayName" placeholder="插件显示名称（可选）" :disabled="signing" />
            </div>
            <div class="wl-field">
              <label class="wl-field-label">author</label>
              <WlInput v-model="signForm.author" placeholder="作者（可选）" :disabled="signing" />
            </div>
            <div class="wl-field">
              <label class="wl-field-label">publicKeyId（可选）</label>
              <WlInput v-model="signForm.publicKeyId" placeholder="指定公钥标识" :disabled="signing" />
            </div>
            <div class="wl-field wl-span-2">
              <label class="wl-field-label">description</label>
              <WlInput v-model="signForm.description" placeholder="插件描述信息（可选）" :disabled="signing" />
            </div>
          </div>

          <div class="wl-btn-row">
            <WlButton
              variant="primary"
              icon="shield"
              :loading="signing"
              :disabled="!signForm.pluginId || !signForm.version"
              @click="signManifest"
            >
              {{ signing ? '签名中…' : '签名 manifest.wlm' }}
            </WlButton>
            <WlButton
              v-if="signResult"
              variant="outlined"
              icon="download"
              :href="signResult.downloadUrl"
              target="_blank"
              rel="noreferrer"
            >
              下载 manifest.wlm
            </WlButton>
          </div>

          <Transition name="wl-page">
            <div v-if="signResult" class="wl-success-box" role="status">
              <div class="wl-spread">
                <strong>manifest.wlm 签名成功</strong>
                <WlButton
                  variant="text"
                  size="sm"
                  icon="copy"
                  @click="copyText(signResult.sha256, 'SHA-256 摘要')"
                >
                  复制 SHA-256
                </WlButton>
              </div>
              <div class="wl-mono">SHA-256: {{ signResult.sha256 }}</div>
              <div>
                大小：{{ formatBytes(signResult.sizeBytes) }} · 公钥：<span class="wl-mono">{{ signResult.publicKeyHex }}</span>
              </div>
            </div>
          </Transition>
        </section>
      </Transition>
    </div>
  </Transition>
</template>
