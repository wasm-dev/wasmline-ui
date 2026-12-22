<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { WlBadge, WlCheckGroup, WlIcon, WlInput, WlReveal, WlTextTransition, type CheckOption } from './ui'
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
        ? t(`第 ${latestRange.aotGeneration} 代兼容格式 · Wasmline ${currentVer.value || latestRange.fromWasmlineVersion}`, `Gen ${latestRange.aotGeneration} · Wasmline ${currentVer.value || latestRange.fromWasmlineVersion}`)
        : t('当前最新兼容代际', 'Latest compatible generation'),
    },
    {
      value: 'all',
      label: t('all（全部代际）', 'all (All generations)'),
      description: ranges.value.length
        ? t(`同时编译全部 ${ranges.value.length} 个兼容代际`, `Build all ${ranges.value.length} catalog generations`)
        : t('编译所有支持代际', 'Build every supported generation'),
    },
    {
      value: 'earliest',
      label: t('earliest（最早支持）', 'earliest (Oldest)'),
      description: firstRange
        ? t(`第 ${firstRange.aotGeneration} 代兼容格式 · Wasmline ${minVer.value || firstRange.fromWasmlineVersion}`, `Gen ${firstRange.aotGeneration} · Wasmline ${minVer.value || firstRange.fromWasmlineVersion}`)
        : t('最早发布的兼容代际', 'Earliest catalog generation'),
    },
    {
      value: 'latest',
      label: t('latest（最新代际）', 'latest (Newest)'),
      description: latestRange
        ? t(`第 ${latestRange.aotGeneration} 代 · Wasmtime ${latestRange.wasmtimeDistributionVersion}`, `Gen ${latestRange.aotGeneration} · Wasmtime ${latestRange.wasmtimeDistributionVersion}`)
        : t('最新发布的兼容代际', 'Newest published generation'),
    },
  ]

  if (ranges.value.length > 1) {
    for (const range of ranges.value) {
      base.push({
        value: range.fromWasmlineVersion,
        label: t(`第 ${range.aotGeneration} 代 · ${range.fromWasmlineVersion}`, `Gen ${range.aotGeneration} · ${range.fromWasmlineVersion}`),
        description: `Wasmtime ${range.wasmtimeDistributionVersion}`,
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
  if (isEmptySelection.value) return t('未选择（保存或构建时默认使用 current）', 'None selected (defaults to current)')
  const tokens = selectedTokens.value
  if (!ranges.value.length) return tokens.join(', ')
  const matched = new Map<number, string>()
  for (const token of tokens) {
    if (token === 'current' || token === 'latest') {
      const r = ranges.value[ranges.value.length - 1]
      matched.set(r.aotGeneration, r.fromWasmlineVersion)
    } else if (token === 'earliest') {
      const r = ranges.value[0]
      matched.set(r.aotGeneration, r.fromWasmlineVersion)
    } else if (token === 'all') {
      for (const r of ranges.value) matched.set(r.aotGeneration, r.fromWasmlineVersion)
    } else {
      const exact = ranges.value.find((r) => r.fromWasmlineVersion === token)
      if (exact) matched.set(exact.aotGeneration, exact.fromWasmlineVersion)
    }
  }
  if (!matched.size) return tokens.join(', ')
  return [...matched.entries()]
    .sort((a, b) => a[0] - b[0])
    .map(([gen, fromVer]) => t(`第 ${gen} 代 AOT（Wasmline ${fromVer}+）`, `AOT Gen ${gen} (Wasmline ${fromVer}+)`))
    .join(' · ')
})

const generationHelpTooltip = computed(() =>
  t(
    'AOT Generation（兼容代际）代表不同时期 Wasmline 运行时的二进制兼容版本；同一代际共用固定的 Wasmtime 编译参数与 Profile ID。',
    'An AOT Generation represents a binary-compatible Wasmline runtime era sharing a frozen Wasmtime compile profile and Profile ID.',
  ),
)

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
        <WlBadge
          :variant="isEmptySelection ? 'warning' : 'neutral'"
          :data-wl-tooltip="generationHelpTooltip"
        >
          {{ t('实际编译目标：', 'Resolved AOT target: ') }}<WlTextTransition :text="resolvedSummary" />
        </WlBadge>
        <span v-if="currentVer" class="wl-field-hint">{{ t(`当前运行时 Wasmline ${currentVer}`, `Current Wasmline ${currentVer}`) }}</span>
      </div>
      <button
        type="button"
        class="wl-gen-advanced-toggle"
        :aria-expanded="showAdvanced"
        @click="showAdvanced = !showAdvanced"
      >
        <Transition name="wl-icon-swap" mode="out-in">
          <WlIcon :key="showAdvanced ? 'open' : 'closed'" :name="showAdvanced ? 'chevron-down' : 'sliders'" :size="13" />
        </Transition>
        <span>{{ showAdvanced ? t('收起按版本区间筛选', 'Hide custom version range') : t('按版本区间筛选（高级）', 'Custom version range (Advanced)') }}</span>
      </button>
    </div>
    <WlReveal :show="showAdvanced">
      <div class="wl-gen-advanced-box">
        <span class="wl-field-hint">
          {{
            t(
              '仅在需要手动指定历史 Wasmline 版本区间（如 1.0.0-beta1..1.0.0-beta3 或 latest:before=1）时使用；常规构建只需直接勾选上方卡片，无需填写此处。',
              'Optional: manually specify a Wasmline version range (e.g. 1.0.0-beta1..1.0.0-beta3 or latest:before=1). Most builds only need the preset cards above.',
            )
          }}
        </span>
        <WlInput
          :model-value="customExpression"
          size="sm"
          :disabled="disabled"
          clearable
          :aria-label="t('自定义 Wasmline 版本范围表达式', 'Custom Wasmline version range expression')"
          :placeholder="t('可选示例：1.0.0-beta1..1.0.0-beta3 或 latest:before=1', 'Example: 1.0.0-beta1..1.0.0-beta3 or latest:before=1')"
          @update:model-value="updateCustomExpression"
        />
        <span class="wl-field-hint">
          {{ t(`上方预设已覆盖常用策略（${fixedStrategyValues.join(' / ')}）。`, `The cards above already cover common strategies (${fixedStrategyValues.join(' / ')}).`) }}
        </span>
      </div>
    </WlReveal>
  </div>
</template>
