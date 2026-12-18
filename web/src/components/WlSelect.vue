<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import WlIcon from './WlIcon.vue'

type OptionInput = string | number | { label: string; value: string | number }

const props = withDefaults(
  defineProps<{
    modelValue: string | number | null | undefined
    options: OptionInput[]
    placeholder?: string
    size?: 'normal' | 'small'
    disabled?: boolean
    ariaLabel?: string
  }>(),
  { placeholder: '请选择', size: 'normal', disabled: false },
)

const emit = defineEmits<{ (event: 'update:modelValue', value: string | number): void }>()

const options = computed(() =>
  props.options.map((option) =>
    typeof option === 'object'
      ? { label: option.label, value: option.value }
      : { label: String(option), value: option },
  ),
)
const selected = computed(() => options.value.find((option) => option.value === props.modelValue))
const open = ref(false)
const root = ref<HTMLElement | null>(null)

function toggle() {
  if (props.disabled) return
  open.value = !open.value
}

function choose(value: string | number) {
  emit('update:modelValue', value)
  open.value = false
}

function onPointerDown(event: PointerEvent) {
  if (open.value && root.value && !root.value.contains(event.target as Node)) {
    open.value = false
  }
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') open.value = false
  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    event.preventDefault()
    if (!open.value) {
      open.value = true
      return
    }
    const current = options.value.findIndex((option) => option.value === props.modelValue)
    const delta = event.key === 'ArrowDown' ? 1 : -1
    const next = (current + delta + options.value.length) % options.value.length
    if (options.value[next]) emit('update:modelValue', options.value[next].value)
  }
  if (event.key === 'Enter' || event.key === ' ') {
    if (open.value) {
      event.preventDefault()
    }
  }
}

onMounted(() => document.addEventListener('pointerdown', onPointerDown))
onBeforeUnmount(() => document.removeEventListener('pointerdown', onPointerDown))
</script>

<template>
  <div ref="root" class="wl-select" :class="{ 'wl-select-sm': size === 'small' }">
    <button
      class="wl-select-trigger"
      type="button"
      :disabled="disabled"
      :aria-expanded="open"
      aria-haspopup="listbox"
      :aria-label="ariaLabel"
      @click="toggle"
      @keydown="onKeydown"
    >
      <span class="wl-select-value" :class="{ 'wl-select-placeholder': !selected }">{{ selected?.label ?? placeholder }}</span>
      <span class="wl-select-chevron"><WlIcon name="chevron" :size="16" /></span>
    </button>
    <Transition name="wl-popover">
      <div v-if="open" class="wl-select-popover wl-glass-strong" role="listbox">
        <button
          v-for="(option, index) in options"
          :key="String(option.value)"
          class="wl-select-option wl-list-in"
          :class="{ selected: option.value === modelValue }"
          :style="{ '--list-index': index }"
          type="button"
          role="option"
          :aria-selected="option.value === modelValue"
          @click="choose(option.value)"
        >
          <span>{{ option.label }}</span>
          <WlIcon v-if="option.value === modelValue" name="check" :size="15" :stroke-width="2.6" />
        </button>
      </div>
    </Transition>
  </div>
</template>
