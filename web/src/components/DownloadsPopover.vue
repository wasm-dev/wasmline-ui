<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useId } from 'vue'
import { WlBadge, WlButton, WlIcon } from './ui'
import { useDownloadsStore } from '../stores/downloads'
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

function kindIcon(kind: string): string {
  if (kind === 'compiler') return 'terminal'
  if (kind === 'manifest') return 'manifest'
  if (kind === 'artifact') return 'package'
  return 'download'
}

function statusVariant(status: string): 'info' | 'success' | 'error' | 'warning' | 'neutral' {
  if (status === 'active' || status === 'downloading' || status === 'verifying' || status === 'installing' || status === 'restarting') return 'info'
  if (status === 'completed') return 'success'
  if (status === 'failed') return 'error'
  if (status === 'cancelled') return 'warning'
  return 'neutral'
}

function statusLabel(status: string): string {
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
      <span v-if="activeTotal > 0" class="wl-downloads-badge">{{ activeTotal }}</span>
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
          <WlButton
            v-if="downloads.records.some((r) => r.status !== 'active')"
            variant="text"
            size="sm"
            @click="downloads.clearFinished"
          >
            {{ t('清空记录', 'Clear') }}
          </WlButton>
        </div>

        <div class="wl-downloads-list">
          <!-- Live or recent self-update download task -->
          <div v-if="hasUpdateTask && update.task" class="wl-download-item is-update">
            <div class="wl-spread">
              <div class="wl-row">
                <WlIcon name="arrow-up" :size="15" />
                <strong class="wl-download-name">
                  {{ t('软件更新', 'Software update') }}
                  <template v-if="update.task.version">v{{ update.task.version }}</template>
                </strong>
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
              <span v-if="update.task.speedBytesPerSec > 0">{{ formatBytes(update.task.speedBytesPerSec) }}/s</span>
              <span v-else>{{ updatePercent.toFixed(0) }}%</span>
            </div>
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
            </div>
          </div>

          <!-- Resource & compiler download records -->
          <div v-for="item in downloads.records" :key="item.id" class="wl-download-item">
            <div class="wl-spread">
              <div class="wl-row" style="min-width: 0; flex: 1;">
                <WlIcon :name="kindIcon(item.kind)" :size="15" />
                <span class="wl-download-name wl-mono" :data-wl-tooltip="item.name">{{ item.name }}</span>
              </div>
              <WlBadge :variant="statusVariant(item.status)">{{ statusLabel(item.status) }}</WlBadge>
            </div>
            <div v-if="item.detail || item.sizeBytes" class="wl-spread wl-section-sub">
              <span>{{ item.detail || '' }}</span>
              <span v-if="item.sizeBytes" class="wl-mono">{{ formatBytes(item.sizeBytes) }}</span>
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
