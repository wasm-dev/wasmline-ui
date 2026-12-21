<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, useId } from 'vue'
import { WlIcon } from './ui'
import { PRESETS, schemeFor, useThemeStore } from '../stores/theme'

const theme = useThemeStore()
const uid = useId()
const open = ref(false)
const root = ref<HTMLElement | null>(null)
const trigger = ref<HTMLButtonElement | null>(null)
const active = ref(0)
const items = computed(() => [...PRESETS, { id: 'custom', zh: '自定义', en: 'Custom', seeds: theme.customSeeds }])
function focusItem(index: number) {
  active.value = index
  nextTick(() => document.getElementById(`${uid}-palette-${index}`)?.focus())
}
function close(returnFocus = false) {
  open.value = false
  if (returnFocus) nextTick(() => trigger.value?.focus())
}
function show() {
  open.value = true
  focusItem(Math.max(0, items.value.findIndex((item) => item.id === theme.palette)))
}
function pick(id: string, event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  close(true)
  theme.setAppearance(id, theme.tone, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}
function keydown(event: KeyboardEvent) {
  const count = items.value.length
  if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); close(true) }
  else if (event.key === 'Tab') close()
  else if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) {
    event.preventDefault()
    if (!open.value) { show(); return }
    focusItem(event.key === 'Home' ? 0 : event.key === 'End' ? count - 1 : (active.value + (event.key === 'ArrowDown' ? 1 : -1) + count) % count)
  }
}
function outside(event: PointerEvent) { if (open.value && !root.value?.contains(event.target as Node)) close() }
function toggleTone(event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  theme.toggleTone({ x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}
onMounted(() => document.addEventListener('pointerdown', outside))
onBeforeUnmount(() => document.removeEventListener('pointerdown', outside))
</script>

<template>
  <div class="wl-theme-controls">
    <div ref="root" class="wl-palette-menu">
      <button ref="trigger" class="wl-palette-trigger" type="button" aria-haspopup="menu" :aria-expanded="open"
        :aria-controls="`${uid}-palette`" aria-label="选择主题配色" @click="open ? close() : show()" @keydown="keydown">
        <span class="wl-palette-dots" aria-hidden="true">
          <span :style="{ background: theme.scheme.primary }"></span>
          <span :style="{ background: theme.scheme.tertiary }"></span>
          <span :style="{ background: theme.scheme.secondary }"></span>
        </span>
        <span>配色</span><WlIcon class="wl-palette-chevron" name="chevron" :size="14" />
      </button>
      <Transition name="wl-popover">
        <div v-if="open" :id="`${uid}-palette`" class="wl-palette-popover wl-glass-strong" role="menu" aria-label="主题配色" @keydown="keydown">
          <div class="wl-palette-menu-header">主题配色</div>
          <button v-for="(item, index) in items" :id="`${uid}-palette-${index}`" :key="item.id" type="button"
            class="wl-palette-menu-item" :class="{ active: theme.palette === item.id }" role="menuitemradio"
            :aria-checked="theme.palette === item.id" :tabindex="index === active ? 0 : -1" @focus="active = index" @click="pick(item.id, $event)">
            <span class="wl-palette-item-swatch" aria-hidden="true"><i :style="{ background: schemeFor(item.id, theme.tone === 'dark', theme.customSeeds).primary }"></i></span>
            <span class="wl-palette-item-name">{{ item.zh }} · {{ item.en }}</span>
            <WlIcon v-if="theme.palette === item.id" name="check" :size="15" />
          </button>
        </div>
      </Transition>
    </div>
    <button class="wl-tone-toggle" type="button" :aria-label="theme.tone === 'dark' ? '切换为日间模式' : '切换为夜间模式'"
      :aria-pressed="theme.tone === 'dark'" @click="toggleTone">
      <span class="icon-sun" aria-hidden="true"><WlIcon name="sun" :size="18" /></span>
      <span class="icon-moon" aria-hidden="true"><WlIcon name="moon" :size="18" /></span>
    </button>
  </div>
</template>
