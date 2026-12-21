<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { WlBadge, WlCheckGroup, WlInput, WlReveal, WlTextTransition, type CheckOption } from './ui'
import { api } from '../api/services'
import type { CatalogResponse } from '../api/types'
import { splitValues } from '../utils/build'
import { t } from '../i18n'

const props = withDefaults(defineProps<{
  modelValue: string
  catalog?: CatalogResponse | null
  disabled?: boolean
  ariaLabel?: string
  showSelectAll?: boolean
}>(), { disabled: false, showSelectAll: true })

const emit = defineEmits<{ (event: 'update:modelValue', value: string): void }>()

const localCatalog = ref<CatalogResponse | null>(null)
const showAdvanced = ref(false)
const resolvedCatalog = computed(() => props.catalog || localCatalog.value)
const ranges = computed(() => resolvedCatalog.value?.catalog.ranges || [])
const currentVer = computed(() => resolvedCatalog.value?.catalog.currentWasmlineVersion || '')
const minVer = computed(() => resolvedCatalog.value?.catalog.minimumSupportedWasmlineVersion || '')

const fixedStrategyValues = ['current', 'all', 'earliest', 'latest'] as const

const options = computed<CheckOption[]>(() => {
  const latestRange = ranges.value[ranges.value.length - 1]
  const firstRange = ranges.value[0]
  const base: CheckOption[] = [
    {
      value: 'current',
      label: t('current（当前默认）', 'current (Default)'),
      description: latestRange
        ? `G${latestRange.aotGeneration} · ${currentVer.value || latestRange.fromWasmlineVersion}`
        : t('最新兼容代际', 'Latest compatible generation'),
    },
    {
      value: 'all',
      label: t('all（全部代际）', 'all (All generations)'),
      description: ranges.value.length
        ? t(`覆盖全部 ${ranges.value.length} 个 Generation`, `All ${ranges.value.length} catalog generations`)
        : t('编译所有支持代际', 'Build for every supported generation'),
    },
    {
      value: 'earliest',
      label: t('earliest（最早支持）', 'earliest (Oldest)'),
      description: firstRange
        ? `G${firstRange.aotGeneration} · ${minVer.value || firstRange.fromWasmlineVersion}`
        : t('Catalog 首个代际', 'First catalog generation'),
    },
    {
      value: 'latest',
      label: t('latest（最新代际）', 'latest (Newest)'),
      description: latestRange
        ? `G${latestRange.aotGeneration} · ${latestRange.wasmtimeDistributionVersion}`
        : t('最新发布的 Generation', 'Newest published generation'),
    },
  ]

  if (ranges.value.length > 1) {
    for (const range of ranges.value) {
      base.push({
        value: range.fromWasmlineVersion,
        label: `G${range.aotGeneration} · ${range.fromWasmlineVersion}`,
        description: range.wasmtimeDistributionVersion,
      })
    }
  }
  return base
})

const optionValues = computed(() => new Set(options.value.map((item) => (typeof item === 'string' ? item : item.value))))
const selectedTokens = computed(() => splitValues(props.modelValue))
const selectedPresets = computed(() => selectedTokens.value.filter((token) => optionValues.value.has(token)))
const customTokens = computed(() => selectedTokens.value.filter((token) => !optionValues.value.has(token)))
const customExpression = computed(() => customTokens.value.join(', '))
const isEmptySelection = computed(() => selectedTokens.value.length === 0)

const resolvedSummary = computed(() => {
  if (isEmptySelection.value) return t('未选（保存/构建时回退 current）', 'None (falls back to current)')
  const tokens = selectedTokens.value
  if (!ranges.value.length) return tokens.join(', ')
  const matched = new Set<number>()
  for (const token of tokens) {
    if (token === 'current' || token === 'latest') {
      matched.add(ranges.value[ranges.value.length - 1].aotGeneration)
    } else if (token === 'earliest') {
      matched.add(ranges.value[0].aotGeneration)
    } else if (token === 'all') {
      for (const r of ranges.value) matched.add(r.aotGeneration)
    } else {
      const exact = ranges.value.find((r) => r.fromWasmlineVersion === token)
      if (exact) matched.add(exact.aotGeneration)
    }
  }
  if (!matched.size) return tokens.join(', ')
  return [...matched].sort((a, b) => a - b).map((gen) => `G${gen}`).join(' · ')
})

function updatePresets(next: string[]) {
  const merged = [...next, ...customTokens.value]
  emit('update:modelValue', merged.join(', '))
}

function updateCustomExpression(raw: string | number) {
  const extras = splitValues(String(raw)).filter((token) => !optionValues.value.has(token))
  const merged = [...selectedPresets.value, ...extras]
  emit('update:modelValue', merged.join(', '))
}

onMounted(async () => {
  if (customTokens.value.length) showAdvanced.value = true
  if (props.catalog) return
  try {
    localCatalog.value = await api.catalog()
  } catch {
    // Fallback to built-in fixed strategy options if catalog is temporarily unavailable.
  }
})
</script>

<template>
  <div class="wl-gen-selector">
    <WlCheckGroup
      :model-value="selectedPresets"
      :options="options"
      :disabled="disabled"
      :show-select-all="showSelectAll"
      :aria-label="ariaLabel || 'AOT generations'"
      @update:model-value="updatePresets"
    />
    <div class="wl-gen-selector-foot">
      <div class="wl-row">
        <WlBadge :variant="isEmptySelection ? 'warning' : 'neutral'">
          {{ t('解析目标：', 'Resolves to: ') }}<WlTextTransition :text="resolvedSummary" />
        </WlBadge>
        <span v-if="currentVer" class="wl-field-hint">Wasmline {{ currentVer }}</span>
      </div>
      <button
        type="button"
        class="wl-gen-advanced-toggle"
        :aria-expanded="showAdvanced"
        @click="showAdvanced = !showAdvanced"
      >
        {{ showAdvanced ? t('收起高级表达式', 'Hide advanced expression') : t('高级版本范围表达式', 'Advanced range expression') }}
      </button>
    </div>
    <WlReveal :open="showAdvanced">
      <div class="wl-gen-advanced-box">
        <WlInput
          :model-value="customExpression"
          size="sm"
          :disabled="disabled"
          clearable
          :aria-label="t('自定义 AOT generation 范围表达式', 'Custom AOT generation range expression')"
          :placeholder="t('可选：如 1.0.0-beta1..1.0.0-beta3 或 latest:before=1', 'Optional: e.g. 1.0.0-beta1..1.0.0-beta3 or latest:before=1')"
          @update:model-value="updateCustomExpression"
        />
        <span class="wl-field-hint">
          {{ t(`常用场景直接勾选上方固定策略（${fixedStrategyValues.join(' / ')}）即可，无需手写。`, `For most builds, simply select the fixed strategies above (${fixedStrategyValues.join(' / ')}).`) }}
        </span>
      </div>
    </WlReveal>
  </div>
</template>
