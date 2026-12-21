<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue'
import WlCheckCard from './WlCheckCard.vue'
import WlIcon from './WlIcon.vue'
import { t } from '../../i18n'

export type CheckOption = string | { label: string; value: string; description?: string; disabled?: boolean }

const props = withDefaults(
  defineProps<{
    modelValue: string[]
    options: CheckOption[]
    disabled?: boolean
    layout?: 'wrap' | 'grid'
    ariaLabel?: string
    showSelectAll?: boolean
  }>(),
  { disabled: false, layout: 'wrap', showSelectAll: false },
)

const emit = defineEmits<{ (event: 'update:modelValue', value: string[]): void }>()
const batchWave = ref(false)
let waveTimer: number | undefined

const normalized = computed(() =>
  props.options.map((opt) =>
    typeof opt === 'string'
      ? { label: opt, value: opt, description: undefined, disabled: false }
      : { label: opt.label, value: opt.value, description: opt.description, disabled: Boolean(opt.disabled) },
  ),
)

const enabledValues = computed(() => normalized.value.filter((item) => !item.disabled).map((item) => item.value))
const selectedEnabledCount = computed(() => enabledValues.value.filter((value) => props.modelValue.includes(value)).length)
const allSelected = computed(() => enabledValues.value.length > 0 && selectedEnabledCount.value === enabledValues.value.length)
const noneSelected = computed(() => selectedEnabledCount.value === 0)

function triggerBatchWave() {
  batchWave.value = true
  if (waveTimer !== undefined && typeof window !== 'undefined') window.clearTimeout(waveTimer)
  if (typeof window !== 'undefined') {
    waveTimer = window.setTimeout(() => {
      batchWave.value = false
    }, 340)
  }
}

function toggleValue(val: string) {
  if (props.disabled) return
  const next = props.modelValue.includes(val)
    ? props.modelValue.filter((item) => item !== val)
    : [...props.modelValue, val]
  emit('update:modelValue', next)
}

function selectAll() {
  if (props.disabled || allSelected.value) return
  triggerBatchWave()
  const preservedDisabled = props.modelValue.filter((value) => !enabledValues.value.includes(value))
  emit('update:modelValue', [...new Set([...preservedDisabled, ...enabledValues.value])])
}

function clearAll() {
  if (props.disabled || noneSelected.value) return
  triggerBatchWave()
  const preservedDisabled = props.modelValue.filter((value) => !enabledValues.value.includes(value))
  emit('update:modelValue', preservedDisabled)
}

onBeforeUnmount(() => {
  if (waveTimer !== undefined && typeof window !== 'undefined') window.clearTimeout(waveTimer)
})
</script>

<template>
  <div class="wl-check-group-wrap">
    <div v-if="showSelectAll && enabledValues.length > 0" class="wl-check-group-actions">
      <div
        class="wl-batch-toggle"
        :class="{ 'is-all': allSelected, 'is-none': noneSelected, 'is-partial': !allSelected && !noneSelected }"
        role="group"
        :aria-label="t('批量选择', 'Batch selection')"
      >
        <span class="wl-batch-toggle-thumb" aria-hidden="true"></span>
        <button
          type="button"
          class="wl-batch-toggle-btn"
          :class="{ 'is-active': allSelected }"
          :disabled="disabled || allSelected"
          :aria-pressed="allSelected"
          @click="selectAll"
        >
          <WlIcon name="check-all" :size="13" />
          <span>{{ t('全选', 'Select all') }}</span>
        </button>
        <button
          type="button"
          class="wl-batch-toggle-btn"
          :class="{ 'is-active': noneSelected }"
          :disabled="disabled || noneSelected"
          :aria-pressed="noneSelected"
          @click="clearAll"
        >
          <WlIcon name="eraser" :size="13" />
          <span>{{ t('取消全选', 'Clear all') }}</span>
        </button>
      </div>
      <span class="wl-batch-count wl-mono">
        {{ selectedEnabledCount }} / {{ enabledValues.length }}
      </span>
    </div>

    <div
      class="wl-check-group"
      :class="{ 'is-grid': layout === 'grid', 'is-batch-wave': batchWave }"
      role="group"
      :aria-label="ariaLabel"
    >
      <WlCheckCard
        v-for="(item, index) in normalized"
        :key="item.value"
        :checked="modelValue.includes(item.value)"
        :label="item.label"
        :description="item.description"
        :disabled="disabled || item.disabled"
        :style="batchWave ? { transitionDelay: `${Math.min(index * 24, 150)}ms` } : undefined"
        @toggle="toggleValue(item.value)"
      />
    </div>
  </div>
</template>
