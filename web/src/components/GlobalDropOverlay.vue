<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { WlButton, WlIcon } from './ui'
import { useHandoffStore } from '../stores/handoff'
import { useToastStore } from '../stores/toast'
import { formatBytes } from '../utils/format'
import { t } from '../i18n'

const router = useRouter()
const handoff = useHandoffStore()
const toast = useToastStore()

const dragging = ref(false)
const droppedFile = ref<File | null>(null)
let dragDepth = 0

function hasFiles(event: DragEvent): boolean {
  return Boolean(event.dataTransfer?.types && Array.from(event.dataTransfer.types).includes('Files'))
}

function onDragEnter(event: DragEvent) {
  if (!hasFiles(event)) return
  dragDepth++
  dragging.value = true
}

function onDragOver(event: DragEvent) {
  if (!hasFiles(event)) return
  event.preventDefault()
}

function onDragLeave(event: DragEvent) {
  if (!hasFiles(event)) return
  dragDepth = Math.max(0, dragDepth - 1)
  if (dragDepth === 0) dragging.value = false
}

function onDrop(event: DragEvent) {
  if (!hasFiles(event)) return
  dragDepth = 0
  dragging.value = false
  // If user dropped directly on an explicit local dropzone, let the dropzone handle it.
  if (event.target instanceof HTMLElement && event.target.closest('.wl-dropzone')) return
  event.preventDefault()
  const file = event.dataTransfer?.files?.[0]
  if (!file) return
  const lower = file.name.toLowerCase()
  if (lower.endsWith('.wlm')) {
    handoff.wlmFile = file
    toast.show(t(`正在检查 ${file.name}`, `Inspecting ${file.name}`), { variant: 'info' })
    void router.push('/wlm?tab=file')
    return
  }
  if (lower.endsWith('.wasm')) {
    droppedFile.value = file
    return
  }
  toast.show(t('请拖放 .wasm 或 .wlm 文件', 'Drop a .wasm or .wlm file'), { variant: 'warning' })
}

function routeToBuild() {
  if (!droppedFile.value) return
  handoff.buildFile = droppedFile.value
  droppedFile.value = null
  void router.push('/builds')
}

function routeToAnalyze() {
  if (!droppedFile.value) return
  handoff.wasmFile = droppedFile.value
  droppedFile.value = null
  void router.push('/wasm')
}

onMounted(() => {
  window.addEventListener('dragenter', onDragEnter)
  window.addEventListener('dragover', onDragOver)
  window.addEventListener('dragleave', onDragLeave)
  window.addEventListener('drop', onDrop)
})
onBeforeUnmount(() => {
  window.removeEventListener('dragenter', onDragEnter)
  window.removeEventListener('dragover', onDragOver)
  window.removeEventListener('dragleave', onDragLeave)
  window.removeEventListener('drop', onDrop)
})
</script>

<template>
  <Teleport to="body">
    <Transition name="wl-dialog">
      <div v-if="dragging" class="wl-global-drop-overlay" aria-hidden="true">
        <div class="wl-global-drop-card wl-glass-strong">
          <span class="wl-global-drop-icon"><WlIcon name="upload" :size="28" /></span>
          <strong>{{ t('松手即可处理文件', 'Release to open file') }}</strong>
          <span>{{ t('支持 .wasm（AOT 构建 / 二进制分析）与 .wlm（Manifest 检查）', 'Supports .wasm (AOT Build / Binary Analysis) and .wlm (Manifest Inspector)') }}</span>
        </div>
      </div>
    </Transition>
    <Transition name="wl-dialog">
      <div v-if="droppedFile" class="wl-dialog-backdrop" @click.self="droppedFile = null">
        <div class="wl-global-drop-choice wl-glass-strong" role="dialog" aria-modal="true" :aria-label="t('选择 Wasm 处理方式', 'Choose action for Wasm file')">
          <div class="wl-section-head">
            <div class="wl-section-head-main">
              <h3 class="wl-section-title">{{ droppedFile.name }}</h3>
              <span class="wl-section-sub">{{ formatBytes(droppedFile.size) }} · {{ t('选择要进入的工作台', 'Choose destination workbench') }}</span>
            </div>
            <WlButton variant="icon" size="sm" icon="close" :aria-label="t('关闭', 'Close')" @click="droppedFile = null" />
          </div>
          <div class="wl-grid-2">
            <button type="button" class="wl-shortcut-card" @click="routeToBuild">
              <span class="wl-shortcut-icon"><WlIcon name="build" :size="20" /></span>
              <span class="wl-shortcut-body">
                <span class="wl-shortcut-title">{{ t('提交 AOT 构建', 'Build AOT') }}</span>
                <span class="wl-shortcut-desc">{{ t('载入构建中心并自动识别模块类型', 'Load into Build Center with auto-detected model') }}</span>
              </span>
            </button>
            <button type="button" class="wl-shortcut-card" @click="routeToAnalyze">
              <span class="wl-shortcut-icon"><WlIcon name="wasm" :size="20" /></span>
              <span class="wl-shortcut-body">
                <span class="wl-shortcut-title">{{ t('深度分析 Wasm', 'Analyze Wasm') }}</span>
                <span class="wl-shortcut-desc">{{ t('检查段体积、兼容性预检与反汇编', 'Inspect sections, pre-flight compatibility, and disasm') }}</span>
              </span>
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
