<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import {
  WlBadge, WlButton, WlCheckGroup, WlCheckbox, WlDialog, WlErrorState, WlFileDropzone, WlIcon, WlInput,
  WlNumberInput, WlPageHeader, WlSelect, WlTable, WlVerticalTabs, type TableColumn,
} from '../components/ui'
import AotGenerationSelector from '../components/AotGenerationSelector.vue'
import { api } from '../api/services'
import type { ArtifactBackend, BuildDiffReport, BuildPreset } from '../api/types'
import { useAsyncTask } from '../composables/useAsyncTask'
import { usePolling } from '../composables/usePolling'
import { useTabQuery } from '../composables/useTabQuery'
import { useBuildForm } from '../features/builds/useBuildForm'
import { useConfirm } from '../stores/confirm'
import { useHandoffStore } from '../stores/handoff'
import { useToastStore } from '../stores/toast'
import { BACKEND_OPTIONS, isActiveBuild, recommendHostBuildPreset, statusLabel, statusVariant, TARGET_OPTIONS } from '../utils/build'
import { formatBytes, formatTime, shortHash } from '../utils/format'
import { t } from '../i18n'

const router = useRouter()
const toast = useToastStore()
const handoff = useHandoffStore()
const { confirm } = useConfirm()
const activeTab = useTabQuery('create', ['create', 'history'])

const resource = useAsyncTask((signal) => api.builds.list(signal))
const presetsTask = useAsyncTask((signal) => api.presets.list(signal))
const savePresetTask = useAsyncTask((signal, payload: { name: string; description: string; config: Record<string, unknown> }) =>
  api.presets.create(payload, signal),
)
const updatePresetTask = useAsyncTask((signal, id: string, payload: { name: string; description: string; config: Record<string, unknown> }) =>
  api.presets.update(id, payload, signal),
)
const deletePresetTask = useAsyncTask((signal, id: string) => api.presets.remove(id, signal))
const cancelTask = useAsyncTask((signal, id: string) => api.builds.cancel(id, signal))
const retryTask = useAsyncTask((signal, id: string) => api.builds.retry(id, signal))
const deleteTask = useAsyncTask((signal, id: string) => api.builds.remove(id, signal))
const diffTask = useAsyncTask((signal, leftId: string, rightId: string) => api.diff.builds(leftId, rightId, signal))

const jobs = computed(() => resource.data.value?.jobs || [])
const presets = computed(() => presetsTask.data.value?.presets || [])
const loading = resource.pending
const activeCount = computed(() => jobs.value.filter((job) => isActiveBuild(job.status)).length)
const statusFilter = ref('all')
const filteredJobs = computed(() => {
  if (statusFilter.value === 'all') return jobs.value
  if (statusFilter.value === 'active') return jobs.value.filter((j) => isActiveBuild(j.status))
  return jobs.value.filter((j) => j.status === statusFilter.value)
})

const form = useBuildForm()
const {
  file, headerProbe, executionModel, invocationProtocol, exportName, generations, targets, backends,
  autoDownload, publishRawWasm, forceRebuild, maxParallel, protocolOptions, setModel, setProtocol,
  applyConfig, submitting,
} = form

// Batch multi-file mode
const batchMode = ref(false)
const batchFiles = ref<File[]>([])
const batchInputRef = ref<HTMLInputElement | null>(null)

// Preset saving / editing dialog
const presetDialogOpen = ref(false)
const editingPreset = ref<BuildPreset | null>(null)
const presetName = ref('')
const presetDesc = ref('')
const presetSyncFormConfig = ref(true)
const generationsValid = ref(true)

const hostRecommendation = computed(() =>
  recommendHostBuildPreset(
    form.defaults.data.value?.service.buildHost,
    form.defaults.data.value?.service.offline,
  ),
)

const matchingPresetByName = computed(() => {
  const normalized = presetName.value.trim().toLowerCase()
  if (!normalized) return null
  return presets.value.find(
    (p) => p.name.trim().toLowerCase() === normalized && p.id !== editingPreset.value?.id,
  ) || null
})
const presetSaving = computed(() => savePresetTask.pending.value || updatePresetTask.pending.value)

