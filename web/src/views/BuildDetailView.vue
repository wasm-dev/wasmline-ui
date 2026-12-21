<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { WlBadge, WlButton, WlCheckbox, WlEmptyState, WlErrorState, WlInput, WlKpiCard,
  WlNumberInput, WlPageHeader, WlSkeleton, WlTable, WlVerticalTabs, type TableColumn } from '../components/ui'
import { useBuildDetails } from '../features/builds/useBuildDetails'
import { useClipboard } from '../composables/useClipboard'
import { formatVariant, statusLabel, statusVariant } from '../utils/build'
import { formatBytes, formatTime, shortHash } from '../utils/format'

const route = useRoute()
const jobId = computed(() => String(route.params.id || ''))
const { job, record, busy, active, error, logs, autoScroll, logPanel, signForm, loadJob, cancel, retry,
  loading, signing, signResult, signingConfigured, downloadOutput, downloadPackage, signManifest } = useBuildDetails(jobId)
const { lines: logLines, text: logsText, error: logError, connection, omitted } = logs
const copyText = useClipboard()
const activeTab = ref('overview')
const outputs = computed(() => record.value?.compiledOutputs || [])
const profiles = computed(() => record.value?.resolvedProfiles || [])
const provenance = computed(() => record.value?.compilerProvenance || [])
const tabItems = computed(() => [
  { id: 'overview', label: '日志与契约', icon: 'terminal' }, { id: 'outputs', label: '编译产物', icon: 'package', count: outputs.value.length },
  { id: 'compiler', label: '编译器来源', icon: 'shield', count: profiles.value.length }, { id: 'manifest', label: '签名 manifest', icon: 'sign' },
])
const connectionLabel = computed(() => ({ idle: '尚未连接', connecting: '正在连接', live: '实时日志', closed: '已保存日志', error: '等待重连' }[connection.value]))
const outputColumns: TableColumn[] = [
  { key: 'format', label: '格式' }, { key: 'normalizedTarget', label: 'Target', mono: true }, { key: 'artifactBackend', label: 'Backend' },
  { key: 'aotCompatibilityProfileId', label: 'Profile', mono: true, format: (value) => shortHash(value, 18) },
  { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) }, { key: 'sha256', label: 'SHA-256 / 下载', mono: true },
]
const profileColumns: TableColumn[] = [
  { key: 'artifactBackend', label: 'Backend' }, { key: 'wasmtimeVersion', label: 'Wasmtime' }, { key: 'wasmtimeDistributionVersion', label: 'Distribution' },
  { key: 'wasmtimeSourceRevision', label: 'Revision', mono: true, format: (value) => shortHash(value, 14) }, { key: 'id', label: 'Profile ID', mono: true, format: (value) => shortHash(value, 22) },
]
const provenanceColumns: TableColumn[] = [
  { key: 'profileId', label: 'Profile', mono: true, format: (value) => shortHash(value, 18) }, { key: 'buildHost', label: 'Build host' },
  { key: 'wasmtimeVersion', label: 'Wasmtime' }, { key: 'compilerArchiveSha256', label: 'Archive SHA-256', mono: true, format: (value) => shortHash(value, 16) },
  { key: 'compilerExecutableSha256', label: 'Executable SHA-256', mono: true, format: (value) => shortHash(value, 16) },
]
</script>

