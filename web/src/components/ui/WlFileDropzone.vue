<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import WlButton from './WlButton.vue'
import WlIcon from './WlIcon.vue'
import { getMotionSettings } from '../../stores/motion'
import { prefersReducedMotion } from '../../utils/motionEffects'
import { formatBytes } from '../../utils/format'
import { t } from '../../i18n'

const props = withDefaults(defineProps<{
  modelValue: File | null; accept?: string; maxBytes?: number; title?: string; hint?: string; icon?: string
  disabled?: boolean; error?: string
}>(), { hint: '', icon: 'upload', disabled: false })
const resolvedTitle = computed(() => props.title ?? t('拖放或点击选择文件', 'Drag and drop or click to select a file'))
const emit = defineEmits<{ (event: 'update:modelValue', file: File | null): void; (event: 'reject', message: string): void }>()
const dropzoneRef = ref<HTMLElement | null>(null)
const fileInput = ref<HTMLInputElement | null>(null)
const dragging = ref(false)
const localError = ref('')
const uid = useId()
let lockedHeight = 0

const fileKey = computed(() => (props.modelValue ? `file:${props.modelValue.name}:${props.modelValue.size}:${props.modelValue.lastModified}` : 'empty'))

function matchesAccept(file: File) {
  const rules = (props.accept || '').split(',').map((rule) => rule.trim().toLowerCase()).filter(Boolean)
  return !rules.length || rules.some((rule) => rule.startsWith('.') ? file.name.toLowerCase().endsWith(rule) : rule.endsWith('/*') ? file.type.toLowerCase().startsWith(rule.slice(0, -1)) : file.type.toLowerCase() === rule)
}
function handleFile(file: File | null) {
  if (props.disabled || !file) return
  localError.value = ''
  const message = !matchesAccept(file) ? t(`文件格式不匹配，请选择 ${props.accept} 文件`, `File type mismatch. Select a ${props.accept} file`)
    : props.maxBytes !== undefined && file.size > props.maxBytes ? t(`文件超过 ${formatBytes(props.maxBytes)} 上限`, `File exceeds the ${formatBytes(props.maxBytes)} limit`) : ''
  if (message) { localError.value = message; emit('reject', message); return }
  emit('update:modelValue', file)
}
function triggerPicker() { if (!props.disabled) fileInput.value?.click() }
function inputChange(event: Event) {
  const input = event.target as HTMLInputElement
  handleFile(input.files?.[0] || null)
  input.value = ''
}
function keydown(event: KeyboardEvent) {
  if (event.target !== event.currentTarget || props.disabled || !['Enter', ' '].includes(event.key)) return
  event.preventDefault(); triggerPicker()
}
function drop(event: DragEvent) { dragging.value = false; handleFile(event.dataTransfer?.files?.[0] || null) }
function clear() { if (!props.disabled) { localError.value = ''; emit('update:modelValue', null) } }

function shouldLockHeight(): boolean {
  if (prefersReducedMotion()) return false
  const motion = getMotionSettings()
  return motion.layoutEnabled && motion.layoutStyle !== 'none' && motion.uiStyle !== 'none'
}

function onSwapBeforeLeave() {
  const zone = dropzoneRef.value
  if (!zone || !shouldLockHeight()) return
  const h = Math.round(zone.getBoundingClientRect().height)
  if (h > 0) {
    lockedHeight = h
    zone.style.height = `${h}px`
  }
}

function onSwapEnter() {
  const zone = dropzoneRef.value
  if (!zone || !lockedHeight) return
  zone.style.height = 'auto'
  const nextH = Math.round(zone.getBoundingClientRect().height)
  zone.style.height = `${lockedHeight}px`
  void zone.offsetHeight
  if (nextH > 0) {
    zone.style.height = `${nextH}px`
  }
}

function clearZoneHeight() {
  lockedHeight = 0
  if (dropzoneRef.value) {
    dropzoneRef.value.style.height = ''
  }
}
</script>

<template>
  <div class="wl-dropzone-wrap">
    <div
      ref="dropzoneRef"
      class="wl-dropzone"
      :class="{ 'is-dragging': dragging, 'is-has-file': !!modelValue, 'is-error': !!(error || localError), 'is-disabled': disabled }"
      role="button"
      :tabindex="disabled ? -1 : 0"
      :aria-disabled="disabled || undefined"
      :aria-label="modelValue ? t(`已选择文件 ${modelValue.name}，按 Enter 更换文件`, `Selected file ${modelValue.name}. Press Enter to replace`) : resolvedTitle"
      :aria-describedby="error || localError ? `${uid}-error` : hint && !modelValue ? `${uid}-hint` : undefined"
      @click="triggerPicker"
      @keydown="keydown"
      @dragover.prevent="!disabled && (dragging = true)"
      @dragleave.prevent="dragging = false"
      @drop.prevent="drop"
    >
      <input ref="fileInput" class="wl-dropzone-input" type="file" :accept="accept" :disabled="disabled" tabindex="-1" aria-hidden="true" @change="inputChange" />
      <Transition
        name="wl-dropzone-swap"
        mode="out-in"
        @before-leave="onSwapBeforeLeave"
        @enter="onSwapEnter"
        @after-enter="clearZoneHeight"
        @enter-cancelled="clearZoneHeight"
        @leave-cancelled="clearZoneHeight"
      >
        <div v-if="modelValue" :key="fileKey" class="wl-dropzone-file">
          <div class="wl-dropzone-file-meta">
            <span class="wl-dropzone-icon"><WlIcon :name="icon" :size="20" /></span>
            <div class="wl-dropzone-file-info">
              <span class="wl-dropzone-file-name" :data-wl-tooltip="modelValue.name" data-wl-tooltip-truncated="true">{{ modelValue.name }}</span>
              <span class="wl-dropzone-file-size">{{ formatBytes(modelValue.size) }} · {{ t('可更换文件', 'Click to replace') }}</span>
            </div>
          </div>
        </div>
        <div v-else key="empty" class="wl-dropzone-empty">
          <span class="wl-dropzone-icon"><WlIcon :name="icon" :size="20" /></span>
          <span class="wl-dropzone-title">{{ dragging ? t('松开以选择文件', 'Release to select file') : resolvedTitle }}</span>
          <span v-if="hint" :id="`${uid}-hint`" class="wl-dropzone-hint">{{ hint }}</span>
        </div>
      </Transition>
    </div>
    <Transition name="wl-pill-pop">
      <WlButton v-if="modelValue" class="wl-dropzone-clear" variant="icon" size="sm" icon="close" :aria-label="t('移除已选文件', 'Remove selected file')" :disabled="disabled" @click="clear" />
    </Transition>
    <Transition name="wl-panel">
      <span v-if="error || localError" :id="`${uid}-error`" class="wl-field-error" role="alert">{{ error || localError }}</span>
    </Transition>
  </div>
</template>
