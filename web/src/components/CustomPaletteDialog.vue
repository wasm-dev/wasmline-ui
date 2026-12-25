<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { WlButton, WlDialog, WlIcon, WlInput } from './ui'
import { schemeFor, useThemeStore } from '../stores/theme'
import { useToastStore } from '../stores/toast'
import { t } from '../i18n'

const props = defineProps<{ open: boolean }>()
const emit = defineEmits<{ (event: 'close'): void }>()

const theme = useThemeStore()
const toast = useToastStore()

const activeRole = ref<0 | 1 | 2>(0)
const draftHexes = ref<[string, string, string]>(['#0E7471', '#4B6462', '#795A30'])
const hexInput = ref('#0E7471')
const hexError = ref('')
const sbPlaneRef = ref<HTMLElement | null>(null)
const hueTrackRef = ref<HTMLElement | null>(null)

const hue = ref(178)
const sat = ref(88)
const val = ref(45)

const QUICK_SWATCHES = [
  '#0E7471', '#2563EB', '#4F46E5', '#7C3AED', '#DB2777',
  '#DC2626', '#D97706', '#15803D', '#0F766E', '#334155',
]

function intToHex(color: number): string {
  return `#${Math.max(0, Math.min(0xffffff, Math.round(color))).toString(16).padStart(6, '0').toUpperCase()}`
}

function hexToRgb(hex: string): [number, number, number] {
  const clean = hex.replace('#', '')
  const num = parseInt(clean, 16)
  return [(num >> 16) & 255, (num >> 8) & 255, num & 255]
}

function rgbToHex(r: number, g: number, b: number): string {
  const c = (n: number) => Math.max(0, Math.min(255, Math.round(n))).toString(16).padStart(2, '0')
  return `#${c(r)}${c(g)}${c(b)}`.toUpperCase()
}

function rgbToHsv(r: number, g: number, b: number): [number, number, number] {
  const rn = r / 255
  const gn = g / 255
  const bn = b / 255
  const max = Math.max(rn, gn, bn)
  const min = Math.min(rn, gn, bn)
  const delta = max - min
  let h = 0
  if (delta > 0) {
    if (max === rn) h = 60 * (((gn - bn) / delta) % 6)
    else if (max === gn) h = 60 * ((bn - rn) / delta + 2)
    else h = 60 * ((rn - gn) / delta + 4)
  }
  if (h < 0) h += 360
  const s = max === 0 ? 0 : (delta / max) * 100
  const v = max * 100
  return [Math.round(h), Math.round(s), Math.round(v)]
}

function hsvToHex(h: number, s: number, v: number): string {
  const hn = ((h % 360) + 360) % 360
  const sn = Math.max(0, Math.min(100, s)) / 100
  const vn = Math.max(0, Math.min(100, v)) / 100
  const c = vn * sn
  const x = c * (1 - Math.abs(((hn / 60) % 2) - 1))
  const m = vn - c
  let rp = 0
  let gp = 0
  let bp = 0
  if (hn < 60) [rp, gp, bp] = [c, x, 0]
  else if (hn < 120) [rp, gp, bp] = [x, c, 0]
  else if (hn < 180) [rp, gp, bp] = [0, c, x]
  else if (hn < 240) [rp, gp, bp] = [0, x, c]
  else if (hn < 300) [rp, gp, bp] = [x, 0, c]
  else [rp, gp, bp] = [c, 0, x]
  return rgbToHex((rp + m) * 255, (gp + m) * 255, (bp + m) * 255)
}

function loadRoleIntoPicker(role: 0 | 1 | 2) {
  activeRole.value = role
  const hex = draftHexes.value[role]
  hexInput.value = hex
  hexError.value = ''
  const [r, g, b] = hexToRgb(hex)
  const [h, s, v] = rgbToHsv(r, g, b)
  hue.value = h
  sat.value = s
  val.value = v
}

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    draftHexes.value = [
      intToHex(theme.customSeeds[0] ?? 0x0e7471),
      intToHex(theme.customSeeds[1] ?? 0x4b6462),
      intToHex(theme.customSeeds[2] ?? 0x795a30),
    ]
    loadRoleIntoPicker(0)
  },
  { immediate: true },
)

function commitHsv() {
  const hex = hsvToHex(hue.value, sat.value, val.value)
  draftHexes.value[activeRole.value] = hex
  hexInput.value = hex
  hexError.value = ''
}

function onHexTyped(raw: string | number) {
  const text = String(raw).trim().toUpperCase()
  hexInput.value = text
  const normalized = text.startsWith('#') ? text : `#${text}`
  if (/^#[0-9A-F]{6}$/.test(normalized)) {
    hexError.value = ''
    draftHexes.value[activeRole.value] = normalized
    const [r, g, b] = hexToRgb(normalized)
    const [h, s, v] = rgbToHsv(r, g, b)
    hue.value = h
    sat.value = s
    val.value = v
  } else {
    hexError.value = t('请输入 6 位十六进制色值，例如 #0E7471', 'Enter a 6-digit hex color such as #0E7471')
  }
}