// Build diff comparison
const diffLeft = ref('')
const diffRight = ref('')
const diffDialogOpen = ref(false)
const diffReport = computed<BuildDiffReport | null>(() => diffTask.data.value)

const error = computed(() =>
  [form.error.value, resource.error.value, savePresetTask.error.value, updatePresetTask.error.value, deleteTask.error.value, diffTask.error.value]
    .filter(Boolean)
    .join('\n'),
)
const defaultsError = form.defaults.error

const tabItems = computed(() => [
  { id: 'create', label: t('新建构建', 'New build'), icon: 'plus' },
  { id: 'history', label: t('任务记录', 'Job history'), icon: 'jobs', count: jobs.value.length },
])

const statusFilters = computed(() => [
  { id: 'all', label: t('全部', 'All'), count: jobs.value.length },
  { id: 'active', label: t('进行中', 'Active'), count: activeCount.value },
  { id: 'succeeded', label: t('成功', 'Succeeded'), count: jobs.value.filter((j) => j.status === 'succeeded').length },
  { id: 'failed', label: t('失败', 'Failed'), count: jobs.value.filter((j) => j.status === 'failed').length },
  { id: 'cancelled', label: t('已取消', 'Cancelled'), count: jobs.value.filter((j) => j.status === 'cancelled').length },
])

const columns = computed<TableColumn[]>(() => [
  { key: 'status', label: t('状态', 'Status'), sortable: true, format: (value) => statusLabel(value) },
  { key: 'inputName', label: t('输入文件', 'Input file'), sortable: true },
  { key: 'inputSize', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'createdAt', label: t('创建时间', 'Created'), sortable: true, format: (value) => formatTime(value) },
  { key: 'request', label: t('配置', 'Config'), format: (value) => `${value?.executionModel || 'CORE_WASM'} / ${(value?.generations || []).join(', ') || 'current'}` },
  { key: 'actions', label: t('操作', 'Actions'), compact: true },
])

function loadJobs() { return resource.run() }

function onBatchFilesSelected(event: Event) {
  const input = event.target as HTMLInputElement
  const selected = Array.from(input.files || []).filter((f) => f.name.toLowerCase().endsWith('.wasm'))
  batchFiles.value = [...batchFiles.value, ...selected].slice(0, 25)
  input.value = ''
}

function removeBatchFile(index: number) {
  batchFiles.value = batchFiles.value.filter((_, i) => i !== index)
}

function applyPreset(preset: BuildPreset) {
  applyConfig(preset.config)
  toast.show(t(`已应用预设「${preset.name}」`, `Applied preset "${preset.name}"`), { variant: 'info' })
}

function applyHostRecommendation() {
  const rec = hostRecommendation.value
  const recBackends: ArtifactBackend[] = rec.nativeTarget ? ['CRANELIFT', 'PULLEY'] : ['PULLEY']
  targets.value = [...rec.defaultTargets]
  backends.value = recBackends
  generations.value = rec.defaultGenerations
  autoDownload.value = rec.autoDownload
  const modeText = rec.autoDownload ? t('自动下载开启', 'auto-download on') : t('离线模式', 'offline mode')
  toast.show(
    t(
      `已按本机（${rec.hostLabel} · ${modeText}）填充推荐配置：${rec.defaultGenerations} / ${rec.defaultTargets.join(', ')}`,
      `Applied host recommendation (${rec.hostLabel} · ${modeText}): ${rec.defaultGenerations} / ${rec.defaultTargets.join(', ')}`,
    ),
    { variant: 'info' },
  )
}

function currentFormConfig(): Record<string, unknown> {
  return {
    executionModel: executionModel.value,
    invocationProtocol: invocationProtocol.value,
    exportName: exportName.value.trim() || undefined,
    generationsText: generations.value,
    targets: targets.value,
    backends: backends.value,
    autoDownload: autoDownload.value,
    publishRawWasm: publishRawWasm.value,
    maxParallel: maxParallel.value,
  }
}

