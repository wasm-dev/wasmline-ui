<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { WlBadge, WlButton, WlErrorState, WlKpiCard, WlSkeleton } from './ui'
import { api } from '../api/services'
import type { CleanupTarget, StorageOverview } from '../api/types'
import { useAsyncTask } from '../composables/useAsyncTask'
import { clearCachedAnalysis, getCachedAnalysis } from '../stores/analysisCache'
import { useConfirmStore } from '../stores/confirm'
import { useToastStore } from '../stores/toast'
import { formatBytes, triggerDownload } from '../utils/format'
import { STORAGE_KEYS } from '../utils/storage'
import { t } from '../i18n'

const emit = defineEmits<{ (event: 'cleaned'): void }>()

const confirm = useConfirmStore()
const toast = useToastStore()

const storageTask = useAsyncTask((signal) => api.maintenance.storage(signal))
const cleanupTask = useAsyncTask((signal, targets: CleanupTarget[]) => api.maintenance.cleanup(targets, signal))
const backupTask = useAsyncTask((signal) => api.maintenance.backup(signal))
const restoreTask = useAsyncTask((signal, payload: Record<string, unknown>) => api.maintenance.restore(payload, signal))
const restoreInputRef = ref<HTMLInputElement | null>(null)
const browserCacheVersion = ref(0)

const storage = computed<StorageOverview | null>(() => storageTask.data.value)
const busy = computed(() => cleanupTask.pending.value || backupTask.pending.value || restoreTask.pending.value)
const error = computed(() => [storageTask.error.value, cleanupTask.error.value, backupTask.error.value, restoreTask.error.value].filter(Boolean).join('\n'))

async function exportBackup() {
  if (backupTask.pending.value) return
  const res = await backupTask.run()
  if (!res.ok) return
  const blob = new Blob([JSON.stringify(res.value, null, 2)], { type: 'application/json' })
  const stamp = new Date().toISOString().slice(0, 10)
  triggerDownload(blob, `wasmline-ui-backup-${stamp}.json`)
  toast.show(t('已导出配置备份 JSON', 'Configuration backup exported'), { variant: 'success' })
}

async function onRestoreFile(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return
  try {
    const parsed = JSON.parse(await file.text()) as Record<string, unknown>
    const res = await restoreTask.run(parsed)
    if (res.ok) {
      toast.show(
        t(
          `恢复完成：${res.value.restoredPresets} 个预设、${res.value.restoredKeys} 个可信公钥`,
          `Restored ${res.value.restoredPresets} preset(s) and ${res.value.restoredKeys} trusted key(s)`,
        ),
        { variant: 'success' },
      )
      await load()
    }
  } catch {
    toast.show(t('备份文件不是有效的 JSON', 'Backup file is not valid JSON'), { variant: 'error' })
  }
}

const browserMemoryInfo = computed(() => {
  void browserCacheVersion.value
  let localBytes = 0
  let localKeys = 0
  try {
    for (let i = 0; i < localStorage.length; i++) {
      const key = localStorage.key(i)
      if (!key) continue
      localKeys++
      const val = localStorage.getItem(key) || ''
      localBytes += (key.length + val.length) * 2
    }
  } catch { /* ignore storage access errors */ }
  const cachedAnalysis = getCachedAnalysis()
  const perfMem = (performance as Performance & { memory?: { usedJSHeapSize: number; jsHeapSizeLimit: number } }).memory
  return {
    localBytes,
    localKeys,
    hasCachedAnalysis: Boolean(cachedAnalysis),
    jsHeapUsed: perfMem?.usedJSHeapSize ?? null,
    jsHeapLimit: perfMem?.jsHeapSizeLimit ?? null,
  }
})

async function load() {
  await storageTask.run()
  browserCacheVersion.value++
}

