<script setup lang="ts">
import { ref } from 'vue'
import WlButton from './WlButton.vue'
import WlIcon from './WlIcon.vue'
import { formatBytes } from '../../utils/format'

const props = withDefaults(
  defineProps<{
    modelValue: File | null
    accept?: string
    title?: string
    hint?: string
    icon?: string
    disabled?: boolean
    error?: string
  }>(),
  {
    title: '拖放或点击选择文件',
    hint: '',
    icon: 'upload',
    disabled: false,
  },
)

const emit = defineEmits<{
  (event: 'update:modelValue', file: File | null): void
  (event: 'reject', message: string): void
}>()

const fileInput = ref<HTMLInputElement | null>(null)
const dragging = ref(false)
const localError = ref('')

function matchesAccept(file: File): boolean {
  if (!props.accept) return true
  const rules = props.accept
    .split(',')
    .map((rule) => rule.trim().toLowerCase())
    .filter(Boolean)
  if (rules.length === 0) return true
  const name = file.name.toLowerCase()
  const mime = (file.type || '').toLowerCase()
  return rules.some((rule) => {
    if (rule.startsWith('.')) return name.endsWith(rule)
    if (rule.endsWith('/*')) return mime.startsWith(rule.slice(0, -1))
    return mime === rule
  })
}

function handleFile(selected: File | null) {
  localError.value = ''
  if (!selected) return
  if (!matchesAccept(selected)) {
    const msg = `文件格式不匹配，请选择 ${props.accept} 文件`
    localError.value = msg
    emit('reject', msg)
    return
  }
  emit('update:modelValue', selected)
}

function triggerPicker() {
  if (props.disabled) return
  fileInput.value?.click()
}

function onInputChange(event: Event) {
  const input = event.target as HTMLInputElement
  handleFile(input.files?.[0] || null)
  input.value = ''
}

function onDragOver() {
  if (props.disabled) return
  dragging.value = true
}

function onDragLeave() {
  dragging.value = false
}

function onDrop(event: DragEvent) {
  dragging.value = false
  if (props.disabled) return
  handleFile(event.dataTransfer?.files?.[0] || null)
}

function onKeydown(event: KeyboardEvent) {
  if (props.disabled) return
  if (event.key === 'Enter' || event.key === ' ') {
    event.preventDefault()
    triggerPicker()
  }
}

function clearFile() {
  localError.value = ''
  emit('update:modelValue', null)
}
</script>

<template>
  <div class="wl-dropzone-wrap">
    <div
      class="wl-dropzone"
      :class="{
        'is-dragging': dragging,
        'is-has-file': !!modelValue,
        'is-error': !!(error || localError),
        'is-disabled': disabled,
      }"
      role="button"
      :tabindex="disabled ? -1 : 0"
      :aria-disabled="disabled || undefined"
      :aria-label="modelValue ? `已选择文件 ${modelValue.name}，按 Enter 更换文件` : title"
      @click="triggerPicker"
      @keydown="onKeydown"
      @dragover.prevent="onDragOver"
      @dragleave.prevent="onDragLeave"
      @drop.prevent="onDrop"
    >
      <input
        ref="fileInput"
        class="wl-dropzone-input"
        type="file"
        :accept="accept"
        :disabled="disabled"
        tabindex="-1"
        aria-hidden="true"
        @change="onInputChange"
      />
      <div v-if="modelValue" class="wl-dropzone-file">
        <div class="wl-dropzone-file-meta">
          <span class="wl-dropzone-icon">
            <WlIcon :name="icon" :size="20" />
          </span>
          <div class="wl-dropzone-file-info">
            <span class="wl-dropzone-file-name" :title="modelValue.name">{{ modelValue.name }}</span>
            <span class="wl-dropzone-file-size">{{ formatBytes(modelValue.size) }} · 点击或拖放可更换</span>
          </div>
        </div>
        <WlButton
          variant="icon"
          size="sm"
          icon="close"
          aria-label="移除已选文件"
          :disabled="disabled"
          @click.stop="clearFile"
        />
      </div>
      <template v-else>
        <span class="wl-dropzone-icon">
          <WlIcon :name="icon" :size="20" />
        </span>
        <span class="wl-dropzone-title">{{ dragging ? '松开鼠标上传文件' : title }}</span>
        <span v-if="hint" class="wl-dropzone-hint">{{ hint }}</span>
      </template>
    </div>
    <span v-if="error || localError" class="wl-field-error" role="alert">{{ error || localError }}</span>
  </div>
</template>
