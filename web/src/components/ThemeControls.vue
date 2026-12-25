<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, useId } from 'vue'
import { WlIcon } from './ui'
import DownloadsPopover from './DownloadsPopover.vue'
import { PRESETS, schemeFor, useThemeStore } from '../stores/theme'
import { useUpdateStore } from '../stores/update'
import { locale, setLocale, t, type Locale } from '../i18n'

const emit = defineEmits<{ (event: 'open-command-palette'): void }>()
const theme = useThemeStore()
const update = useUpdateStore()
const uid = useId()
const downloadsRef = ref<InstanceType<typeof DownloadsPopover> | null>(null)
const paletteOpen = ref(false)
const paletteRoot = ref<HTMLElement | null>(null)
const paletteTrigger = ref<HTMLButtonElement | null>(null)
const paletteActive = ref(0)

const cardStyleOpen = ref(false)
const cardStyleRoot = ref<HTMLElement | null>(null)
const cardStyleTrigger = ref<HTMLButtonElement | null>(null)
const cardStyleActive = ref(0)

const localeOpen = ref(false)
const localeRoot = ref<HTMLElement | null>(null)
const localeTrigger = ref<HTMLButtonElement | null>(null)
const localeActive = ref(0)

const localeItems: { id: Locale; label: string; code: string }[] = [
  { id: 'zh', label: '简体中文', code: '中' },
  { id: 'en', label: 'English', code: 'EN' },
]

const items = computed(() => [...PRESETS, { id: 'custom', zh: '自定义', en: 'Custom', seeds: theme.customSeeds }])
function paletteLabel(item: { zh: string; en: string }) {
  return locale.value === 'en' ? item.en : `${item.zh} · ${item.en}`
}
function focusPaletteItem(index: number) {
  paletteActive.value = index
  nextTick(() => document.getElementById(`${uid}-palette-${index}`)?.focus())
}
function closePalette(returnFocus = false) {
  paletteOpen.value = false
  if (returnFocus) nextTick(() => paletteTrigger.value?.focus())
}
function showPalette() {
  localeOpen.value = false
  cardStyleOpen.value = false
  downloadsRef.value?.close()
  paletteOpen.value = true
  focusPaletteItem(Math.max(0, items.value.findIndex((item) => item.id === theme.palette)))
}
function pickPalette(id: string, event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  closePalette(true)
  theme.setAppearance(id, theme.tone, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}
function paletteKeydown(event: KeyboardEvent) {
  const count = items.value.length
  if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); closePalette(true) }
  else if (event.key === 'Tab') closePalette()
  else if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) {
    event.preventDefault()
    if (!paletteOpen.value) { showPalette(); return }
    focusPaletteItem(event.key === 'Home' ? 0 : event.key === 'End' ? count - 1 : (paletteActive.value + (event.key === 'ArrowDown' ? 1 : -1) + count) % count)
  }
}

function focusLocaleItem(index: number) {
  localeActive.value = index
  nextTick(() => document.getElementById(`${uid}-locale-${index}`)?.focus())
}
function closeLocale(returnFocus = false) {
  localeOpen.value = false
  if (returnFocus) nextTick(() => localeTrigger.value?.focus())
}
function showLocale() {
  paletteOpen.value = false
  cardStyleOpen.value = false
  downloadsRef.value?.close()
  localeOpen.value = true
  focusLocaleItem(Math.max(0, localeItems.findIndex((item) => item.id === locale.value)))
}
function pickLocale(id: Locale) {
  closeLocale(true)
  setLocale(id, { animate: true })
}
function localeKeydown(event: KeyboardEvent) {
  const count = localeItems.length
  if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); closeLocale(true) }
  else if (event.key === 'Tab') closeLocale()
  else if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) {
    event.preventDefault()
    if (!localeOpen.value) { showLocale(); return }
    focusLocaleItem(event.key === 'Home' ? 0 : event.key === 'End' ? count - 1 : (localeActive.value + (event.key === 'ArrowDown' ? 1 : -1) + count) % count)
  }
}

function cardStyleLabel(item: { zh: string; en: string }) {
  return locale.value === 'en' ? item.en : `${item.zh} · ${item.en}`
}
function focusCardStyleItem(index: number) {
  cardStyleActive.value = index
  nextTick(() => document.getElementById(`${uid}-card-style-${index}`)?.focus())
}
function closeCardStyle(returnFocus = false) {
  cardStyleOpen.value = false
  if (returnFocus) nextTick(() => cardStyleTrigger.value?.focus())
}
function showCardStyle() {
  paletteOpen.value = false
  localeOpen.value = false
  downloadsRef.value?.close()
  cardStyleOpen.value = true
  focusCardStyleItem(Math.max(0, theme.CARD_STYLES.findIndex((item) => item.id === theme.cardStyle)))
}
function pickCardStyle(id: (typeof theme.CARD_STYLES)[number]['id'], event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  closeCardStyle(true)
  theme.setCardStyle(id, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}
function cardStyleKeydown(event: KeyboardEvent) {
  const count = theme.CARD_STYLES.length
  if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); closeCardStyle(true) }
  else if (event.key === 'Tab') closeCardStyle()
  else if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) {
    event.preventDefault()
    if (!cardStyleOpen.value) { showCardStyle(); return }
    focusCardStyleItem(event.key === 'Home' ? 0 : event.key === 'End' ? count - 1 : (cardStyleActive.value + (event.key === 'ArrowDown' ? 1 : -1) + count) % count)
  }
}