async function runServerCleanup(targets: CleanupTarget[], title: string, message: string, danger = false) {
  if (busy.value) return
  const ok = await confirm.ask({
    title,
    message,
    confirmText: t('确认清理', 'Confirm cleanup'),
    variant: danger ? 'danger' : 'primary',
    onConfirm: async () => {
      const result = await cleanupTask.run(targets)
      if (!result.ok) throw new Error(cleanupTask.error.value || t('清理失败', 'Cleanup failed'))
      storageTask.data.value = result.value.storage
      toast.show(
        result.value.freedBytes > 0
          ? t(`清理完成，已释放 ${formatBytes(result.value.freedBytes)}`, `Cleanup finished; freed ${formatBytes(result.value.freedBytes)}`)
          : t('清理完成', 'Cleanup completed'),
      )
      emit('cleaned')
    },
  })
  if (ok) browserCacheVersion.value++
}

function clearBrowserAnalysis() {
  clearCachedAnalysis()
  browserCacheVersion.value++
  toast.show(t('已释放浏览器内存中的 Wasm 分析缓存', 'Cleared in-memory Wasm analysis cache'))
}

async function clearBrowserUiPrefs() {
  await confirm.ask({
    title: t('清理浏览器界面缓存', 'Clear browser UI preferences'),
    message: t('将清除本浏览器保存的面板折叠状态、更新镜像和临时偏好（保留 API token 与主题设置）。', 'Clears collapsed tab/sidebar states and update mirror preferences in this browser (keeps API token and theme).'),
    confirmText: t('确认清理', 'Clear'),
    onConfirm: () => {
      try {
        const keep = new Set<string>([
          STORAGE_KEYS.token,
          STORAGE_KEYS.palette,
          STORAGE_KEYS.tone,
          STORAGE_KEYS.cardStyle,
          STORAGE_KEYS.customSeeds,
          STORAGE_KEYS.fontPreset,
          STORAGE_KEYS.customFont,
          STORAGE_KEYS.fontSize,
          STORAGE_KEYS.locale,
          STORAGE_KEYS.motion,
          STORAGE_KEYS.autoCheckUpdates,
          STORAGE_KEYS.updateCheckInterval,
        ])
        const toRemove: string[] = []
        for (let i = 0; i < localStorage.length; i++) {
          const key = localStorage.key(i)
          if (key && (key.startsWith('wl-') || key.startsWith('wasmline_ui_')) && !keep.has(key)) {
            toRemove.push(key)
          }
        }
        for (const key of toRemove) localStorage.removeItem(key)
      } catch { /* ignore */ }
      clearCachedAnalysis()
      browserCacheVersion.value++
      toast.show(t('已清理浏览器界面缓存', 'Browser UI cache cleared'))
    },
  })
}

onMounted(load)
</script>