function pickSwatch(hex: string) {
  draftHexes.value[activeRole.value] = hex
  loadRoleIntoPicker(activeRole.value)
}

function harmonizeFromPrimary() {
  const [r, g, b] = hexToRgb(draftHexes.value[0])
  const [h, s, v] = rgbToHsv(r, g, b)
  const secondary = hsvToHex((h + 12) % 360, Math.max(18, Math.round(s * 0.36)), Math.max(36, Math.min(54, v)))
  const tertiary = hsvToHex((h + 152) % 360, Math.max(35, Math.min(72, Math.round(s * 0.78))), Math.max(42, Math.min(62, v + 6)))
  draftHexes.value = [draftHexes.value[0], secondary, tertiary]
  loadRoleIntoPicker(activeRole.value)
}

function resetToDefaultPalette() {
  draftHexes.value = ['#2B5CE6', '#52607A', '#A87B32']
  loadRoleIntoPicker(0)
}

function updateSbFromPointer(event: PointerEvent) {
  const el = sbPlaneRef.value
  if (!el) return
  const rect = el.getBoundingClientRect()
  const x = Math.max(0, Math.min(1, (event.clientX - rect.left) / Math.max(1, rect.width)))
  const y = Math.max(0, Math.min(1, (event.clientY - rect.top) / Math.max(1, rect.height)))
  sat.value = Math.round(x * 100)
  val.value = Math.round((1 - y) * 100)
  commitHsv()
}

function onSbPointerDown(event: PointerEvent) {
  const el = sbPlaneRef.value
  if (!el) return
  el.setPointerCapture?.(event.pointerId)
  updateSbFromPointer(event)
  const onMove = (moveEvent: PointerEvent) => updateSbFromPointer(moveEvent)
  const onUp = () => {
    window.removeEventListener('pointermove', onMove)
    window.removeEventListener('pointerup', onUp)
  }
  window.addEventListener('pointermove', onMove)
  window.addEventListener('pointerup', onUp)
}

function updateHueFromPointer(event: PointerEvent) {
  const el = hueTrackRef.value
  if (!el) return
  const rect = el.getBoundingClientRect()
  const x = Math.max(0, Math.min(1, (event.clientX - rect.left) / Math.max(1, rect.width)))
  hue.value = Math.round(x * 360)
  commitHsv()
}

function onHuePointerDown(event: PointerEvent) {
  const el = hueTrackRef.value
  if (!el) return
  el.setPointerCapture?.(event.pointerId)
  updateHueFromPointer(event)
  const onMove = (moveEvent: PointerEvent) => updateHueFromPointer(moveEvent)
  const onUp = () => {
    window.removeEventListener('pointermove', onMove)
    window.removeEventListener('pointerup', onUp)
  }
  window.addEventListener('pointermove', onMove)
  window.addEventListener('pointerup', onUp)
}

const roleLabels = computed(() => [
  { index: 0 as const, label: t('主色', 'Primary'), desc: t('按钮与选中高亮', 'Buttons & active highlights') },
  { index: 1 as const, label: t('辅助色', 'Secondary'), desc: t('次级容器与标签', 'Tonal panels & badges') },
  { index: 2 as const, label: t('第三色', 'Tertiary'), desc: t('点缀与强调层次', 'Accents & depth') },
])

const pureHueHex = computed(() => hsvToHex(hue.value, 100, 100))

const previewSeeds = computed(() =>
  draftHexes.value.map((hex) => parseInt(hex.slice(1), 16)),
)

const previewScheme = computed(() =>
  schemeFor('custom', theme.tone === 'dark', previewSeeds.value),
)

function applyColors() {
  if (hexError.value) return
  if (theme.setCustomSeeds([...draftHexes.value])) {
    toast.show(t('自定义配色已应用到当前界面', 'Custom colors applied to the current interface'))
    emit('close')
  }
}
</script>