<template>
  <WlPageHeader back-to="/builds" back-label="返回构建中心" title="构建详情" description="读取构建日志与执行契约，下载产物，并使用服务端密钥签名 manifest.wlm。">
    <template #title-extra><WlBadge variant="neutral">{{ shortHash(jobId, 16) }}</WlBadge><WlBadge v-if="job" :variant="statusVariant(job.status)" dot>{{ statusLabel(job.status) }}</WlBadge></template>
    <template #actions><WlButton v-if="job" variant="outlined" icon="close" :disabled="busy || !active" @click="cancel">取消任务</WlButton><WlButton v-if="job" variant="tonal" icon="refresh" :loading="busy" :disabled="active" @click="retry">重试</WlButton><WlButton variant="outlined" icon="refresh" :loading="loading" @click="loadJob">刷新</WlButton></template>
  </WlPageHeader>
  <WlErrorState v-if="error" title="构建请求或操作失败" :message="error" @retry="loadJob" />
  <WlSkeleton v-if="loading && !job" variant="kpi" :count="4" />
  <div v-if="job" class="wl-stack-lg">
    <WlErrorState v-if="job.error" title="构建执行失败" :message="job.error" :show-retry="false" />
    <div class="wl-kpi-grid">
      <WlKpiCard label="输入文件" icon="file" :value="job.inputName" size="sm" :sub="formatBytes(job.inputSize)" />
      <WlKpiCard label="输入摘要" icon="shield" :value="shortHash(job.inputSha256, 28)" :title="job.inputSha256" size="mono" sub="SHA-256" />
      <WlKpiCard label="创建时间" icon="jobs" :value="formatTime(job.createdAt)" size="sm" :sub="`更新于 ${formatTime(job.updatedAt)}`" />
      <WlKpiCard label="已记录产物" icon="package" :value="record ? outputs.length : '—'" :sub="record ? `${profiles.length} 个记录中的 Profile` : '未生成构建记录'" />
    </div>
    <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-build-detail-tabs-collapsed" aria-label="构建详情视图">
      <template v-if="activeTab === 'overview'">
        <section class="wl-card wl-card-spaced">
          <div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">构建日志</h2><span class="wl-section-sub">{{ logLines.length }} 行 · {{ connectionLabel }}</span></div><WlButton variant="text" size="sm" icon="copy" :disabled="!logsText" @click="copyText(logsText, '可见日志')">复制可见日志</WlButton></div>
          <WlErrorState v-if="logError" title="日志流连接失败" :message="logError" @retry="logs.reload" />
          <div ref="logPanel" class="wl-log" role="log" aria-live="polite" aria-label="构建日志"><template v-if="logsText">{{ logsText }}</template><div v-else class="wl-log-empty">{{ active ? '等待构建日志…' : '此任务没有日志' }}</div></div>
          <div class="wl-spread"><WlCheckbox v-model="autoScroll" label="跟随新日志" /><span v-if="omitted" class="wl-section-sub">已省略较早或过长的内容，保留最近最多 10,000 行 / 约 209 万字符。</span><WlButton v-if="outputs.length" variant="tonal" size="sm" icon="package" @click="activeTab = 'outputs'">查看产物</WlButton></div>
        </section>
        <section class="wl-card wl-card-spaced">
          <div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">请求与执行契约</h2><span class="wl-section-sub">提交时的配置快照</span></div></div>
          <dl class="wl-kv"><dt>执行模型</dt><dd>{{ record?.runtimeContract?.executionModel ?? job.request?.executionModel }}</dd><dt>调用协议</dt><dd>{{ record?.runtimeContract?.invocationProtocol ?? job.request?.invocationProtocol }}</dd><dt>导出名</dt><dd>{{ record?.runtimeContract?.exportName || job.request?.exportName || '—' }}</dd><dt>Generations</dt><dd>{{ (record?.selectedAotGenerations || []).join(', ') || job.request?.generations?.join(', ') || 'current' }}</dd><dt>请求目标</dt><dd>{{ (record?.requestedTargets || job.request?.targets || []).join(', ') || '服务端默认集合' }}</dd></dl>
          <details v-if="record?.compileOptions" class="wl-chart-data"><summary>查看冻结编译参数</summary><div class="wl-code-block">{{ JSON.stringify(record.compileOptions, null, 2) }}</div></details>
        </section>
      </template>
      <section v-else-if="activeTab === 'outputs'" class="wl-card wl-card-spaced">
        <div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">编译产物</h2><span class="wl-section-sub">{{ outputs.length }} 个单元 · 下载请求包含当前 API token</span></div></div>
        <WlTable :columns="outputColumns" :rows="outputs" row-key="sha256" searchable search-placeholder="搜索目标、格式或摘要" :page-size="15" aria-label="编译产物" empty-text="没有编译产物" empty-description="任务完成后，生成的 AOT 和原始 Wasm 产物会显示在这里。">
          <template #cell-format="{ row }"><WlBadge :variant="formatVariant(row.format)">{{ row.format }}</WlBadge></template>
          <template #cell-sha256="{ row }"><WlButton variant="text" size="sm" icon="download" @click="downloadOutput(row.sha256, row.format)">{{ shortHash(row.sha256, 18) }}</WlButton></template>
        </WlTable>
      </section>
      <template v-else-if="activeTab === 'compiler'">
        <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">Resolved Profiles</h2><span class="wl-section-sub">完整 Profile ID 精确匹配，不放宽兼容性</span></div><WlTable :columns="profileColumns" :rows="profiles" row-key="id" aria-label="已解析 Profiles" empty-text="没有已解析的 Profile" /></section>
        <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">Compiler Provenance</h2><span class="wl-section-sub">已使用的编译器来源与摘要</span></div><WlTable :columns="provenanceColumns" :rows="provenance" row-key="profileId" aria-label="编译器来源" empty-text="没有编译器来源记录" /></section>
      </template>
      <section v-else class="wl-card wl-card-spaced">
        <WlEmptyState v-if="job.status !== 'succeeded' || !record" icon="sign" title="构建成功后可以签名" description="服务端从已完成的构建记录生成运行契约与产物清单，私钥不会传到浏览器。" />
        <template v-else>
          <div class="wl-section-head-main"><h2 class="wl-section-title">签名 manifest.wlm</h2><span class="wl-section-sub">Ed25519 · 使用服务端配置的签名密钥</span></div>
          <div v-if="signingConfigured === false" class="wl-info-box">服务端未配置签名密钥。请在启动参数或环境变量中配置，不要在浏览器输入私钥。</div>
          <div class="wl-form-grid">
            <div class="wl-field"><label class="wl-field-label">pluginId</label><WlInput v-model="signForm.pluginId" aria-label="pluginId" placeholder="crow.wasmline.demo" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">version</label><WlInput v-model="signForm.version" aria-label="version" placeholder="1.0.0" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">versionCode</label><WlNumberInput v-model="signForm.versionCode" :min="0" aria-label="versionCode" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">显示名称（可选）</label><WlInput v-model="signForm.displayName" aria-label="显示名称" placeholder="插件显示名称" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">作者（可选）</label><WlInput v-model="signForm.author" aria-label="作者" placeholder="作者名称" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">公钥标识（可选）</label><WlInput v-model="signForm.publicKeyId" aria-label="公钥标识" placeholder="publicKeyId" :disabled="signing" /></div>
            <div class="wl-field wl-span-2"><label class="wl-field-label">描述（可选）</label><WlInput v-model="signForm.description" aria-label="插件描述" placeholder="插件描述" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">图标 URL（可选）</label><WlInput v-model="signForm.iconUrl" aria-label="图标 URL" placeholder="https://…" :disabled="signing" /></div>
            <div class="wl-field"><label class="wl-field-label">主页 URL（可选）</label><WlInput v-model="signForm.homePageUrl" aria-label="主页 URL" placeholder="https://…" :disabled="signing" /></div>
          </div>
          <div class="wl-form-actions"><p>运行契约和产物来自当前构建记录。</p><WlButton variant="primary" icon="shield" :loading="signing" :disabled="!signForm.pluginId.trim() || !signForm.version.trim() || signingConfigured === false" @click="signManifest">签名 manifest.wlm</WlButton></div>
          <div v-if="signResult" class="wl-success-box" role="status"><div class="wl-spread"><strong>manifest.wlm 已签名并保存</strong><WlButton variant="outlined" size="sm" icon="download" @click="downloadPackage">下载 manifest.wlm</WlButton></div><div class="wl-mono">{{ signResult.sha256 }}</div><div>{{ formatBytes(signResult.sizeBytes) }} · 公钥 {{ signResult.publicKeyHex }}</div><WlButton variant="text" size="sm" icon="copy" @click="copyText(signResult.sha256, '包摘要')">复制 SHA-256</WlButton></div>
        </template>
      </section>
    </WlVerticalTabs>
  </div>
  <WlEmptyState v-else-if="!loading && !error" icon="build" title="未找到构建任务" description="返回构建中心查看任务列表。" />
</template>