<template>
  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('内存与缓存管理', 'Memory & cache management') }}</h2>
        <span class="wl-section-sub">{{ t('查看服务端进程内存、SQLite 体积与各类磁盘缓存，按项安全清理并释放空间。', 'Inspect server RSS memory, SQLite size, and disk/browser caches with targeted cleanup.') }}</span>
      </div>
      <WlButton variant="outlined" size="sm" icon="refresh" :loading="storageTask.pending.value" @click="load">
        {{ t('刷新占用', 'Refresh usage') }}
      </WlButton>
    </div>

    <WlErrorState v-if="error" :title="t('存储与缓存信息读取失败', 'Failed to inspect storage')" :message="error" @retry="load" />

    <WlSkeleton v-if="storageTask.pending.value && !storage" variant="kpi" :count="4" />

    <template v-if="storage">
      <div class="wl-kpi-grid">
        <WlKpiCard
          :label="t('服务端进程内存 (RSS)', 'Server memory (RSS)')"
          icon="mode"
          :value="storage.process.rssBytes !== null ? formatBytes(storage.process.rssBytes) : '—'"
          :sub="t(`活跃任务 ${storage.process.activeJobs} / 并发上限 ${storage.process.maxConcurrentJobs}`, `Active jobs ${storage.process.activeJobs} / max ${storage.process.maxConcurrentJobs}`)"
        />
        <WlKpiCard
          :label="t('SQLite 数据库', 'SQLite database')"
          icon="database"
          :value="formatBytes(storage.database.bytes)"
          :sub="t(`分析缓存 ${storage.database.analysisCount} 条 · ${formatBytes(storage.database.analysisBytes)}`, `${storage.database.analysisCount} analyses · ${formatBytes(storage.database.analysisBytes)}`)"
        />
        <WlKpiCard
          :label="t('编译器缓存', 'Compiler cache')"
          icon="cache"
          :value="formatBytes(storage.directories.compilerCacheBytes)"
          :sub="t(`产物 ${formatBytes(storage.directories.artifactsBytes)} · 签名包 ${formatBytes(storage.directories.packagesBytes)}`, `Artifacts ${formatBytes(storage.directories.artifactsBytes)} · Packages ${formatBytes(storage.directories.packagesBytes)}`)"
        />
        <WlKpiCard
          :label="t('构建输入与临时文件', 'Job inputs & temp files')"
          icon="folder"
          :value="formatBytes(storage.directories.jobInputsBytes + storage.directories.tempBytes)"
          :sub="t(`任务输入 ${formatBytes(storage.directories.jobInputsBytes)} · 临时 ${formatBytes(storage.directories.tempBytes)}`, `Job inputs ${formatBytes(storage.directories.jobInputsBytes)} · Temp ${formatBytes(storage.directories.tempBytes)}`)"
        />
      </div>

      <div class="wl-cleanup-list">
        <div class="wl-cleanup-item">
          <div class="wl-cleanup-meta">
            <div class="wl-row">
              <strong class="wl-cleanup-title">{{ t('Wasm 分析缓存', 'Wasm analysis cache') }}</strong>
              <WlBadge variant="neutral">{{ storage.database.analysisCount }} {{ t('条', 'items') }} · {{ formatBytes(storage.database.analysisBytes) }}</WlBadge>
            </div>
            <span class="wl-section-sub">{{ t('清理 SQLite 中缓存的 Wasm 结构与体积分析结果，下次打开时按需重新计算。', 'Clears cached Wasm analysis records in SQLite; recomputed on demand next time.') }}</span>
          </div>
          <WlButton
            variant="outlined"
            size="sm"
            icon="eraser"
            :disabled="busy || storage.database.analysisCount === 0"
            @click="runServerCleanup(['analysisCache'], t('清理 Wasm 分析缓存', 'Clear Wasm analysis cache'), t('将删除数据库中所有缓存的分析报告，不影响构建任务与产物。', 'Removes cached analysis reports from SQLite without affecting jobs or artifacts.'))"
          >
            {{ t('清理缓存', 'Clear') }}
          </WlButton>
        </div>

        <div class="wl-cleanup-item">
          <div class="wl-cleanup-meta">
            <div class="wl-row">
              <strong class="wl-cleanup-title">{{ t('已完成构建的输入文件', 'Completed build input files') }}</strong>
              <WlBadge variant="neutral">{{ formatBytes(storage.directories.jobInputsBytes) }}</WlBadge>
            </div>
            <span class="wl-section-sub">{{ t('仅清理已结束任务的原始输入备份目录，保留进行中任务与已产出产物；清理后旧任务不可“重新执行”。', 'Removes input staging files for finished jobs while preserving active jobs and artifacts.') }}</span>
          </div>
          <WlButton
            variant="outlined"
            size="sm"
            icon="eraser"
            :disabled="busy || storage.directories.jobInputsBytes === 0"
            @click="runServerCleanup(['jobInputs'], t('清理构建输入缓存', 'Clear completed job inputs'), t('将删除非活跃构建任务的输入 Wasm 副本，已编译的产物与历史记录会完整保留。', 'Deletes stored input copies for finished builds. Artifacts and job history remain intact.'))"
          >
            {{ t('清理输入', 'Clear') }}
          </WlButton>
        </div>

        <div class="wl-cleanup-item">
          <div class="wl-cleanup-meta">
            <div class="wl-row">
              <strong class="wl-cleanup-title">{{ t('残留临时文件与压缩数据库', 'Temp files & SQLite VACUUM') }}</strong>
              <WlBadge variant="neutral">{{ formatBytes(storage.directories.tempBytes) }}</WlBadge>
            </div>
            <span class="wl-section-sub">{{ t('清理中断下载残留的 .tmp / staging 文件，并执行 WAL checkpoint 与 SQLite VACUUM 回收空闲页。', 'Removes leftover .tmp/staging files and runs WAL checkpoint + SQLite VACUUM to reclaim pages.') }}</span>
          </div>
          <WlButton
            variant="outlined"
            size="sm"
            icon="sparkles"
            :disabled="busy"
            @click="runServerCleanup(['tempFiles', 'vacuumDb'], t('清理临时文件并压缩数据库', 'Clean temp files & compact SQLite'), t('立即清理残留临时文件并执行 SQLite VACUUM 回收磁盘与内存页。', 'Cleans temporary files and runs SQLite VACUUM to reclaim space.'))"
          >
            {{ t('清理并压缩', 'Clean & compact') }}
          </WlButton>
        </div>

        <div class="wl-cleanup-item">
          <div class="wl-cleanup-meta">
            <div class="wl-row">
              <strong class="wl-cleanup-title">{{ t('无引用孤立产物 (Orphan Artifacts)', 'Unreferenced orphan artifacts') }}</strong>
              <WlBadge :variant="(storage.database.orphanArtifactCount || 0) > 0 ? 'warning' : 'neutral'">
                {{ storage.database.orphanArtifactCount || 0 }} {{ t('件', 'items') }} · {{ formatBytes(storage.database.orphanArtifactBytes || 0) }}
              </WlBadge>
            </div>
            <span class="wl-section-sub">{{ t('仅清理不被任何构建记录或已签名 manifest.wlm 引用的孤立产物文件。', 'Removes only content-store artifacts that are no longer referenced by any build record or signed manifest.wlm.') }}</span>
          </div>
          <WlButton
            variant="outlined"
            size="sm"
            icon="eraser"
            :disabled="busy || !(storage.database.orphanArtifactCount || 0) || storage.process.activeJobs > 0"
            @click="runServerCleanup(['orphanArtifacts'], t('清理孤立产物', 'Prune orphan artifacts'), t('将永久删除未被任何构建任务或签名包引用的产物文件，已被引用的产物不会受影响。', 'Permanently removes artifacts unreferenced by any job or signed package. Referenced artifacts remain untouched.'), true)"
          >
            {{ t('清理孤立产物', 'Prune orphans') }}
          </WlButton>
        </div>

        <div class="wl-cleanup-item">
          <div class="wl-cleanup-meta">
            <div class="wl-row">
              <strong class="wl-cleanup-title">{{ t('编译器工具链缓存', 'Compiler toolchain cache') }}</strong>
              <WlBadge variant="warning">{{ formatBytes(storage.directories.compilerCacheBytes) }}</WlBadge>
            </div>
            <span class="wl-section-sub">{{ t('删除本地缓存的 Wasmtime 编译器资产；下次构建时需重新下载（离线模式下请勿清理）。', 'Removes cached Wasmtime compiler toolchains; next build will re-download them (avoid in offline mode).') }}</span>
          </div>
          <WlButton
            variant="danger"
            size="sm"
            icon="delete"
            :disabled="busy || storage.directories.compilerCacheBytes === 0 || storage.process.activeJobs > 0"
            @click="runServerCleanup(['compilerCache'], t('清空编译器缓存', 'Clear compiler cache'), t('将删除所有已下载的 Wasmtime 编译器缓存文件。在线模式下后续构建会自动重新下载。', 'Deletes all cached Wasmtime compiler assets. Subsequent online builds will re-download them.'), true)"
          >
            {{ t('清空编译器', 'Clear compilers') }}
          </WlButton>
        </div>
      </div>

      <div class="wl-form-actions">
        <p>{{ t('一键执行安全清理（分析缓存 + 临时文件 + SQLite 压缩），不触碰产物与编译器。', 'Safe cleanup clears analysis cache, temp files, and compacts SQLite without touching artifacts or compilers.') }}</p>
        <WlButton
          variant="primary"
          icon="sparkles"
          :loading="busy"
          @click="runServerCleanup(['analysisCache', 'tempFiles', 'vacuumDb'], t('一键安全清理', 'Run safe cleanup'), t('将清理分析缓存、残留临时文件并压缩 SQLite 数据库。构建产物与编译器缓存保持不变。', 'Clears analysis cache, temp files, and compacts SQLite. Artifacts and compilers remain intact.'))"
        >
          {{ t('一键安全清理', 'Safe cleanup') }}
        </WlButton>
      </div>
    </template>
  </section>

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('浏览器端内存与本地缓存', 'Browser memory & local cache') }}</h2>
        <span class="wl-section-sub">{{ t('管理当前标签页的内存分析结果缓存与本地界面偏好。', 'Manage in-memory analysis handoff cache and local UI storage in this browser.') }}</span>
      </div>
      <WlBadge v-if="browserMemoryInfo.jsHeapUsed !== null" variant="neutral">
        JS Heap {{ formatBytes(browserMemoryInfo.jsHeapUsed) }}
      </WlBadge>
    </div>

    <div class="wl-cleanup-list">
      <div class="wl-cleanup-item">
        <div class="wl-cleanup-meta">
          <div class="wl-row">
            <strong class="wl-cleanup-title">{{ t('页面内存分析缓存', 'In-memory analysis handoff') }}</strong>
            <WlBadge :variant="browserMemoryInfo.hasCachedAnalysis ? 'info' : 'neutral'">
              {{ browserMemoryInfo.hasCachedAnalysis ? t('已驻留内存', 'Cached in RAM') : t('空闲', 'Empty') }}
            </WlBadge>
          </div>
          <span class="wl-section-sub">{{ t('用于从产物页跳转至 Wasm 分析页时的临时报告对象。', 'Holds the last transferred analysis report between Artifact Store and Wasm Analysis.') }}</span>
        </div>
        <WlButton variant="outlined" size="sm" icon="eraser" :disabled="!browserMemoryInfo.hasCachedAnalysis" @click="clearBrowserAnalysis">
          {{ t('释放内存', 'Release') }}
        </WlButton>
      </div>

      <div class="wl-cleanup-item">
        <div class="wl-cleanup-meta">
          <div class="wl-row">
            <strong class="wl-cleanup-title">{{ t('浏览器本地存储 (localStorage)', 'Browser localStorage') }}</strong>
            <WlBadge variant="neutral">{{ browserMemoryInfo.localKeys }} keys · {{ formatBytes(browserMemoryInfo.localBytes) }}</WlBadge>
          </div>
          <span class="wl-section-sub">{{ t('清理折叠状态、镜像前缀等非核心缓存（保留 API token、语言与主题配色）。', 'Clears non-essential UI cache while preserving API token, locale, and theme.') }}</span>
        </div>
        <WlButton variant="outlined" size="sm" icon="eraser" @click="clearBrowserUiPrefs">
          {{ t('清理界面缓存', 'Clear UI cache') }}
        </WlButton>
      </div>
      <div class="wl-cleanup-item">
        <div class="wl-cleanup-meta">
          <div class="wl-row">
            <strong class="wl-cleanup-title">{{ t('配置备份与恢复 (JSON)', 'Configuration backup & restore (JSON)') }}</strong>
            <WlBadge variant="neutral">{{ t('设置 · 预设 · 可信公钥', 'Settings · Presets · Trusted keys') }}</WlBadge>
          </div>
          <span class="wl-section-sub">{{ t('导出或导入服务端 UI 设置、构建预设与可信公钥（不含私钥或 Webhook 密钥）。', 'Export or import server UI settings, build presets, and trusted public keys (never includes private keys or webhook secrets).') }}</span>
        </div>
        <div class="wl-btn-row-tight">
          <WlButton variant="outlined" size="sm" icon="download" :loading="backupTask.pending.value" @click="exportBackup">
            {{ t('导出备份', 'Export backup') }}
          </WlButton>
          <WlButton variant="tonal" size="sm" icon="upload" :loading="restoreTask.pending.value" @click="restoreInputRef?.click()">
            {{ t('导入恢复', 'Import restore') }}
          </WlButton>
          <input ref="restoreInputRef" type="file" accept=".json,application/json" style="display: none" @change="onRestoreFile" />
        </div>
      </div>
    </div>
  </section>
</template>
