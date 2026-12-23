<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { WlBadge, WlCheckCard, WlIcon, WlInput, WlReveal, WlTextTransition } from './ui'
import { api } from '../api/services'
import type { CatalogResponse } from '../api/types'
import { rangeVersionSpan, resolveAotSelection } from '../utils/aotSelection'
import { splitValues } from '../utils/build'
import { t } from '../i18n'

type SelectionMode = 'current' | 'all' | 'custom'

const props = withDefaults(defineProps<{
  modelValue: string
  catalog?: CatalogResponse | null
  disabled?: boolean
  ariaLabel?: string
  showSelectAll?: boolean
}>(), { disabled: false, showSelectAll: true })

const emit = defineEmits<{
  (event: 'update:modelValue', value: string): void
  (event: 'validity-change', valid: boolean): void
}>()

const localCatalog = ref<CatalogResponse | null>(null)
const explicitCustom = ref(false)
const manualInput = ref('')
const checkedVersions = ref<string[]>([])
let internalUpdating = false

const resolvedCatalog = computed(() => props.catalog || localCatalog.value)
const catalogData = computed(() => resolvedCatalog.value?.catalog || null)
const ranges = computed(() => catalogData.value?.ranges || [])
const currentVer = computed(() => catalogData.value?.currentWasmlineVersion || '')
const minVer = computed(() => catalogData.value?.minimumSupportedWasmlineVersion || '')
const rangeVersionSet = computed(() => new Set(ranges.value.map((r) => r.fromWasmlineVersion)))

const selectedTokens = computed(() => splitValues(props.modelValue))

const activeMode = computed<SelectionMode>(() => {
  if (explicitCustom.value) return 'custom'
  const tokens = selectedTokens.value
  if (tokens.length === 0) return 'current'
  if (tokens.length === 1 && tokens[0] === 'current') return 'current'
  if (tokens.length === 1 && tokens[0] === 'all') return 'all'
  return 'custom'
})

function syncCustomStateFromModel() {
  if (internalUpdating) return
  const tokens = selectedTokens.value
  if (tokens.length === 1 && (tokens[0] === 'current' || tokens[0] === 'all')) {
    if (!explicitCustom.value) {
      checkedVersions.value = []
      manualInput.value = ''
    }
    return
  }
  const matchedCards: string[] = []
  const extras: string[] = []
  for (const token of tokens) {
    if (rangeVersionSet.value.has(token)) {
      if (!matchedCards.includes(token)) matchedCards.push(token)
    } else {
      extras.push(token)
    }
  }
  checkedVersions.value = matchedCards
  manualInput.value = extras.join(', ')
}

watch([() => props.modelValue, ranges], syncCustomStateFromModel, { immediate: true })

function emitTokens(tokens: string[]) {
  const unique = [...new Set(tokens.map((v) => v.trim()).filter(Boolean))]
  internalUpdating = true
  emit('update:modelValue', unique.join(', '))
  internalUpdating = false
}

function selectMode(mode: SelectionMode) {
  if (props.disabled) return
  if (mode === 'current') {
    explicitCustom.value = false
    checkedVersions.value = []
    manualInput.value = ''
    emitTokens(['current'])
    return
  }
  if (mode === 'all') {
    explicitCustom.value = false
    checkedVersions.value = []
    manualInput.value = ''
    emitTokens(['all'])
    return
  }
  explicitCustom.value = true
  const tokens = selectedTokens.value
  if (tokens.length === 0 || (tokens.length === 1 && (tokens[0] === 'current' || tokens[0] === 'all'))) {
    const latestFrom = ranges.value[ranges.value.length - 1]?.fromWasmlineVersion
    if (latestFrom) {
      checkedVersions.value = [latestFrom]
      manualInput.value = ''
      emitTokens([latestFrom])
    } else {
      checkedVersions.value = []
      manualInput.value = ''
      emitTokens(['current'])
    }
  } else {
    syncCustomStateFromModel()
  }
}

function toggleGenerationVersion(fromVersion: string) {
  if (props.disabled) return
  explicitCustom.value = true
  const next = checkedVersions.value.includes(fromVersion)
    ? checkedVersions.value.filter((v) => v !== fromVersion)
    : [...checkedVersions.value, fromVersion]
  checkedVersions.value = next
  emitTokens([...next, ...splitValues(manualInput.value)])
}

function onManualInput(raw: string | number) {
  explicitCustom.value = true
  manualInput.value = String(raw)
  emitTokens([...checkedVersions.value, ...splitValues(manualInput.value)])
}