<template>
  <WlDialog
    :open="open"
    :title="t('调配自定义配色', 'Custom palette studio')"
    icon="palette"
    wide
    @close="emit('close')"
  >
    <div class="wl-palette-studio">
      <div class="wl-palette-role-tabs" role="tablist" :aria-label="t('配色角色', 'Color roles')">
        <button
          v-for="role in roleLabels"
          :key="role.index"
          type="button"
          role="tab"
          class="wl-palette-role-tab"
          :class="{ 'is-active': activeRole === role.index }"
          :aria-selected="activeRole === role.index"
          @click="loadRoleIntoPicker(role.index)"
        >
          <span class="wl-palette-role-swatch" :style="{ background: draftHexes[role.index] }" aria-hidden="true"></span>
          <span class="wl-palette-role-meta">
            <span class="wl-palette-role-name">{{ role.label }}</span>
            <span class="wl-palette-role-hex wl-mono">{{ draftHexes[role.index] }}</span>
          </span>
        </button>
      </div>

      <div class="wl-palette-picker-grid">
        <div class="wl-palette-picker-left">
          <div
            ref="sbPlaneRef"
            class="wl-color-plane"
            :style="{ backgroundColor: pureHueHex }"
            @pointerdown="onSbPointerDown"
          >
            <div class="wl-color-plane-white"></div>
            <div class="wl-color-plane-black"></div>
            <span
              class="wl-color-plane-thumb"
              :style="{ left: `${sat}%`, top: `${100 - val}%`, background: draftHexes[activeRole] }"
              aria-hidden="true"
            ></span>
          </div>

          <div
            ref="hueTrackRef"
            class="wl-hue-slider"
            role="slider"
            :aria-label="t('色相', 'Hue')"
            :aria-valuemin="0"
            :aria-valuemax="360"
            :aria-valuenow="hue"
            tabindex="0"
            @pointerdown="onHuePointerDown"
            @keydown.left.prevent="hue = (hue + 355) % 360; commitHsv()"
            @keydown.right.prevent="hue = (hue + 5) % 360; commitHsv()"
          >
            <span
              class="wl-hue-thumb"
              :style="{ left: `${(hue / 360) * 100}%`, background: pureHueHex }"
              aria-hidden="true"
            ></span>
          </div>

          <div class="wl-palette-swatches">
            <button
              v-for="swatch in QUICK_SWATCHES"
              :key="swatch"
              type="button"
              class="wl-quick-swatch"
              :class="{ 'is-active': draftHexes[activeRole] === swatch }"
              :style="{ background: swatch }"
              :aria-label="swatch"
              :data-wl-tooltip="swatch"
              @click="pickSwatch(swatch)"
            ></button>
          </div>
        </div>

        <div class="wl-palette-picker-right">
          <div class="wl-field">
            <label class="wl-field-label">{{ roleLabels[activeRole].label }} · HEX</label>
            <WlInput
              :model-value="hexInput"
              size="sm"
              :error="hexError"
              placeholder="#0E7471"
              :aria-label="`${roleLabels[activeRole].label} HEX`"
              @update:model-value="onHexTyped"
            />
          </div>

          <WlButton variant="tonal" size="sm" icon="wand" block @click="harmonizeFromPrimary">
            {{ t('按主色自动搭配辅色', 'Harmonize from primary') }}
          </WlButton>

          <div
            class="wl-palette-live-preview"
            :style="{
              background: previewScheme.background,
              borderColor: previewScheme.outlineVariant,
              color: previewScheme.onBackground,
            }"
          >
            <div class="wl-palette-live-head">
              <span class="wl-palette-live-label" :style="{ color: previewScheme.onSurfaceVariant }">{{ t('实时效果预览', 'Live preview') }}</span>
              <span
                class="wl-palette-live-badge"
                :style="{ background: previewScheme.tertiaryContainer, color: previewScheme.onTertiaryContainer }"
              >
                {{ theme.tone === 'dark' ? t('夜间', 'Dark') : t('日间', 'Light') }}
              </span>
            </div>
            <div
              class="wl-palette-live-card"
              :style="{ background: previewScheme.surface, borderColor: previewScheme.outlineVariant }"
            >
              <div
                class="wl-palette-live-active"
                :style="{ background: previewScheme.primaryContainer, color: previewScheme.onPrimaryContainer }"
              >
                <span class="wl-palette-live-pill" :style="{ background: previewScheme.primary }"></span>
                <span>wasmline-ui</span>
              </div>
              <div class="wl-palette-live-actions">
                <span
                  class="wl-palette-live-btn"
                  :style="{ background: previewScheme.primary, color: previewScheme.onPrimary }"
                >
                  {{ t('主操作', 'Primary') }}
                </span>
                <span
                  class="wl-palette-live-btn"
                  :style="{ background: previewScheme.secondaryContainer, color: previewScheme.onSecondaryContainer }"
                >
                  {{ t('次操作', 'Tonal') }}
                </span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <template #footer>
      <div class="wl-spread" style="width: 100%;">
        <WlButton variant="text" size="sm" icon="reset" @click="resetToDefaultPalette">{{ t('恢复钴蓝基底', 'Reset to Cobalt Slate') }}</WlButton>
        <div class="wl-btn-row">
          <WlButton variant="outlined" @click="emit('close')">{{ t('取消', 'Cancel') }}</WlButton>
          <WlButton variant="primary" icon="check" :disabled="!!hexError" @click="applyColors">{{ t('应用配色', 'Apply palette') }}</WlButton>
        </div>
      </div>
    </template>
  </WlDialog>
</template>