function openSavePresetDialog() {
  editingPreset.value = null
  presetName.value = ''
  presetDesc.value = ''
  presetSyncFormConfig.value = true
  savePresetTask.reset()
  updatePresetTask.reset()
  presetDialogOpen.value = true
}

function openEditPresetDialog(preset: BuildPreset) {
  editingPreset.value = preset
  presetName.value = preset.name
  presetDesc.value = preset.description || ''
  presetSyncFormConfig.value = true
  savePresetTask.reset()
  updatePresetTask.reset()
  presetDialogOpen.value = true
}

async function saveCurrentPreset() {
  const trimmedName = presetName.value.trim()
  if (!trimmedName) return

  if (editingPreset.value) {
    if (matchingPresetByName.value) return
    const config = presetSyncFormConfig.value
      ? currentFormConfig()
      : (editingPreset.value.config as Record<string, unknown>)
    const res = await updatePresetTask.run(editingPreset.value.id, {
      name: trimmedName,
      description: presetDesc.value.trim(),
      config,
    })
    if (res.ok) {
      presetDialogOpen.value = false
      editingPreset.value = null
      toast.show(t(`构建预设「${trimmedName}」已更新`, `Build preset "${trimmedName}" updated`), { variant: 'success' })
      await presetsTask.run()
    }
    return
  }

  const existing = matchingPresetByName.value
  const payload = {
    name: trimmedName,
    description: presetDesc.value.trim(),
    config: currentFormConfig(),
  }
  const res = existing
    ? await updatePresetTask.run(existing.id, payload)
    : await savePresetTask.run(payload)
  if (res.ok) {
    presetDialogOpen.value = false
    presetName.value = ''
    presetDesc.value = ''
    toast.show(
      existing
        ? t(`已覆盖更新预设「${trimmedName}」`, `Overwrote preset "${trimmedName}"`)
        : t(`构建预设「${trimmedName}」已保存`, `Build preset "${trimmedName}" saved`),
      { variant: 'success' },
    )
    await presetsTask.run()
  }
}

async function removePreset(preset: BuildPreset) {
  await confirm({
    title: t('删除构建预设', 'Delete build preset'),
    message: t(`确认删除预设「${preset.name}」？`, `Delete preset "${preset.name}"?`),
    confirmText: t('删除', 'Delete'),
    variant: 'danger',
    onConfirm: async () => {
      await deletePresetTask.run(preset.id)
      toast.show(t('预设已删除', 'Preset deleted'), { variant: 'success' })
      await presetsTask.run()
    },
  })
}

async function submit() {
  if (batchMode.value) {
    const result = await form.submitBatch(batchFiles.value)
    if (result.ok) {
      toast.show(t(`已批量提交 ${result.value.jobs.length} 个构建任务`, `Submitted ${result.value.jobs.length} batch build job(s)`), { variant: 'success' })
      batchFiles.value = []
      activeTab.value = 'history'
      await loadJobs()
    }
    return
  }
  const result = await form.submit()
  if (result.ok) {
    toast.show(t('构建任务已提交，等待编译', 'Build job submitted; waiting for compilation'), { variant: 'success' })
    await router.push(`/builds/${result.value.id}`)
  }
}

async function inlineCancel(id: string) {
  await cancelTask.run(id)
  toast.show(t('已请求取消构建', 'Cancellation requested'), { variant: 'warning' })
  await loadJobs()
}

async function inlineRetry(id: string) {
  const res = await retryTask.run(id)
  if (res.ok) {
    toast.show(t('已创建重试任务', 'Retry job created'), { variant: 'success' })
    await router.push(`/builds/${res.value.id}`)
  }
}

async function inlineDelete(id: string, inputName: string) {
  await confirm({
    title: t('删除构建任务', 'Delete build job'),
    message: t('删除任务记录、日志及输入副本（不影响产物仓库）。', 'Deletes job record, logs, and input copy (Artifact Store untouched).'),
    detail: `${inputName} · ${shortHash(id, 12)}`,
    confirmText: t('删除', 'Delete'),
    variant: 'danger',
    onConfirm: async () => {
      const res = await deleteTask.run(id)
      if (!res.ok) throw new Error(deleteTask.error.value || t('删除失败', 'Delete failed'))
      toast.show(t('构建任务已删除', 'Build job deleted'), { variant: 'success' })
      await loadJobs()
    },
  })
}