const quickExpressions = computed(() => {
  const list: Array<{ token: string; label: string }> = [
    { token: 'earliest', label: 'earliest' },
    { token: 'latest', label: 'latest' },
    { token: 'latest:before=1', label: 'latest:before=1' },
  ]
  if (minVer.value && currentVer.value) {
    const span = `${minVer.value}..${currentVer.value}`
    list.push({ token: span, label: span })
  }
  return list
})

const manualTokenList = computed(() => splitValues(manualInput.value))

function toggleQuickExpression(token: string) {
  if (props.disabled) return
  explicitCustom.value = true
  const current = manualTokenList.value
  const next = current.includes(token)
    ? current.filter((item) => item !== token)
    : [...current, token]
  manualInput.value = next.join(', ')
  emitTokens([...checkedVersions.value, ...next])
}

const resolution = computed(() => resolveAotSelection(catalogData.value, selectedTokens.value))

watch(
  () => resolution.value.valid,
  (valid) => emit('validity-change', valid),
  { immediate: true },
)

const isEmptySelection = computed(() => selectedTokens.value.length === 0)

const resolvedSummary = computed(() => {
  if (isEmptySelection.value) {
    return t('未选择（默认回退为 current）', 'None selected (defaults to current)')
  }
  if (!ranges.value.length) return selectedTokens.value.join(', ')
  if (!resolution.value.valid) {
    return t('表达式无效，请检查下方提示', 'Invalid expression — see details below')
  }
  return resolution.value.ranges
    .map((r) => {
      const idx = ranges.value.findIndex((item) => item.aotGeneration === r.aotGeneration)
      const span = rangeVersionSpan(ranges.value, idx, currentVer.value)
      return t(`第 ${r.aotGeneration} 代 AOT（${span}）`, `AOT Gen ${r.aotGeneration} (${span})`)
    })
    .join(' · ')
})

const modeCards = computed(() => {
  const latestRange = ranges.value[ranges.value.length - 1]
  const count = ranges.value.length
  return [
    {
      id: 'current' as SelectionMode,
      label: t('当前默认 (current)', 'Current default (current)'),
      description: latestRange
        ? t(`第 ${latestRange.aotGeneration} 代 · Wasmline ${currentVer.value || latestRange.fromWasmlineVersion}`, `Gen ${latestRange.aotGeneration} · Wasmline ${currentVer.value || latestRange.fromWasmlineVersion}`)
        : t('匹配当前运行时兼容代际', 'Matches current runtime generation'),
      icon: 'sparkles',
    },
    {
      id: 'all' as SelectionMode,
      label: t('全部兼容代际 (all)', 'All generations (all)'),
      description: count
        ? t(`同时编译 catalog 内全部 ${count} 个兼容代际`, `Build all ${count} catalog generation(s)`)
        : t('编译所有已知兼容代际', 'Build every supported generation'),
      icon: 'layers',
    },
    {
      id: 'custom' as SelectionMode,
      label: t('自定义选择', 'Custom selection'),
      description: t('按真实代际、版本区间或窗口表达式组合', 'Pick generations, version ranges, or window rules'),
      icon: 'sliders',
    },
  ]
})

const generationHelpTooltip = computed(() =>
  t(
    'AOT Generation（兼容代际）代表不同时期 Wasmline 运行时的二进制兼容版本；同一代际共用固定的 Wasmtime 编译参数与 Profile ID。',
    'An AOT Generation represents a binary-compatible Wasmline runtime era sharing a frozen Wasmtime compile profile and Profile ID.',
  ),
)

onMounted(async () => {
  if (props.catalog) return
  try {
    localCatalog.value = await api.catalog()
  } catch {
    // Fallback to built-in strategy modes if catalog is temporarily unavailable.
  }
})
</script>

