<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useId } from 'vue'
import { WlBadge, WlButton, WlIcon } from './ui'
import { useDownloadsStore, type DownloadRecordStatus } from '../stores/downloads'
import { useUpdateStore } from '../stores/update'
import { formatBytes } from '../utils/format'
import { t } from '../i18n'

const emit = defineEmits<{ (event: 'opened'): void }>()

const downloads = useDownloadsStore()
const update = useUpdateStore()
const uid = useId()
const open = ref(false)
const rootRef = ref<HTMLElement | null>(null)

const hasUpdateTask = computed(() => Boolean(update.task && update.task.status !== 'idle'))
const activeTotal = computed(() => downloads.activeCount + (update.isDownloading || update.restarting ? 1 : 0))
const totalEntries = computed(() => downloads.records.length + (hasUpdateTask.value ? 1 : 0))

const updatePercent = computed(() => {
  const pct = update.task?.percent
  return typeof pct === 'number' && Number.isFinite(pct) ? Math.max(0, Math.min(100, pct)) : 0
})

function close() {
  open.value = false
}

function toggle() {
  if (open.value) {
    close()
  } else {
    open.value = true
    void downloads.syncCompilerDownloads()
    emit('opened')
  }
}

function outside(event: PointerEvent) {
  if (open.value && !rootRef.value?.contains(event.target as Node)) close()
}

function openUpdateDialogFromPanel() {
  close()
  update.openDialog()
}

function onUpdateCardEnter(el: Element) {
  const target = el as HTMLElement
  const height = Math.ceil(target.scrollHeight)
  if (height <= 0) return
  target.style.transition = 'none'
  target.style.height = '0px'
  target.style.marginBottom = downloads.records.length > 0 ? '-8px' : '0px'
  target.style.opacity = '0'
  target.style.transform = 'translateY(-6px) scale(0.985)'
  target.style.overflow = 'hidden'
  void target.offsetHeight
  target.style.transition = ''
  target.style.height = `${height}px`
  target.style.marginBottom = '0px'
  target.style.opacity = '1'
  target.style.transform = 'translateY(0) scale(1)'
}

function onUpdateCardBeforeLeave(el: Element) {
  const target = el as HTMLElement
  const height = Math.ceil(target.scrollHeight)
  if (height <= 0) return
  target.style.transition = 'none'
  target.style.height = `${height}px`
  target.style.marginBottom = '0px'
  target.style.opacity = '1'
  target.style.transform = 'translateY(0) scale(1)'
  target.style.overflow = 'hidden'
  void target.offsetHeight
  target.style.transition = ''
}

function onUpdateCardLeave(el: Element) {
  const target = el as HTMLElement
  if (!target.style.height) return
  void target.offsetHeight
  target.style.height = '0px'
  target.style.marginBottom = downloads.records.length > 0 ? '-8px' : '0px'
  target.style.opacity = '0'
  target.style.transform = 'translateY(-6px) scale(0.985)'
}

function clearUpdateCardStyle(el: Element) {
  const target = el as HTMLElement
  target.style.transition = ''
  target.style.height = ''
  target.style.marginBottom = ''
  target.style.opacity = ''
  target.style.transform = ''
  target.style.overflow = ''
}

function kindIcon(kind: string): string {
  if (kind === 'compiler') return 'terminal'
  if (kind === 'manifest') return 'manifest'
  if (kind === 'artifact') return 'package'
  return 'download'
}

function isRunning(status: DownloadRecordStatus | string): boolean {
  return ['active', 'starting', 'downloading', 'verifying', 'installing', 'restarting'].includes(status)
}

function statusVariant(status: string): 'info' | 'success' | 'error' | 'warning' | 'neutral' {
  if (isRunning(status)) return 'info'
  if (status === 'completed') return 'success'
  if (status === 'failed') return 'error'
  if (status === 'cancelled') return 'warning'
  return 'neutral'
}

function statusLabel(status: string): string {
  if (status === 'starting') return t('准备中', 'Starting')
  if (status === 'active' || status === 'downloading') return t('下载中', 'Downloading')
  if (status === 'verifying') return t('校验中', 'Verifying')
  if (status === 'installing') return t('安装中', 'Installing')
  if (status === 'restarting') return t('重启中', 'Restarting')
  if (status === 'completed') return t('已完成', 'Completed')
  if (status === 'cancelled') return t('已取消', 'Cancelled')
  if (status === 'failed') return t('失败', 'Failed')
  return status
}