function selectForDiff(id: string) {
  if (!diffLeft.value) diffLeft.value = id
  else if (diffLeft.value === id) diffLeft.value = ''
  else if (diffRight.value === id) diffRight.value = ''
  else diffRight.value = id
}

async function runBuildDiff() {
  if (!diffLeft.value || !diffRight.value) return
  diffDialogOpen.value = true
  await diffTask.run(diffLeft.value, diffRight.value)
}

onMounted(() => {
  const dropped = handoff.consumeBuildFile()
  if (dropped) {
    file.value = dropped
    activeTab.value = 'create'
  }
  const cloned = handoff.consumeBuildConfig()
  if (cloned) {
    applyConfig(cloned)
    activeTab.value = 'create'
  }
  void loadJobs()
  void presetsTask.run()
})
usePolling(loadJobs, 3000, () => activeCount.value > 0 && !loading.value)
</script>

<template>
  <WlPageHeader eyebrow="Build Center" :title="t('构建中心', 'Build Center')" :description="t('上传 Wasm（支持单文件与多文件批量提交），使用构建预设、客户端魔数预检、AOT 产物复用缓存与构建对比。', 'Upload Wasm (single or batch), apply saved presets, verify binary headers client-side, reuse verified AOT cache, and diff builds.')">
    <template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" @click="loadJobs">{{ t('刷新任务', 'Refresh jobs') }}</WlButton></template>
  </WlPageHeader>
  <WlErrorState v-if="error" :title="t('构建请求失败', 'Build request failed')" :message="error" :show-retry="!!resource.error.value" @retry="loadJobs" />

  <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-builds-tabs-collapsed" :aria-label="t('构建中心视图', 'Build Center views')">
    <template v-if="activeTab === 'create'">
      <section class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h2 class="wl-section-title">{{ t('配置新的构建任务', 'Configure a new build job') }}</h2>
            <p class="wl-section-sub">{{ t('文件 → 执行契约 → 编译目标', 'File → Runtime contract → Compilation targets') }}</p>
          </div>
          <div class="wl-btn-row-tight">
            <WlButton variant="outlined" size="sm" icon="plus" @click="openSavePresetDialog">{{ t('存为预设', 'Save preset') }}</WlButton>
            <WlBadge variant="neutral">{{ targets.length ? t(`${targets.length} 个目标`, `${targets.length} targets`) : t('默认目标', 'Default targets') }}</WlBadge>
          </div>
        </div>

        <div v-if="presets.length" class="wl-form-section">
          <span class="wl-form-section-title">{{ t('构建预设', 'Saved presets') }}</span>
          <div class="wl-pill-filter-row">
            <div v-for="p in presets" :key="p.id" class="wl-preset-chip">
              <button
                type="button"
                class="wl-preset-chip-main"
                :data-wl-tooltip="p.description || t('点击应用预设', 'Click to apply preset')"
                @click="applyPreset(p)"
              >
                <WlIcon name="sparkles" :size="13" />
                <span>{{ p.name }}</span>
              </button>
              <span class="wl-preset-chip-sep" aria-hidden="true"></span>
              <button
                type="button"
                class="wl-preset-chip-action"
                :aria-label="t('编辑预设', 'Edit preset')"
                :data-wl-tooltip="t('编辑预设', 'Edit preset')"
                @click="openEditPresetDialog(p)"
              >
                <WlIcon name="edit" :size="12" />
              </button>
              <button
                type="button"
                class="wl-preset-chip-action is-danger"
                :aria-label="t('删除预设', 'Delete preset')"
                :data-wl-tooltip="t('删除预设', 'Delete preset')"
                @click="removePreset(p)"
              >
                <WlIcon name="close" :size="13" />
              </button>
            </div>
          </div>
        </div>

        <div v-if="defaultsError" class="wl-info-box">{{ t('无法读取已保存的默认参数，当前使用页面中的配置。', 'Could not read saved defaults; using the configuration on this page.') }}{{ defaultsError }}</div>

        <div class="wl-form-section">
          <div class="wl-spread">
            <span class="wl-form-section-title">{{ t('1. 输入文件', '1. Input file') }}</span>
            <WlCheckbox v-model="batchMode" :label="t('多文件批量构建模式', 'Batch multi-file mode')" :disabled="submitting" />
          </div>
          <template v-if="!batchMode">
            <WlFileDropzone
              v-model="file"
              accept=".wasm"
              icon="upload"
              :title="t('选择或拖放 .wasm / component.wasm', 'Select or drop .wasm / component.wasm')"
              :hint="t('浏览器本地预检 8 字节魔数自动识别 Core Module / Component Model', 'Inspects 8-byte header locally to auto-detect Core Module vs Component Model')"
              :disabled="submitting"
              @reject="toast.show"
            />
            <div v-if="headerProbe" class="wl-row" style="margin-top: 8px;">
              <WlBadge :variant="headerProbe.valid ? 'success' : 'error'" dot>
                {{ headerProbe.valid
                  ? (headerProbe.kind === 'component'
                    ? t(`已识别 Component Model (v${headerProbe.version})`, `Detected Component Model (v${headerProbe.version})`)
                    : t(`已识别 Core Module (v${headerProbe.version})`, `Detected Core Module (v${headerProbe.version})`))
                  : t('非标准 Wasm 魔数头 (\\0asm)', 'Invalid Wasm magic header (\\0asm)') }}
              </WlBadge>
            </div>
          </template>
          <template v-else>
            <div class="wl-row">
              <WlButton variant="outlined" icon="upload" :disabled="submitting" @click="batchInputRef?.click()">
                {{ t('添加 .wasm 文件（最多 25 个）', 'Add .wasm files (max 25)') }}
              </WlButton>
              <span class="wl-section-sub">{{ t(`已选择 ${batchFiles.length} 个文件`, `${batchFiles.length} file(s) queued`) }}</span>
              <input ref="batchInputRef" type="file" accept=".wasm" multiple style="display: none" @change="onBatchFilesSelected" />
            </div>
            <div v-if="batchFiles.length" class="wl-pill-filter-row" style="margin-top: 8px;">
              <WlBadge v-for="(f, idx) in batchFiles" :key="`${f.name}-${idx}`" variant="neutral">
                {{ f.name }} ({{ formatBytes(f.size) }})
                <button type="button" style="border:0;background:transparent;cursor:pointer;margin-left:4px;color:inherit" @click="removeBatchFile(idx)">×</button>
              </WlBadge>
            </div>
          </template>
        </div>

        <div class="wl-form-section">
          <span class="wl-form-section-title">{{ t('2. 执行契约', '2. Runtime contract') }}</span>
          <div class="wl-form-grid">
            <div class="wl-field"><label class="wl-field-label">{{ t('执行模型', 'Execution model') }}</label><WlSelect :model-value="executionModel" :options="['CORE_WASM', 'COMPONENT_MODEL']" :aria-label="t('执行模型', 'Execution model')" :disabled="submitting" @update:model-value="setModel" /></div>
            <div class="wl-field"><label class="wl-field-label">{{ t('调用协议', 'Invocation protocol') }}</label><WlSelect :model-value="invocationProtocol" :options="protocolOptions" :aria-label="t('调用协议', 'Invocation protocol')" :disabled="submitting" @update:model-value="setProtocol" /></div>
            <div class="wl-field"><label class="wl-field-label">{{ t('导出名（可选）', 'Export name (optional)') }}</label><WlInput v-model="exportName" :aria-label="t('导出名', 'Export name')" :placeholder="t('例如 run / service', 'e.g. run / service')" clearable :disabled="submitting" /></div>
            <div class="wl-field wl-span-2">
              <label class="wl-field-label">AOT generations</label>
              <AotGenerationSelector
                v-model="generations"
                aria-label="AOT generations"
                :disabled="submitting"
                @validity-change="(valid) => { generationsValid = valid }"
              />
            </div>
          </div>
          <p class="wl-field-hint">{{ t('Generation 和 Profile 由服务端 catalog 解析；不会修改已发布的兼容历史。', 'Generations and Profiles are resolved by the server catalog; published compatibility history is never modified.') }}</p>
        </div>

        <div class="wl-form-section">
          <div class="wl-spread">
            <span class="wl-form-section-title">{{ t('3. 编译目标与选项', '3. Targets and options') }}</span>
            <WlButton
              variant="tonal"
              size="sm"
              icon="wand"
              :disabled="submitting"
              :title="t(`检测本机：${hostRecommendation.hostLabel} → ${hostRecommendation.defaultTargets.join(', ')}`, `Detected host: ${hostRecommendation.hostLabel} → ${hostRecommendation.defaultTargets.join(', ')}`)"
              @click="applyHostRecommendation"
            >
              {{ t('根据本机推荐', 'Host recommended') }}
            </WlButton>
          </div>
          <div class="wl-field"><label class="wl-field-label">{{ t(`目标平台 · 已选 ${targets.length}`, `Targets · ${targets.length} selected`) }}</label><WlCheckGroup v-model="targets" :options="TARGET_OPTIONS" :disabled="submitting" show-select-all :aria-label="t('目标平台', 'Targets')" /></div>
          <div class="wl-field"><label class="wl-field-label">{{ t(`Backend · 已选 ${backends.length}`, `Backend · ${backends.length} selected`) }}</label><WlCheckGroup v-model="backends" :options="BACKEND_OPTIONS" :disabled="submitting" aria-label="Backend" /></div>
          <p v-if="!targets.length || !backends.length" class="wl-info-box">{{ t('未选择的目标或 Backend 将使用服务端默认集合，而不是跳过编译。', 'Empty target or Backend selections fall back to the server defaults instead of skipping compilation.') }}</p>
          <div class="wl-form-grid">
            <div class="wl-field"><label class="wl-field-label">{{ t('单任务并发编译数', 'Parallel compilations per job') }}</label><WlNumberInput v-model="maxParallel" :min="1" :max="16" :disabled="submitting" :aria-label="t('单任务并发编译数', 'Parallel compilations per job')" /></div>
            <div class="wl-field">
              <label class="wl-field-label">{{ t('附加选项', 'Extra options') }}</label>
              <div class="wl-stack">
                <WlCheckbox v-model="autoDownload" :label="t('自动下载缺失编译器', 'Auto-download missing compilers')" :disabled="submitting" />
                <WlCheckbox v-model="publishRawWasm" :label="t('同时发布原始 Wasm', 'Also publish raw Wasm')" :disabled="submitting" />
                <WlCheckbox v-model="forceRebuild" :label="t('跳过 AOT 产物复用缓存，强制重新编译', 'Bypass AOT cache and force recompile')" :disabled="submitting" />
              </div>
            </div>
          </div>
        </div>

        <div class="wl-form-actions">
          <p>{{ t('编译参数由服务端固定；命中已验证内容缓存的 (输入, Target, Profile) 会自动复用。', 'Compile flags are frozen on the server; verified (input, target, profile) outputs are automatically reused unless forced.') }}</p>
          <WlButton
            variant="primary"
            icon="build"
            :loading="submitting"
            :disabled="!generationsValid || (batchMode ? !batchFiles.length : !file)"
            @click="submit"
          >
            {{ submitting ? t('正在提交…', 'Submitting…') : batchMode ? t(`批量提交 (${batchFiles.length})`, `Submit batch (${batchFiles.length})`) : t('提交构建', 'Submit build') }}
          </WlButton>
        </div>
      </section>
    </template>

    <section v-else class="wl-card wl-card-spaced">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h2 class="wl-section-title">{{ t('构建任务', 'Build jobs') }}</h2>
          <p class="wl-section-sub">{{ t(`${filteredJobs.length} / ${jobs.length} 条记录 · ${activeCount} 个活跃任务`, `${filteredJobs.length} / ${jobs.length} records · ${activeCount} active`) }}</p>
        </div>
        <div class="wl-btn-row-tight">
          <WlButton v-if="diffLeft && diffRight" variant="primary" size="sm" icon="layers" :loading="diffTask.pending.value" @click="runBuildDiff">
            {{ t('对比已选 2 项', 'Diff selected (2)') }}
          </WlButton>
          <WlButton v-if="diffLeft || diffRight" variant="text" size="sm" @click="diffLeft = ''; diffRight = ''">{{ t('清空对比选择', 'Clear diff') }}</WlButton>
          <WlBadge v-if="activeCount" variant="info" dot>{{ t('自动刷新', 'Auto-refresh') }}</WlBadge>
        </div>
      </div>

      <div class="wl-pill-filter-row" style="margin-bottom: 12px;">
        <WlButton
          v-for="item in statusFilters"
          :key="item.id"
          :variant="statusFilter === item.id ? 'primary' : 'outlined'"
          size="sm"
          @click="statusFilter = item.id"
        >
          {{ item.label }} ({{ item.count }})
        </WlButton>
      </div>

      <WlTable
        :columns="columns"
        :rows="filteredJobs"
        row-key="id"
        :loading="loading"
        searchable
        :search-fields="['id', 'inputName', 'inputSha256', 'status']"
        :search-placeholder="t('搜索任务 ID、状态或输入文件', 'Search job ID, status, or input file')"
        :page-size="15"
        clickable-rows
        :aria-label="t('构建任务', 'Build jobs')"
        empty-icon="build"
        :empty-text="t('还没有构建任务', 'No build jobs yet')"
        :empty-description="t('选择文件并提交任务后，可在这里查看执行状态。', 'Select a file and submit a job to see its status here.')"
        @row-click="(row) => router.push(`/builds/${row.id}`)"
      >
        <template #cell-status="{ row }"><WlBadge :variant="statusVariant(row.status)" dot>{{ statusLabel(row.status) }}</WlBadge></template>
        <template #cell-actions="{ row }">
          <div class="wl-btn-row-tight" @click.stop>
            <WlButton
              :variant="diffLeft === row.id || diffRight === row.id ? 'primary' : 'text'"
              size="sm"
              @click="selectForDiff(row.id)"
            >
              {{ diffLeft === row.id ? 'A' : diffRight === row.id ? 'B' : t('对比', 'Diff') }}
            </WlButton>
            <WlButton v-if="isActiveBuild(row.status)" variant="danger" size="sm" icon="close" @click="inlineCancel(row.id)">{{ t('取消', 'Cancel') }}</WlButton>
            <WlButton v-else variant="tonal" size="sm" icon="refresh" @click="inlineRetry(row.id)">{{ t('重试', 'Retry') }}</WlButton>
            <WlButton v-if="!isActiveBuild(row.status)" variant="text" size="sm" icon="delete" :aria-label="t('删除', 'Delete')" @click="inlineDelete(row.id, row.inputName)" />
          </div>
        </template>
        <template #empty-action><WlButton variant="primary" size="sm" icon="plus" @click="activeTab = 'create'">{{ t('新建构建', 'New build') }}</WlButton></template>
      </WlTable>
    </section>
  </WlVerticalTabs>

  <WlDialog
    :open="presetDialogOpen"
    :title="editingPreset ? t('编辑构建预设', 'Edit build preset') : t('保存构建预设', 'Save build preset')"
    @close="presetDialogOpen = false"
  >
    <div class="wl-stack">
      <div class="wl-field"><label class="wl-field-label">{{ t('预设名称', 'Preset name') }}</label><WlInput v-model="presetName" :placeholder="t('例如 Android + Linux 生产构建', 'e.g. Android + Linux Release')" /></div>
      <div class="wl-field"><label class="wl-field-label">{{ t('说明（可选）', 'Description (optional)') }}</label><WlInput v-model="presetDesc" :placeholder="t('简短备注', 'Short note')" /></div>
      <WlCheckbox
        v-if="editingPreset"
        v-model="presetSyncFormConfig"
        :label="t('同时用当前构建表单的目标与选项覆盖此预设配置', 'Also update preset targets & options from current build form')"
      />
      <div v-if="matchingPresetByName && !editingPreset" class="wl-info-box" role="status">
        {{ t(`已存在同名预设「${matchingPresetByName.name}」，点击「覆盖更新」将直接修改该预设，不会重复新建。`, `Preset "${matchingPresetByName.name}" already exists. Clicking "Overwrite" updates it in place instead of creating a duplicate.`) }}
      </div>
      <div v-if="matchingPresetByName && editingPreset" class="wl-gen-error-box" role="alert">
        <WlIcon name="alert" :size="14" />
        <span>{{ t(`预设名称「${matchingPresetByName.name}」已被其他预设使用，请更换名称。`, `Preset name "${matchingPresetByName.name}" is already used by another preset.`) }}</span>
      </div>
      <div class="wl-form-actions">
        <span></span>
        <WlButton
          variant="primary"
          icon="check"
          :loading="presetSaving"
          :disabled="!presetName.trim() || (!!editingPreset && !!matchingPresetByName)"
          @click="saveCurrentPreset"
        >
          {{
            editingPreset
              ? t('更新预设', 'Update preset')
              : matchingPresetByName
                ? t('覆盖更新', 'Overwrite')
                : t('保存', 'Save')
          }}
        </WlButton>
      </div>
    </div>
  </WlDialog>

  <WlDialog :open="diffDialogOpen" :title="t('构建产物对比 (Build Diff)', 'Build Diff')" @close="diffDialogOpen = false">
    <div v-if="diffReport" class="wl-stack">
      <dl class="wl-kv">
        <div class="wl-kv-item"><dt>A ({{ shortHash(diffReport.left.id, 8) }})</dt><dd>{{ diffReport.left.inputName }} · {{ formatBytes(diffReport.left.inputSize) }}</dd></div>
        <div class="wl-kv-item"><dt>B ({{ shortHash(diffReport.right.id, 8) }})</dt><dd>{{ diffReport.right.inputName }} · {{ formatBytes(diffReport.right.inputSize) }}</dd></div>
        <div class="wl-kv-item is-wide">
          <dt>{{ t('产物总大小变化', 'Total output delta') }}</dt>
          <dd :class="diffReport.totalOutputSize.delta > 0 ? 'wl-delta-pos' : diffReport.totalOutputSize.delta < 0 ? 'wl-delta-neg' : ''">
            {{ formatBytes(diffReport.totalOutputSize.left) }} → {{ formatBytes(diffReport.totalOutputSize.right) }}
            ({{ diffReport.totalOutputSize.delta >= 0 ? '+' : '' }}{{ formatBytes(diffReport.totalOutputSize.delta) }})
          </dd>
        </div>
      </dl>
      <WlTable
        :columns="[
          { key: 'key', label: t('产物单元', 'Output unit') },
          { key: 'status', label: t('状态', 'Status'), compact: true },
          { key: 'leftBytes', label: 'A', align: 'right', format: (v) => formatBytes(v) },
          { key: 'rightBytes', label: 'B', align: 'right', format: (v) => formatBytes(v) },
          { key: 'deltaBytes', label: t('变化', 'Delta'), align: 'right' },
        ]"
        :rows="diffReport.outputs"
        row-key="key"
        :page-size="15"
      >
        <template #cell-status="{ row }"><WlBadge :variant="row.status === 'identical' ? 'neutral' : row.status === 'shrunk' ? 'success' : row.status === 'grown' ? 'warning' : 'info'">{{ row.status }}</WlBadge></template>
        <template #cell-deltaBytes="{ row }"><span :class="row.deltaBytes > 0 ? 'wl-delta-pos' : row.deltaBytes < 0 ? 'wl-delta-neg' : ''">{{ row.deltaBytes >= 0 ? '+' : '' }}{{ formatBytes(row.deltaBytes) }}</span></template>
      </WlTable>
    </div>
  </WlDialog>
</template>