<template>
  <div class="wl-gen-selector">
    <div class="wl-gen-mode-grid" role="radiogroup" :aria-label="ariaLabel || 'AOT generations'">
      <button
        v-for="card in modeCards"
        :key="card.id"
        type="button"
        role="radio"
        class="wl-gen-mode-card"
        :class="{ 'is-selected': activeMode === card.id }"
        :aria-checked="activeMode === card.id"
        :disabled="disabled"
        @click="selectMode(card.id)"
      >
        <span class="wl-gen-mode-radio" aria-hidden="true">
          <span class="wl-gen-mode-dot"></span>
        </span>
        <span class="wl-gen-mode-copy">
          <span class="wl-gen-mode-title">
            <WlIcon :name="card.icon" :size="14" />
            <span>{{ card.label }}</span>
          </span>
          <span class="wl-gen-mode-desc">{{ card.description }}</span>
        </span>
      </button>
    </div>

    <div v-if="ranges.length === 1 && activeMode !== 'custom'" class="wl-gen-single-note">
      <WlIcon name="info" :size="13" />
      <span>
        {{
          t(
            `当前 catalog 仅包含第 ${ranges[0].aotGeneration} 代 AOT（Wasmline ${minVer} ~ ${currentVer}），current 与 all 均解析为该代际；未来新增代际时会自动展示。`,
            `Current catalog only contains AOT Gen ${ranges[0].aotGeneration} (Wasmline ${minVer} ~ ${currentVer}); both current and all resolve to it. New generations will appear automatically.`,
          )
        }}
      </span>
    </div>

    <WlReveal :show="activeMode === 'custom'">
      <div class="wl-gen-custom-panel">
        <div v-if="ranges.length" class="wl-gen-custom-block">
          <div class="wl-spread">
            <span class="wl-field-label">{{ t('Catalog 兼容代际（可多选求并集）', 'Catalog generations (union multi-select)') }}</span>
            <span v-if="minVer && currentVer" class="wl-field-hint wl-mono">
              {{ t('支持版本：', 'Supported: ') }}{{ minVer }} ~ {{ currentVer }}
            </span>
          </div>
          <div class="wl-check-group">
            <WlCheckCard
              v-for="(range, idx) in ranges"
              :key="range.aotGeneration"
              :checked="checkedVersions.includes(range.fromWasmlineVersion)"
              :label="t(`第 ${range.aotGeneration} 代 · ${rangeVersionSpan(ranges, idx, currentVer)}`, `Gen ${range.aotGeneration} · ${rangeVersionSpan(ranges, idx, currentVer)}`)"
              :description="`Wasmtime ${range.wasmtimeDistributionVersion} · ${range.changedBackends.join(' + ')}`"
              :disabled="disabled"
              @toggle="toggleGenerationVersion(range.fromWasmlineVersion)"
            />
          </div>
        </div>

        <div class="wl-gen-custom-block">
          <div class="wl-spread">
            <label class="wl-field-label">{{ t('版本区间 / 窗口表达式（可选，逗号分隔）', 'Version range / window expression (optional, comma-separated)') }}</label>
          </div>
          <WlInput
            :model-value="manualInput"
            size="sm"
            :disabled="disabled"
            clearable
            :aria-label="t('自定义 Wasmline 版本范围表达式', 'Custom Wasmline version range expression')"
            :placeholder="minVer && currentVer
              ? t(`示例：${minVer}..${currentVer}、${currentVer} 或 latest:before=1`, `e.g. ${minVer}..${currentVer}, ${currentVer}, or latest:before=1`)
              : t('示例：1.0.0-beta1..1.0.0-beta3 或 latest:before=1', 'e.g. 1.0.0-beta1..1.0.0-beta3 or latest:before=1')"
            @update:model-value="onManualInput"
          />
          <div class="wl-port-chips">
            <span class="wl-field-hint">{{ t('快捷填入：', 'Quick insert:') }}</span>
            <button
              v-for="item in quickExpressions"
              :key="item.token"
              type="button"
              class="wl-port-chip wl-mono"
              :class="{ 'is-active': manualTokenList.includes(item.token) }"
              :disabled="disabled"
              @click="toggleQuickExpression(item.token)"
            >
              {{ item.label }}
            </button>
          </div>
        </div>

        <div v-if="!resolution.valid && resolution.error" class="wl-gen-error-box" role="alert">
          <WlIcon name="alert" :size="14" />
          <span>{{ resolution.error }}</span>
        </div>
      </div>
    </WlReveal>

    <div class="wl-gen-selector-foot">
      <div class="wl-row">
        <WlBadge
          :variant="!resolution.valid ? 'error' : isEmptySelection ? 'warning' : 'neutral'"
          :data-wl-tooltip="generationHelpTooltip"
        >
          {{ t('实际编译目标：', 'Resolved AOT target: ') }}<WlTextTransition :text="resolvedSummary" />
        </WlBadge>
        <span v-if="currentVer" class="wl-field-hint">{{ t(`当前运行时 Wasmline ${currentVer}`, `Current Wasmline ${currentVer}`) }}</span>
      </div>
    </div>
  </div>
</template>
