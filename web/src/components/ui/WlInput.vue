<script setup lang="ts">
import { computed, onScopeDispose, ref, useId } from 'vue'
import WlIcon from './WlIcon.vue'
import { useToastStore } from '../../stores/toast'
import { t } from '../../i18n'

const props = withDefaults(
  defineProps<{
    modelValue: string | number
    type?: 'text' | 'search' | 'password' | 'number'
    placeholder?: string
    disabled?: boolean
    readonly?: boolean
    error?: string
    prefixIcon?: string
    clearable?: boolean
    copyable?: boolean
    min?: number
    max?: number
    step?: number
    size?: 'sm' | 'md'
    autocomplete?: string
    ariaLabel?: string
    id?: string
  }>(),
  {
    type: 'text',
    disabled: false,
    readonly: false,
    clearable: false,
    copyable: false,
    step: 1,
    size: 'md',
  },
)

const emit = defineEmits<{
  (event: 'update:modelValue', value: string | number): void
  (event: 'enter', value: string | number): void
}>()

const toast = useToastStore()
const passwordVisible = ref(false)
const copied = ref(false)
const errorId = `wl-input-error-${useId()}`
let copyTimer: ReturnType<typeof setTimeout> | undefined
let disposed = false
onScopeDispose(() => { disposed = true; clearTimeout(copyTimer) })

const effectiveType = computed(() => {
  if (props.type === 'password') return passwordVisible.value ? 'text' : 'password'
  return props.type
})

const hasValue = computed(() => String(props.modelValue ?? '').length > 0)

const numericValue = computed(() => {
  const num = Number(props.modelValue)
  return Number.isFinite(num) ? num : 0
})

const canDecrement = computed(() => props.min === undefined || numericValue.value > props.min)
const canIncrement = computed(() => props.max === undefined || numericValue.value < props.max)

function clampNumber(val: number): number {
  let next = val
  if (props.min !== undefined) next = Math.max(props.min, next)
  if (props.max !== undefined) next = Math.min(props.max, next)
  return next
}

function onInput(event: Event) {
  const raw = (event.target as HTMLInputElement).value
  if (props.type === 'number') {
    if (raw === '') {
      emit('update:modelValue', props.min ?? 0)
      return
    }
    const parsed = Number(raw)
    if (Number.isFinite(parsed)) {
      emit('update:modelValue', parsed)
    }
    return
  }
  emit('update:modelValue', raw)
}

function onBlur() {
  if (props.type === 'number') {
    emit('update:modelValue', clampNumber(numericValue.value))
  }
}

function stepBy(delta: number) {
  if (props.disabled || props.readonly) return
  emit('update:modelValue', clampNumber(numericValue.value + delta * props.step))
}

function clear() {
  if (props.disabled || props.readonly) return
  emit('update:modelValue', props.type === 'number' ? (props.min ?? 0) : '')
}

async function copyValue() {
  const text = String(props.modelValue ?? '')
  if (!text || props.disabled || disposed) return
  try {
    await navigator.clipboard.writeText(text)
    if (disposed) return
    copied.value = true
    toast.show(t('已复制到剪贴板', 'Copied to clipboard'))
    clearTimeout(copyTimer)
    copyTimer = setTimeout(() => { copied.value = false }, 1600)
  } catch (_) {
    toast.show(t('复制失败，请手动选择复制', 'Copy failed. Select and copy manually.'))
  }
}
</script>

<template>
  <div class="wl-input-root">
    <div
      class="wl-input-wrap"
      :class="{
        'is-sm': size === 'sm',
        'is-error': !!error,
        'is-disabled': disabled,
      }"
    >
      <span v-if="prefixIcon" class="wl-input-prefix" aria-hidden="true">
        <WlIcon :name="prefixIcon" :size="size === 'sm' ? 15 : 16" />
      </span>
      <input
        :id="id"
        class="wl-input-native"
        :type="effectiveType"
        :value="modelValue"
        :placeholder="placeholder"
        :disabled="disabled"
        :readonly="readonly"
        :min="min"
        :max="max"
        :step="type === 'number' ? step : undefined"
        :autocomplete="autocomplete"
        :aria-label="ariaLabel"
        :aria-invalid="!!error || undefined"
        :aria-describedby="error ? errorId : undefined"
        @input="onInput"
        @blur="onBlur"
        @keyup.enter="emit('enter', modelValue)"
      />
      <button
        v-if="clearable && hasValue && !disabled && !readonly && type !== 'number'"
        type="button"
        class="wl-input-action"
        :aria-label="t('清空输入', 'Clear input')"
        @click="clear"
      >
        <WlIcon name="close" :size="14" />
      </button>
      <button
        v-if="copyable && hasValue"
        type="button"
        class="wl-input-action"
        :aria-label="copied ? t('已复制', 'Copied') : t('复制内容', 'Copy content')"
        :disabled="disabled"
        @click="copyValue"
      >
        <WlIcon :name="copied ? 'check' : 'copy'" :size="15" />
      </button>
      <button
        v-if="type === 'password'"
        type="button"
        class="wl-input-action"
        :aria-label="passwordVisible ? t('隐藏内容', 'Hide content') : t('显示内容', 'Show content')"
        :aria-pressed="passwordVisible"
        :disabled="disabled"
        @click="passwordVisible = !passwordVisible"
      >
        <WlIcon :name="passwordVisible ? 'eye-off' : 'eye'" :size="16" />
      </button>
      <div v-if="type === 'number'" class="wl-stepper">
        <button
          type="button"
          class="wl-input-action"
          :aria-label="t('减少数值', 'Decrease value')"
          :disabled="disabled || readonly || !canDecrement"
          @click="stepBy(-1)"
        >
          <WlIcon name="minus" :size="14" />
        </button>
        <button
          type="button"
          class="wl-input-action"
          :aria-label="t('增加数值', 'Increase value')"
          :disabled="disabled || readonly || !canIncrement"
          @click="stepBy(1)"
        >
          <WlIcon name="plus" :size="14" />
        </button>
      </div>
    </div>
    <span v-if="error" :id="errorId" class="wl-field-error" role="alert">{{ error }}</span>
  </div>
</template>