onMounted(() => document.addEventListener('pointerdown', outside))
onBeforeUnmount(() => document.removeEventListener('pointerdown', outside))

defineExpose({ close })
</script>

<template>
  <div ref="rootRef" class="wl-downloads-menu">
    <button
      class="wl-downloads-trigger"
      :class="{ 'is-active': activeTotal > 0 }"
      type="button"
      aria-haspopup="dialog"
      :aria-expanded="open"
      :aria-controls="`${uid}-downloads`"
      :aria-label="t('下载管理', 'Downloads')"
      :data-wl-tooltip="activeTotal > 0 ? t(`下载管理（${activeTotal} 项进行中）`, `Downloads (${activeTotal} active)`) : t('下载管理', 'Downloads')"
      @click="toggle"
    >
      <WlIcon name="download" :size="17" />
      <Transition name="wl-pill-pop">
        <span v-if="activeTotal > 0" class="wl-downloads-badge">{{ activeTotal }}</span>
      </Transition>
    </button>

    <Transition name="wl-popover">
      <div
        v-if="open"
        :id="`${uid}-downloads`"
        class="wl-downloads-popover wl-glass-strong"
        role="dialog"
        :aria-label="t('下载管理', 'Downloads')"
      >
        <div class="wl-downloads-head">
          <div class="wl-row">
            <span class="wl-downloads-title">{{ t('下载管理', 'Downloads') }}</span>
            <WlBadge v-if="activeTotal > 0" variant="info" dot>{{ activeTotal }}</WlBadge>
          </div>
          <div class="wl-btn-row-tight">
            <WlButton
              v-if="downloads.hasFailedOrCancelled"
              variant="text"
              size="sm"
              icon="eraser"
              :loading="downloads.cleaningTemp"
              @click="downloads.cleanupTempFiles"
            >
              {{ t('清残留', 'Clean temp') }}
            </WlButton>
            <WlButton
              v-if="downloads.records.some((r) => !isRunning(r.status))"
              variant="text"
              size="sm"
              @click="downloads.clearFinished"
            >
              {{ t('清空', 'Clear') }}
            </WlButton>
          </div>
        </div>

        <div class="wl-downloads-list">
          <!-- Live or recent self-update download task -->
          <Transition
            name="wl-expand-card"
            @enter="onUpdateCardEnter"
            @after-enter="clearUpdateCardStyle"
            @enter-cancelled="clearUpdateCardStyle"
            @before-leave="onUpdateCardBeforeLeave"
            @leave="onUpdateCardLeave"
            @after-leave="clearUpdateCardStyle"
            @leave-cancelled="clearUpdateCardStyle"
          >
            <div v-if="hasUpdateTask && update.task" class="wl-expand-card-wrap">
              <div class="wl-download-item is-update">
                <div class="wl-download-head">
                  <span class="wl-download-icon" aria-hidden="true"><WlIcon name="arrow-up" :size="15" /></span>
                  <div class="wl-download-meta">
                    <strong class="wl-download-name">
                      {{ t('软件更新', 'Software update') }}
                      <template v-if="update.task.version">v{{ update.task.version }}</template>
                    </strong>
                    <span class="wl-download-sub wl-mono" :data-wl-tooltip="update.task.installPath || undefined">
                      {{ update.task.installPath || update.task.assetName || t('在线自更新', 'Self-update') }}
                    </span>
                  </div>
                  <WlBadge :variant="statusVariant(update.task.status)" dot>{{ statusLabel(update.task.status) }}</WlBadge>
                </div>
                <div v-if="update.isDownloading || update.restarting" class="wl-progress-track">
                  <span class="wl-progress-fill" :style="{ width: `${updatePercent}%` }"></span>
                </div>
                <div class="wl-spread wl-section-sub wl-mono">
                  <span>
                    {{ formatBytes(update.task.downloadedBytes) }}
                    <template v-if="update.task.totalBytes"> / {{ formatBytes(update.task.totalBytes) }}</template>
                  </span>
                  <span v-if="update.task.speedBytesPerSec > 0">{{ formatBytes(update.task.speedBytesPerSec) }}/s · {{ updatePercent.toFixed(0) }}%</span>
                  <span v-else>{{ updatePercent.toFixed(0) }}%</span>
                </div>
                <p v-if="update.task.error && update.task.status === 'failed'" class="wl-field-error">{{ update.task.error }}</p>
                <div class="wl-btn-row-tight">
                  <WlButton variant="outlined" size="sm" @click="openUpdateDialogFromPanel">
                    {{ t('打开更新窗口', 'Open dialog') }}
                  </WlButton>
                  <WlButton
                    v-if="update.canCancelDownload"
                    variant="danger"
                    size="sm"
                    icon="close"
                    :loading="update.cancelling"
                    @click="update.cancelUpdate"
                  >
                    {{ t('取消', 'Cancel') }}
                  </WlButton>
                  <WlButton
                    v-else-if="update.task.status === 'failed' || update.task.status === 'cancelled'"
                    variant="tonal"
                    size="sm"
                    icon="refresh"
                    @click="update.applyUpdate"
                  >
                    {{ t('重试', 'Retry') }}
                  </WlButton>
                </div>
              </div>
            </div>
          </Transition>

          <!-- Resource & compiler download records -->
          <div v-for="item in downloads.records" :key="item.id" class="wl-download-item">
            <div class="wl-download-head">
              <span class="wl-download-icon" aria-hidden="true"><WlIcon :name="kindIcon(item.kind)" :size="15" /></span>
              <div class="wl-download-meta">
                <span class="wl-download-name wl-mono" :data-wl-tooltip="item.name">{{ item.name }}</span>
                <span v-if="item.destinationPath || item.detail" class="wl-download-sub wl-mono" :data-wl-tooltip="item.destinationPath || item.detail">
                  {{ item.destinationPath || item.detail }}
                </span>
              </div>
              <WlBadge :variant="statusVariant(item.status)" :dot="isRunning(item.status)">{{ statusLabel(item.status) }}</WlBadge>
            </div>

            <div v-if="isRunning(item.status)" class="wl-progress-track">
              <span
                class="wl-progress-fill"
                :style="{ width: `${Math.max(4, Math.min(100, item.percent ?? 0))}%` }"
              ></span>
            </div>

            <div v-if="isRunning(item.status) || item.sizeBytes" class="wl-spread wl-section-sub wl-mono">
              <span v-if="isRunning(item.status)">
                {{ formatBytes(item.downloadedBytes || 0) }}
                <template v-if="item.totalBytes"> / {{ formatBytes(item.totalBytes) }}</template>
              </span>
              <span v-else>{{ item.sizeBytes ? formatBytes(item.sizeBytes) : '' }}</span>
              <span v-if="isRunning(item.status) && (item.speedBytesPerSec || 0) > 0">
                {{ formatBytes(item.speedBytesPerSec || 0) }}/s · {{ (item.percent ?? 0).toFixed(0) }}%
              </span>
              <span v-else-if="isRunning(item.status)">{{ (item.percent ?? 0).toFixed(0) }}%</span>
            </div>

            <p v-if="item.error && item.status === 'failed'" class="wl-field-error">{{ item.error }}</p>

            <div v-if="(isRunning(item.status) && item.kind === 'compiler' && item.profileId) || item.status === 'failed' || item.status === 'cancelled'" class="wl-btn-row-tight">
              <WlButton
                v-if="isRunning(item.status) && item.kind === 'compiler' && item.profileId"
                variant="danger"
                size="sm"
                icon="close"
                @click="downloads.cancelCompiler(item)"
              >
                {{ t('取消下载', 'Cancel') }}
              </WlButton>
              <template v-else-if="item.status === 'failed' || item.status === 'cancelled'">
                <WlButton
                  v-if="item.kind === 'compiler' && item.profileId"
                  variant="tonal"
                  size="sm"
                  icon="refresh"
                  @click="downloads.retryRecord(item)"
                >
                  {{ t('重试', 'Retry') }}
                </WlButton>
                <WlButton variant="text" size="sm" icon="close" @click="downloads.removeRecord(item.id)">
                  {{ t('移除', 'Remove') }}
                </WlButton>
              </template>
            </div>
          </div>

          <div v-if="totalEntries === 0" class="wl-downloads-empty">
            <WlIcon name="inbox" :size="22" />
            <span>{{ t('暂无下载或更新记录', 'No downloads or updates yet') }}</span>
          </div>
        </div>
      </div>
    </Transition>
  </div>
</template>
