<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import { useRoute } from 'vue-router'
import {
  WlBadge, WlButton, WlCheckbox, WlEmptyState, WlErrorState, WlIcon, WlInput, WlKpiCard,
  WlNumberInput, WlPageHeader, WlReveal, WlSkeleton, WlTable, WlVerticalTabs, type TableColumn,
} from '../components/ui'
import { useTabQuery } from '../composables/useTabQuery'
import { useBuildDetails } from '../features/builds/useBuildDetails'
import { useClipboard } from '../composables/useClipboard'
import { backendVariant, formatVariant, statusLabel, statusVariant, targetTagLabel, targetVariant } from '../utils/build'
import { formatBytes, formatTime, shortHash, triggerDownload } from '../utils/format'
import { t } from '../i18n'

const route = useRoute()
const jobId = computed(() => String(route.params.id || ''))
const {
  job, record, busy, active, error, logs, autoScroll, logPanel, signForm,
  loadJob, cancel, retry, removeJob, cloneConfig, previewManifest, signManifest, inspectSignedManifest,
  loading, signing, previewing, previewResult, signResult, bundling, bundlingSigned, signingConfigured,
  downloadOutput, downloadPackage, downloadSignedBundle, downloadBundle,
} = useBuildDetails(jobId)
const { lines: logLines, text: logsText, error: logError, connection, omitted } = logs
const copyText = useClipboard()
const activeTab = useTabQuery('overview', ['overview', 'outputs', 'compiler', 'manifest'])
const compileOptionsOpen = ref(false)
const compileOptionsPanelId = useId()
const logSearch = ref('')
const logShowLineNumbers = ref(true)
const logWrap = ref(true)

const outputs = computed(() => record.value?.compiledOutputs || [])
const totalOutputBytes = computed(() => outputs.value.reduce((sum, item) => sum + item.sizeBytes, 0))
const profiles = computed(() => record.value?.resolvedProfiles || [])
const provenance = computed(() => record.value?.compilerProvenance || [])

const indexedLogLines = computed(() => {
  const q = logSearch.value.trim().toLowerCase()
  return logLines.value
    .map((line, idx) => ({ num: idx + 1, line, match: q ? line.toLowerCase().includes(q) : false }))
    .filter((entry) => !q || entry.match)
})

function downloadLogFile() {
  if (!logsText.value) return
  const blob = new Blob([logsText.value], { type: 'text/plain;charset=utf-8' })
  triggerDownload(blob, `wasmline-build-${jobId.value.slice(0, 12)}.log`)
}

const tabItems = computed(() => [
  { id: 'overview', label: t('日志与契约', 'Logs & contract'), icon: 'terminal' },
  { id: 'outputs', label: t('编译产物', 'Compiled outputs'), icon: 'package', count: outputs.value.length },
  { id: 'compiler', label: t('编译器来源', 'Compiler provenance'), icon: 'shield', count: profiles.value.length },
  { id: 'manifest', label: t('签名 manifest', 'Signed manifest'), icon: 'sign' },
])
const connectionLabel = computed(() => ({
  idle: t('尚未连接', 'Not connected'),
  connecting: t('正在连接', 'Connecting'),
  live: t('实时日志', 'Live log'),
  closed: t('已保存日志', 'Saved log'),
  error: t('等待重连', 'Waiting to reconnect'),
}[connection.value]))
const outputColumns = computed<TableColumn[]>(() => [
  { key: 'format', label: t('格式', 'Format'), compact: true },
  { key: 'normalizedTarget', label: t('目标架构', 'Target'), compact: true },
  { key: 'artifactBackend', label: 'Backend', compact: true },
  { key: 'sizeBytes', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'sha256', label: t('操作', 'Actions'), compact: true },
])
const profileColumns = computed<TableColumn[]>(() => [
  { key: 'artifactBackend', label: 'Backend', compact: true },
  { key: 'wasmtimeVersion', label: 'Wasmtime', compact: true },
  { key: 'wasmtimeDistributionVersion', label: 'Distribution' },
  { key: 'id', label: 'Profile ID', compact: true },
])
const provenanceColumns = computed<TableColumn[]>(() => [
  { key: 'buildHost', label: 'Build host', compact: true },
  { key: 'wasmtimeVersion', label: 'Wasmtime', compact: true },
  { key: 'profileId', label: 'Profile ID', compact: true },
  { key: 'compilerArchiveSha256', label: t('校验摘要', 'Checksums'), compact: true },
])
</script>