function outside(event: PointerEvent) {
  const target = event.target as Node
  if (paletteOpen.value && !paletteRoot.value?.contains(target)) closePalette()
  if (localeOpen.value && !localeRoot.value?.contains(target)) closeLocale()
  if (cardStyleOpen.value && !cardStyleRoot.value?.contains(target)) closeCardStyle()
}
function toggleTone(event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  theme.toggleTone({ x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}
function onUpdatePillEnter(el: Element) {
  const target = el as HTMLElement
  const width = Math.ceil(target.getBoundingClientRect().width)
  if (width <= 0) return
  target.style.transition = 'none'
  target.style.width = '0px'
  target.style.marginLeft = 'calc(var(--wl-theme-controls-gap, 8px) * -1)'
  target.style.opacity = '0'
  target.style.transform = 'scale(0.88)'
  target.style.overflow = 'hidden'
  void target.offsetWidth
  target.style.transition = ''
  target.style.width = `${width}px`
  target.style.marginLeft = '0px'
  target.style.opacity = '1'
  target.style.transform = 'scale(1)'
}
function onUpdatePillBeforeLeave(el: Element) {
  const target = el as HTMLElement
  const width = Math.ceil(target.getBoundingClientRect().width)
  if (width <= 0) return
  target.style.transition = 'none'
  target.style.width = `${width}px`
  target.style.marginLeft = '0px'
  target.style.opacity = '1'
  target.style.transform = 'scale(1)'
  target.style.overflow = 'hidden'
  void target.offsetWidth
  target.style.transition = ''
}
function onUpdatePillLeave(el: Element) {
  const target = el as HTMLElement
  if (!target.style.width) return
  void target.offsetWidth
  target.style.width = '0px'
  target.style.marginLeft = 'calc(var(--wl-theme-controls-gap, 8px) * -1)'
  target.style.opacity = '0'
  target.style.transform = 'scale(0.88)'
}
function clearUpdatePillStyle(el: Element) {
  const target = el as HTMLElement
  target.style.transition = ''
  target.style.width = ''
  target.style.marginLeft = ''
  target.style.opacity = ''
  target.style.transform = ''
  target.style.overflow = ''
}
onMounted(() => document.addEventListener('pointerdown', outside))
onBeforeUnmount(() => document.removeEventListener('pointerdown', outside))
</script>

<template>
  <div class="wl-theme-controls">
    <button
      class="wl-cmd-trigger"
      type="button"
      :aria-label="t('打开命令面板 (Ctrl+K)', 'Open command palette (Ctrl+K)')"
      :data-wl-tooltip="t('命令面板 · Ctrl+K', 'Command palette · Ctrl+K')"
      @click="emit('open-command-palette')"
    >
      <WlIcon name="search" :size="15" />
      <span class="wl-cmd-trigger-label">{{ t('命令', 'Search') }}</span>
      <kbd class="wl-kbd">⌘K</kbd>
    </button>
    <Transition
      name="wl-topbar-pill"
      @enter="onUpdatePillEnter"
      @after-enter="clearUpdatePillStyle"
      @enter-cancelled="clearUpdatePillStyle"
      @before-leave="onUpdatePillBeforeLeave"
      @leave="onUpdatePillLeave"
      @after-leave="clearUpdatePillStyle"
      @leave-cancelled="clearUpdatePillStyle"
    >
      <span v-if="update.hasUpdate && update.info" class="wl-topbar-pill-wrap">
        <button
          class="wl-update-trigger"
          type="button"
          :aria-label="t(`发现新版本 v${update.info.latestVersion}，查看更新内容`, `Update available: v${update.info.latestVersion}, view changelog`)"
          :data-wl-tooltip="t(`可更新至 v${update.info.latestVersion}，点击查看更新内容`, `Update to v${update.info.latestVersion}, click to view changelog`)"
          @click="update.openDialog"
        >
          <span class="wl-update-trigger-dot" aria-hidden="true"></span>
          <WlIcon name="arrow-up" :size="15" />
          <span class="wl-update-trigger-label">{{ t('更新', 'Update') }} v{{ update.info.latestVersion }}</span>
        </button>
      </span>
    </Transition>
    <DownloadsPopover ref="downloadsRef" @opened="closePalette(); closeLocale(); closeCardStyle()" />
    <div ref="localeRoot" class="wl-locale-menu">
      <button ref="localeTrigger" class="wl-locale-trigger" type="button" aria-haspopup="menu" :aria-expanded="localeOpen"
        :aria-controls="`${uid}-locale`" :aria-label="t('切换语言', 'Switch language')" :data-wl-tooltip="t('切换语言', 'Switch language')"
        @click="localeOpen ? closeLocale() : showLocale()" @keydown="localeKeydown">
        <WlIcon name="globe" :size="17" />
      </button>
      <Transition name="wl-popover">
        <div v-if="localeOpen" :id="`${uid}-locale`" class="wl-locale-popover wl-glass-strong" role="menu" :aria-label="t('界面语言', 'Language')" @keydown="localeKeydown">
          <div class="wl-palette-menu-header">{{ t('界面语言', 'Language') }}</div>
          <button v-for="(item, index) in localeItems" :id="`${uid}-locale-${index}`" :key="item.id" type="button"
            class="wl-palette-menu-item" :class="{ active: locale === item.id }" role="menuitemradio"
            :aria-checked="locale === item.id" :tabindex="index === localeActive ? 0 : -1" @focus="localeActive = index" @click="pickLocale(item.id)">
            <span class="wl-locale-item-badge" aria-hidden="true">{{ item.code }}</span>
            <span class="wl-palette-item-name">{{ item.label }}</span>
            <WlIcon v-if="locale === item.id" name="check" :size="15" />
          </button>
        </div>
      </Transition>
    </div>
    <button class="wl-tone-toggle" type="button" :aria-label="theme.tone === 'dark' ? t('切换为日间模式', 'Switch to light mode') : t('切换为夜间模式', 'Switch to dark mode')"
      :aria-pressed="theme.tone === 'dark'" @click="toggleTone">
      <span class="icon-sun" aria-hidden="true"><WlIcon name="sun" :size="18" /></span>
      <span class="icon-moon" aria-hidden="true"><WlIcon name="moon" :size="18" /></span>
    </button>
    <div ref="cardStyleRoot" class="wl-palette-menu">
      <button ref="cardStyleTrigger" class="wl-locale-trigger" type="button" aria-haspopup="menu" :aria-expanded="cardStyleOpen"
        :aria-controls="`${uid}-card-style`" :aria-label="t('切换卡片材质', 'Choose card style')" :data-wl-tooltip="t('卡片材质', 'Card style')"
        @click="cardStyleOpen ? closeCardStyle() : showCardStyle()" @keydown="cardStyleKeydown">
        <WlIcon name="layers" :size="17" />
      </button>
      <Transition name="wl-popover">
        <div v-if="cardStyleOpen" :id="`${uid}-card-style`" class="wl-palette-popover wl-glass-strong" role="menu" :aria-label="t('卡片材质', 'Card style')" @keydown="cardStyleKeydown">
          <div class="wl-palette-menu-header">{{ t('卡片材质', 'Card style') }}</div>
          <button v-for="(item, index) in theme.CARD_STYLES" :id="`${uid}-card-style-${index}`" :key="item.id" type="button"
            class="wl-palette-menu-item" :class="{ active: theme.cardStyle === item.id }" role="menuitemradio"
            :aria-checked="theme.cardStyle === item.id" :tabindex="index === cardStyleActive ? 0 : -1" @focus="cardStyleActive = index" @click="pickCardStyle(item.id, $event)">
            <span class="wl-palette-item-name">{{ cardStyleLabel(item) }}</span>
            <WlIcon v-if="theme.cardStyle === item.id" name="check" :size="15" />
          </button>
        </div>
      </Transition>
    </div>
    <div ref="paletteRoot" class="wl-palette-menu">
      <button ref="paletteTrigger" class="wl-palette-trigger" type="button" aria-haspopup="menu" :aria-expanded="paletteOpen"
        :aria-controls="`${uid}-palette`" :aria-label="t('选择主题配色', 'Choose color theme')" @click="paletteOpen ? closePalette() : showPalette()" @keydown="paletteKeydown">
        <span class="wl-palette-dots" aria-hidden="true">
          <span :style="{ background: theme.scheme.primary }"></span>
          <span :style="{ background: theme.scheme.tertiary }"></span>
          <span :style="{ background: theme.scheme.secondary }"></span>
        </span>
        <span class="wl-palette-trigger-label">{{ t('配色', 'Palette') }}</span><WlIcon class="wl-palette-chevron" name="chevron" :size="14" />
      </button>
      <Transition name="wl-popover">
        <div v-if="paletteOpen" :id="`${uid}-palette`" class="wl-palette-popover wl-glass-strong" role="menu" :aria-label="t('主题配色', 'Color theme')" @keydown="paletteKeydown">
          <div class="wl-palette-menu-header">{{ t('主题配色', 'Color theme') }}</div>
          <button v-for="(item, index) in items" :id="`${uid}-palette-${index}`" :key="item.id" type="button"
            class="wl-palette-menu-item" :class="{ active: theme.palette === item.id }" role="menuitemradio"
            :aria-checked="theme.palette === item.id" :tabindex="index === paletteActive ? 0 : -1" @focus="paletteActive = index" @click="pickPalette(item.id, $event)">
            <span class="wl-palette-item-swatch" aria-hidden="true"><i :style="{ background: schemeFor(item.id, theme.tone === 'dark', theme.customSeeds).primary }"></i></span>
            <span class="wl-palette-item-name">{{ paletteLabel(item) }}</span>
            <WlIcon v-if="theme.palette === item.id" name="check" :size="15" />
          </button>
        </div>
      </Transition>
    </div>
  </div>
</template>