<template>
  <WlPageHeader back-to="/builds" :back-label="t('返回构建中心', 'Back to Build Center')" :title="t('构建详情', 'Build Details')" :description="t('实时检索与导出日志、打包构建产物（不含 manifest.wlm），或签名 manifest.wlm 后下载完整发布包。', 'Search and export build logs, package compiled artifacts (without manifest.wlm), or sign manifest.wlm to download a full release bundle.')">
    <template #title-extra>
      <WlBadge variant="neutral">{{ shortHash(jobId, 16) }}</WlBadge>
      <WlBadge v-if="job" :variant="statusVariant(job.status)" dot>{{ statusLabel(job.status) }}</WlBadge>
    </template>
    <template #actions>
      <WlButton v-if="job" variant="outlined" size="sm" icon="wasm" :to="`/wasm?sha=${encodeURIComponent(job.inputSha256)}`">{{ t('分析输入', 'Analyze input') }}</WlButton>
      <WlButton v-if="job" variant="outlined" size="sm" icon="copy" @click="cloneConfig">{{ t('复用配置', 'Clone config') }}</WlButton>
      <WlButton
        v-if="record"
        variant="tonal"
        size="sm"
        icon="download"
        :loading="bundling"
        :title="t('仅打包编译产物、build-record.json 与 debug/artifact-index.json（不含 manifest.wlm；完整发布包请在签名后下载）', 'Packages compiled outputs, build-record.json, and debug/artifact-index.json (excludes manifest.wlm; sign to download a full release bundle)')"
        @click="downloadBundle('standard')"
      >
        {{ t('打包产物 (.zip)', 'Artifacts (.zip)') }}
      </WlButton>
      <WlButton v-if="job && !active" variant="tonal" size="sm" icon="refresh" :loading="busy" @click="retry">{{ t('重试', 'Retry') }}</WlButton>
      <WlButton v-if="job && active" variant="danger" size="sm" icon="close" :disabled="busy" @click="cancel">{{ t('取消任务', 'Cancel job') }}</WlButton>
      <WlButton v-if="job && !active" variant="danger" size="sm" icon="delete" :disabled="busy" @click="removeJob">{{ t('删除', 'Delete') }}</WlButton>
      <WlButton variant="outlined" size="sm" icon="refresh" :loading="loading" @click="loadJob">{{ t('刷新', 'Refresh') }}</WlButton>
    </template>
  </WlPageHeader>

  <WlErrorState v-if="error" :title="t('构建请求或操作失败', 'Build request or operation failed')" :message="error" @retry="loadJob" />
  <WlSkeleton v-if="loading && !job" variant="kpi" :count="4" />

  <div v-if="job" class="wl-stack-lg">
    <WlErrorState v-if="job.error" :title="t('构建执行失败', 'Build execution failed')" :message="job.error" :show-retry="false" />
    <div class="wl-kpi-grid">
      <WlKpiCard :label="t('输入文件', 'Input file')" icon="file" :value="job.inputName" size="sm" :sub="formatBytes(job.inputSize)" />
      <WlKpiCard :label="t('已记录产物', 'Recorded outputs')" icon="package" :value="record ? outputs.length : '—'" :sub="record ? t(`${profiles.length} 个记录中的 Profile`, `${profiles.length} Profiles in record`) : t('未生成构建记录', 'No build record yet')" />
      <WlKpiCard :label="t('产物总大小', 'Total output size')" icon="cache" :value="record ? formatBytes(totalOutputBytes) : '—'" :sub="record && job.inputSize > 0 ? t(`约为输入的 ${(totalOutputBytes / job.inputSize).toFixed(1)}×`, `~${(totalOutputBytes / job.inputSize).toFixed(1)}× input size`) : t('等待编译完成', 'Waiting for outputs')" />
      <WlKpiCard :label="t('创建时间', 'Created')" icon="jobs" :value="formatTime(job.createdAt)" size="sm" :sub="t(`更新于 ${formatTime(job.updatedAt)}`, `Updated ${formatTime(job.updatedAt)}`)" />
    </div>

    <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-build-detail-tabs-collapsed" :aria-label="t('构建详情视图', 'Build detail views')">
      <template v-if="activeTab === 'overview'">
        <section class="wl-card wl-card-spaced">
          <div class="wl-section-head">
            <div class="wl-section-head-main">
              <h2 class="wl-section-title">{{ t('构建日志', 'Build logs') }}</h2>
              <span class="wl-section-sub">{{ indexedLogLines.length }} / {{ logLines.length }} {{ t('行', 'lines') }} · {{ connectionLabel }}</span>
            </div>
            <div class="wl-btn-row-tight">
              <WlInput v-model="logSearch" size="sm" prefix-icon="search" clearable :placeholder="t('筛选日志…', 'Filter logs…')" style="width: 180px;" />
              <WlButton variant="text" size="sm" icon="download" :disabled="!logsText" @click="downloadLogFile">.log</WlButton>
              <WlButton variant="text" size="sm" icon="copy" :disabled="!logsText" @click="copyText(logsText, t('可见日志', 'visible logs'))">{{ t('复制', 'Copy') }}</WlButton>
            </div>
          </div>
          <WlErrorState v-if="logError" :title="t('日志流连接失败', 'Log stream connection failed')" :message="logError" @retry="logs.reload" />
          <div ref="logPanel" class="wl-log" :class="{ 'is-wrap': logWrap }" role="log" aria-live="polite" :aria-label="t('构建日志', 'Build logs')">
            <template v-if="indexedLogLines.length">
              <div
                v-for="entry in indexedLogLines"
                :key="entry.num"
                class="wl-log-line"
                :class="{
                  'is-error': entry.line.includes('[error]') || entry.line.toLowerCase().includes('failed'),
                  'is-cache': entry.line.includes('[cache]'),
                  'is-match': entry.match,
                }"
              >
                <span v-if="logShowLineNumbers" class="wl-log-num">{{ entry.num }}</span>
                <span>{{ entry.line }}</span>
              </div>
            </template>
            <div v-else class="wl-log-empty">{{ logSearch ? t('没有匹配的日志行', 'No log lines match your filter') : active ? t('等待构建日志…', 'Waiting for build logs…') : t('此任务没有日志', 'This job has no logs') }}</div>
          </div>
          <div class="wl-spread">
            <div class="wl-row">
              <WlCheckbox v-model="autoScroll" :label="t('跟随新日志', 'Follow logs')" />
              <WlCheckbox v-model="logShowLineNumbers" :label="t('行号', 'Line numbers')" />
              <WlCheckbox v-model="logWrap" :label="t('自动换行', 'Wrap')" />
            </div>
            <span v-if="omitted" class="wl-section-sub">{{ t('已省略较早或过长的内容，保留最近最多 10,000 行。', 'Earlier or oversized content was omitted; keeping up to 10,000 lines.') }}</span>
            <WlButton v-if="outputs.length" variant="tonal" size="sm" icon="package" @click="activeTab = 'outputs'">{{ t('查看产物', 'View outputs') }}</WlButton>
          </div>
        </section>

        <section class="wl-card wl-card-spaced">
          <div class="wl-section-head">
            <div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('请求与执行契约', 'Request & runtime contract') }}</h2><span class="wl-section-sub">{{ t('提交时的配置快照', 'Configuration snapshot at submission') }}</span></div>
            <WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="job.inputSha256" data-wl-tooltip-mono="true" @click="copyText(job.inputSha256, t('输入摘要', 'Input SHA-256'))">{{ t('复制输入摘要', 'Copy input digest') }}</WlButton>
          </div>
          <dl class="wl-kv">
            <div class="wl-kv-item"><dt>{{ t('执行模型', 'Execution model') }}</dt><dd>{{ record?.runtimeContract?.executionModel ?? job.request?.executionModel }}</dd></div>
            <div class="wl-kv-item"><dt>{{ t('调用协议', 'Invocation protocol') }}</dt><dd>{{ record?.runtimeContract?.invocationProtocol ?? job.request?.invocationProtocol }}</dd></div>
            <div class="wl-kv-item"><dt>{{ t('导出名', 'Export name') }}</dt><dd><template v-if="record?.runtimeContract?.exportName || job.request?.exportName">{{ record?.runtimeContract?.exportName || job.request?.exportName }}</template><span v-else class="wl-kv-empty">{{ t('默认', 'Default') }}</span></dd></div>
            <div class="wl-kv-item"><dt>Generations</dt><dd>{{ (record?.selectedAotGenerations || []).join(', ') || job.request?.generations?.join(', ') || 'current' }}</dd></div>
            <div class="wl-kv-item is-wide"><dt>{{ t('请求目标', 'Requested targets') }}</dt><dd><div v-if="(record?.requestedTargets || job.request?.targets || []).length" class="wl-tag-group"><WlBadge v-for="target in (record?.requestedTargets || job.request?.targets || [])" :key="target" :variant="targetVariant(target)">{{ targetTagLabel(target) }}</WlBadge></div><span v-else class="wl-kv-empty">{{ t('服务端默认集合', 'Server default set') }}</span></dd></div>
          </dl>
          <div v-if="record?.compileOptions" class="wl-chart-data" :class="{ 'is-open': compileOptionsOpen }">
            <button type="button" class="wl-chart-data-toggle" :aria-expanded="compileOptionsOpen" :aria-controls="compileOptionsPanelId" @click="compileOptionsOpen = !compileOptionsOpen">
              <span class="wl-chart-data-chevron" aria-hidden="true"><WlIcon name="chevron-right" :size="14" /></span>
              <span>{{ t('查看冻结编译参数', 'View frozen compile options') }}</span>
            </button>
            <WlReveal :show="compileOptionsOpen">
              <div :id="compileOptionsPanelId" class="wl-chart-data-body">
                <div class="wl-code-block">{{ JSON.stringify(record.compileOptions, null, 2) }}</div>
              </div>
            </WlReveal>
          </div>
        </section>
      </template>

      <section v-else-if="activeTab === 'outputs'" class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('编译产物', 'Compiled outputs') }}</h2><span class="wl-section-sub">{{ t(`${outputs.length} 个单元 · 打包产物不含 manifest.wlm，均附带 debug/artifact-index.json`, `${outputs.length} units · artifact bundles exclude manifest.wlm and include debug/artifact-index.json`) }}</span></div>
          <div v-if="outputs.length" class="wl-btn-row-tight">
            <WlButton
              variant="outlined"
              size="sm"
              icon="download"
              :loading="bundling"
              :title="t('按平台与后端易读命名导出，并附带 debug/artifact-index.json', 'Export with human-readable target/backend filenames plus debug/artifact-index.json')"
              @click="downloadBundle('readable')"
            >
              {{ t('按平台命名 (.zip)', 'Readable names (.zip)') }}
            </WlButton>
            <WlButton
              variant="tonal"
              size="sm"
              icon="package"
              :loading="bundling"
              :title="t('Wasmline 标准 CAS 路径（artifacts/sha256/...），附带 build-record.json 与 debug/artifact-index.json', 'Wasmline standard CAS layout (artifacts/sha256/...), build-record.json, and debug/artifact-index.json')"
              @click="downloadBundle('standard')"
            >
              {{ t('标准 CAS 产物包 (.zip)', 'Standard CAS (.zip)') }}
            </WlButton>
          </div>
        </div>
        <WlTable :columns="outputColumns" :rows="outputs" row-key="sha256" searchable :search-fields="['sha256', 'aotCompatibilityProfileId', 'normalizedTarget', 'format', 'artifactBackend']" :search-placeholder="t('搜索目标、格式、Profile 或 SHA-256', 'Search target, format, Profile, or SHA-256')" :page-size="15" :aria-label="t('编译产物', 'Compiled outputs')" :empty-text="t('没有编译产物', 'No compiled outputs')" :empty-description="t('任务完成后，生成的 AOT 和原始 Wasm 产物会显示在这里。', 'AOT and raw Wasm outputs appear here after the job completes.')">
          <template #cell-format="{ row }"><WlBadge :variant="formatVariant(row.format)">{{ row.format }}</WlBadge></template>
          <template #cell-normalizedTarget="{ row }"><WlBadge v-if="row.normalizedTarget" :variant="targetVariant(row.normalizedTarget)">{{ targetTagLabel(row.normalizedTarget) }}</WlBadge><span v-else class="wl-cell-empty">{{ t('通用', 'Any') }}</span></template>
          <template #cell-artifactBackend="{ row }"><WlBadge v-if="row.artifactBackend" :variant="backendVariant(row.artifactBackend)">{{ row.artifactBackend }}</WlBadge><span v-else class="wl-cell-empty">{{ t('无', '—') }}</span></template>
          <template #cell-sha256="{ row }"><div class="wl-btn-row-tight"><WlButton variant="tonal" size="sm" icon="download" @click="downloadOutput(row.sha256, row.format)">{{ t('下载', 'Download') }}</WlButton><WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="row.sha256" data-wl-tooltip-mono="true" :aria-label="t('复制 SHA-256', 'Copy SHA-256')" @click="copyText(row.sha256, 'SHA-256')" /></div></template>
        </WlTable>
      </section>

      <template v-else-if="activeTab === 'compiler'">
        <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('已解析 Profiles', 'Resolved Profiles') }}</h2><span class="wl-section-sub">{{ t('完整 Profile ID 精确匹配，不放宽兼容性', 'Exact match on full Profile ID; compatibility is never relaxed') }}</span></div><WlTable :columns="profileColumns" :rows="profiles" row-key="id" :aria-label="t('已解析 Profiles', 'Resolved Profiles')" :empty-text="t('没有已解析的 Profile', 'No resolved Profiles')">
          <template #cell-artifactBackend="{ row }"><WlBadge :variant="backendVariant(row.artifactBackend)">{{ row.artifactBackend }}</WlBadge></template>
          <template #cell-id="{ row }"><WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="row.id" data-wl-tooltip-mono="true" @click.stop="copyText(row.id, 'Profile ID')">{{ t('复制 ID', 'Copy ID') }}</WlButton></template>
        </WlTable></section>
        <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('编译器来源', 'Compiler Provenance') }}</h2><span class="wl-section-sub">{{ t('已使用的编译器来源与摘要', 'Compiler sources and digests used') }}</span></div><WlTable :columns="provenanceColumns" :rows="provenance" row-key="profileId" :aria-label="t('编译器来源', 'Compiler provenance')" :empty-text="t('没有编译器来源记录', 'No compiler provenance records')">
          <template #cell-buildHost="{ row }"><WlBadge :variant="targetVariant(row.buildHost)">{{ targetTagLabel(row.buildHost) }}</WlBadge></template>
          <template #cell-profileId="{ row }"><WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="row.profileId" data-wl-tooltip-mono="true" @click.stop="copyText(row.profileId, 'Profile ID')">{{ t('复制 ID', 'Copy ID') }}</WlButton></template>
          <template #cell-compilerArchiveSha256="{ row }"><div class="wl-btn-row-tight"><WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="row.compilerArchiveSha256" data-wl-tooltip-mono="true" @click.stop="copyText(row.compilerArchiveSha256, 'Archive SHA-256')">{{ t('归档摘要', 'Archive') }}</WlButton><WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="row.compilerExecutableSha256" data-wl-tooltip-mono="true" @click.stop="copyText(row.compilerExecutableSha256, 'Executable SHA-256')">{{ t('二进制摘要', 'Binary') }}</WlButton></div></template>
        </WlTable></section>
      </template>

      <section v-else class="wl-card wl-card-spaced">
        <WlEmptyState v-if="job.status !== 'succeeded' || !record" icon="sign" :title="t('构建成功后可以签名', 'Signing is available after a successful build')" :description="t('服务端从已完成的构建记录生成运行契约与产物清单，私钥不会传到浏览器。', 'The server generates the runtime contract and artifact list from the completed build record; private keys never reach the browser.')" />
        <template v-else>
          <div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('签名 manifest.wlm', 'Sign manifest.wlm') }}</h2><span class="wl-section-sub">{{ t('Ed25519 · 支持预检预览与 RAW_EXPORT RawAbiMetadata 自动填充', 'Ed25519 · supports dry-run preview & automatic RAW_EXPORT RawAbiMetadata') }}</span></div>
          <div v-if="signingConfigured === false" class="wl-info-box">{{ t('服务端未配置签名密钥。可在 wlm 检查器 → 密钥管理生成 Ed25519 密钥对后通过 --signing-key 启动，仍可先点击「预览 Manifest」进行干跑校验。', 'No signing key is configured on the server. Generate an Ed25519 keypair in wlm Inspector → Key Manager and pass --signing-key; you can still run Dry-run Preview now.') }}</div>
          <div class="wl-form-grid">
            <div class="wl-field"><label class="wl-field-label">pluginId</label><WlInput v-model="signForm.pluginId" aria-label="pluginId" placeholder="crow.wasmline.demo" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">version</label><WlInput v-model="signForm.version" aria-label="version" placeholder="1.0.0" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">versionCode</label><WlNumberInput v-model="signForm.versionCode" :min="0" aria-label="versionCode" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">{{ t('显示名称（可选）', 'Display name (optional)') }}</label><WlInput v-model="signForm.displayName" :aria-label="t('显示名称', 'Display name')" :placeholder="t('插件显示名称', 'Plugin display name')" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">{{ t('作者（可选）', 'Author (optional)') }}</label><WlInput v-model="signForm.author" :aria-label="t('作者', 'Author')" :placeholder="t('作者名称', 'Author name')" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">{{ t('公钥标识（可选）', 'Public key ID (optional)') }}</label><WlInput v-model="signForm.publicKeyId" :aria-label="t('公钥标识', 'Public key ID')" placeholder="publicKeyId" :disabled="signing" /></div>
            <div class="wl-field wl-span-2"><label class="wl-field-label">{{ t('描述（可选）', 'Description (optional)') }}</label><WlInput v-model="signForm.description" :aria-label="t('插件描述', 'Plugin description')" :placeholder="t('插件描述', 'Plugin description')" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">{{ t('图标 URL（可选）', 'Icon URL (optional)') }}</label><WlInput v-model="signForm.iconUrl" :aria-label="t('图标 URL', 'Icon URL')" placeholder="https://…" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">{{ t('主页 URL（可选）', 'Homepage URL (optional)') }}</label><WlInput v-model="signForm.homePageUrl" :aria-label="t('主页 URL', 'Homepage URL')" placeholder="https://…" :disabled="signing" /></div>
          </div>
          <div class="wl-form-actions">
            <p>{{ t('运行契约和产物来自当前构建记录。', 'The runtime contract and artifacts come from the current build record.') }}</p>
            <div class="wl-btn-row-tight">
              <WlButton variant="outlined" icon="search" :loading="previewing" :disabled="!signForm.pluginId.trim() || !signForm.version.trim()" @click="previewManifest">{{ t('预览 Manifest', 'Dry-run preview') }}</WlButton>
              <WlButton variant="primary" icon="shield" :loading="signing" :disabled="!signForm.pluginId.trim() || !signForm.version.trim() || signingConfigured === false" @click="signManifest">{{ t('签名 manifest.wlm', 'Sign manifest.wlm') }}</WlButton>
            </div>
          </div>

          <div v-if="previewResult" class="wl-panel" style="margin-top: 12px;">
            <div class="wl-spread">
              <div class="wl-row">
                <WlBadge :variant="previewResult.valid ? 'success' : 'error'" dot>{{ previewResult.valid ? t('Manifest 校验通过', 'Manifest valid') : t('校验失败', 'Invalid') }}</WlBadge>
                <span class="wl-section-sub">{{ formatBytes(previewResult.payloadBytes) }} · {{ previewResult.profileCount }} Profiles · {{ previewResult.targetCount }} Targets</span>
                <WlBadge v-if="previewResult.hasRawAbi" variant="info">RawAbiMetadata</WlBadge>
              </div>
              <WlButton variant="text" size="sm" icon="copy" @click="copyText(JSON.stringify(previewResult.manifest, null, 2), 'Manifest JSON')">{{ t('复制 JSON', 'Copy JSON') }}</WlButton>
            </div>
            <p v-if="previewResult.validationError" class="wl-delta-pos">{{ previewResult.validationError }}</p>
            <pre class="wl-code-block" style="max-height: 260px; overflow: auto; margin-top: 8px;">{{ JSON.stringify(previewResult.manifest, null, 2) }}</pre>
          </div>

          <div v-if="signResult" class="wl-success-box" role="status">
            <div class="wl-spread">
              <strong>{{ t('manifest.wlm 已签名并保存', 'manifest.wlm signed and saved') }}</strong>
              <div class="wl-btn-row-tight">
                <WlButton variant="primary" size="sm" icon="package" :loading="bundlingSigned" @click="downloadSignedBundle">{{ t('下载完整发布包 (.zip)', 'Download Release Bundle (.zip)') }}</WlButton>
                <WlButton variant="tonal" size="sm" icon="manifest" @click="inspectSignedManifest">{{ t('立即检查报告', 'Inspect report') }}</WlButton>
                <WlButton variant="outlined" size="sm" icon="download" @click="downloadPackage">{{ t('仅下载 manifest.wlm', 'manifest.wlm only') }}</WlButton>
              </div>
            </div>
            <div class="wl-mono">{{ signResult.sha256 }}</div>
            <div>{{ formatBytes(signResult.sizeBytes) }} · {{ t('公钥', 'Public key') }} {{ signResult.publicKeyHex }}</div>
            <div class="wl-spread">
              <span class="wl-section-sub">{{ t('完整发布包包含 manifest.wlm、artifacts/sha256/...、debug/artifact-index.json 与 SHA256SUMS。', 'Release bundle includes manifest.wlm, artifacts/sha256/..., debug/artifact-index.json, and SHA256SUMS.') }}</span>
              <WlButton variant="text" size="sm" icon="copy" @click="copyText(signResult.sha256, t('包摘要', 'package digest'))">{{ t('复制 SHA-256', 'Copy SHA-256') }}</WlButton>
            </div>
          </div>
        </template>
      </section>
    </WlVerticalTabs>
  </div>
  <WlEmptyState v-else-if="!loading && !error" icon="build" :title="t('未找到构建任务', 'Build job not found')" :description="t('返回构建中心查看任务列表。', 'Return to Build Center to view the job list.')" />
</template>
