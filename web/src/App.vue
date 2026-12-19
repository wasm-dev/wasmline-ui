<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { RouterLink, RouterView, useRoute } from 'vue-router'
import {
  WlConfirmDialog,
  WlIcon,
  WlSidebar,
  WlToast,
  type SidebarGroup,
} from './components/ui'
import { PRESETS, schemeFor, useThemeStore } from './stores/theme'

const SIDEBAR_KEY = 'wl-sidebar-collapsed'

const route = useRoute()
const theme = useThemeStore()

const sidebarCollapsed = ref(false)
try {
  sidebarCollapsed.value = localStorage.getItem(SIDEBAR_KEY) === '1'
} catch (_) {}

const mobileNavOpen = ref(false)
const mobileTriggerRef = ref<HTMLButtonElement | null>(null)

const paletteOpen = ref(false)
const paletteMenuRef = ref<HTMLElement | null>(null)
const paletteTriggerRef = ref<HTMLButtonElement | null>(null)
const paletteFocusIndex = ref(-1)

const navGroups: SidebarGroup[] = [
  {
    id: 'build',
    label: '构建',
    items: [
      { to: '/', label: '总览', icon: 'overview' },
      { to: '/builds', label: '构建中心', icon: 'build' },
      { to: '/artifacts', label: '产物仓库', icon: 'package' },
    ],
  },
  {
    id: 'analyze',
    label: '分析',
    items: [
      { to: '/matrix', label: '兼容矩阵', icon: 'matrix' },
      { to: '/wlm', label: 'wlm 检查器', icon: 'manifest' },
      { to: '/wasm', label: 'Wasm 分析', icon: 'wasm' },
      { to: '/compilers', label: '编译器管理', icon: 'terminal' },
      { to: '/github', label: 'GitHub 解析', icon: 'github' },
    ],
  },
  {
    id: 'system',
    label: '系统',
    items: [
      { to: '/settings', label: '设置', icon: 'settings' },
    ],
  },
]

const paletteItems = computed(() => [
  ...PRESETS,
  { id: 'custom', zh: '自定义', en: 'Custom', seeds: [0x006a6b, 0x4b6462, 0x795a30] },
])

const breadcrumb = computed(() => ({
  group: typeof route.meta.group === 'string' ? route.meta.group : '',
  parentTitle: typeof route.meta.parentTitle === 'string' ? route.meta.parentTitle : '',
  parentPath: typeof route.meta.parentPath === 'string' ? route.meta.parentPath : '',
  title: typeof route.meta.title === 'string' ? route.meta.title : 'wasmline-ui',
}))

function toggleSidebarCollapse() {
  sidebarCollapsed.value = !sidebarCollapsed.value
  try {
    localStorage.setItem(SIDEBAR_KEY, sidebarCollapsed.value ? '1' : '0')
  } catch (_) {}
}

function toggleMobileNav() {
  mobileNavOpen.value = !mobileNavOpen.value
}

function closeMobileNav(returnFocus = false) {
  if (!mobileNavOpen.value) return
  mobileNavOpen.value = false
  if (returnFocus) {
    nextTick(() => mobileTriggerRef.value?.focus())
  }
}

function openPaletteMenu() {
  paletteOpen.value = true
  const idx = paletteItems.value.findIndex((item) => item.id === theme.palette)
  paletteFocusIndex.value = idx >= 0 ? idx : 0
}

function closePaletteMenu(returnFocus = false) {
  if (!paletteOpen.value) return
  paletteOpen.value = false
  paletteFocusIndex.value = -1
  if (returnFocus) {
    nextTick(() => paletteTriggerRef.value?.focus())
  }
}

function togglePaletteMenu() {
  if (paletteOpen.value) closePaletteMenu(false)
  else openPaletteMenu()
}

function pickPalette(id: string, event?: MouseEvent) {
  closePaletteMenu(true)
  const target = (event?.currentTarget as HTMLElement | null) || paletteTriggerRef.value
  if (target) {
    const rect = target.getBoundingClientRect()
    theme.setAppearance(id, theme.tone, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
  } else {
    theme.setAppearance(id, theme.tone)
  }
}

function onPaletteTriggerKeydown(event: KeyboardEvent) {
  const len = paletteItems.value.length
  if (event.key === 'Escape') {
    if (paletteOpen.value) {
      event.preventDefault()
      closePaletteMenu(true)
    }
    return
  }
  if (event.key === 'ArrowDown') {
    event.preventDefault()
    if (!paletteOpen.value) openPaletteMenu()
    else paletteFocusIndex.value = (paletteFocusIndex.value + 1) % len
    return
  }
  if (event.key === 'ArrowUp') {
    event.preventDefault()
    if (!paletteOpen.value) openPaletteMenu()
    else paletteFocusIndex.value = (paletteFocusIndex.value - 1 + len) % len
    return
  }
  if (event.key === 'Enter' || event.key === ' ') {
    event.preventDefault()
    if (!paletteOpen.value) {
      openPaletteMenu()
    } else if (paletteFocusIndex.value >= 0 && paletteItems.value[paletteFocusIndex.value]) {
      pickPalette(paletteItems.value[paletteFocusIndex.value].id)
    }
  }
}

function toggleTone(event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  theme.toggleTone({ x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}

function onPointerDown(event: PointerEvent) {
  if (paletteOpen.value && paletteMenuRef.value && !paletteMenuRef.value.contains(event.target as Node)) {
    closePaletteMenu(false)
  }
}

function onDocumentKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') {
    if (paletteOpen.value) closePaletteMenu(true)
    else if (mobileNavOpen.value) closeMobileNav(true)
  }
}

onMounted(() => {
  document.addEventListener('pointerdown', onPointerDown)
  document.addEventListener('keydown', onDocumentKeydown)
})

onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', onPointerDown)
  document.removeEventListener('keydown', onDocumentKeydown)
})
</script>

<template>
  <div class="wl-app-shell" :class="{ 'is-collapsed': sidebarCollapsed }">
    <WlSidebar
      :groups="navGroups"
      :collapsed="sidebarCollapsed"
      :mobile-open="mobileNavOpen"
      @toggle-collapse="toggleSidebarCollapse"
      @close-mobile="closeMobileNav(false)"
    />

    <div class="wl-shell-main">
      <header class="wl-topbar">
        <div class="wl-topbar-inner">
          <div class="wl-topbar-left">
            <button
              ref="mobileTriggerRef"
              class="wl-mobile-menu-btn"
              type="button"
              aria-controls="wl-sidebar-nav"
              :aria-expanded="mobileNavOpen"
              aria-label="打开导航菜单"
              @click="toggleMobileNav"
            >
              <WlIcon name="menu" :size="18" />
            </button>

            <nav class="wl-breadcrumb" aria-label="当前位置">
              <template v-if="breadcrumb.parentTitle && breadcrumb.parentPath">
                <RouterLink :to="breadcrumb.parentPath" class="wl-breadcrumb-parent">
                  {{ breadcrumb.parentTitle }}
                </RouterLink>
                <span class="wl-breadcrumb-sep" aria-hidden="true">/</span>
              </template>
              <template v-else-if="breadcrumb.group">
                <span class="wl-breadcrumb-group">{{ breadcrumb.group }}</span>
                <span class="wl-breadcrumb-sep" aria-hidden="true">/</span>
              </template>
              <span class="wl-breadcrumb-current">{{ breadcrumb.title }}</span>
            </nav>
          </div>

          <div class="wl-theme-controls">
            <div ref="paletteMenuRef" class="wl-palette-menu">
              <button
                ref="paletteTriggerRef"
                class="wl-palette-trigger"
                type="button"
                aria-haspopup="menu"
                :aria-expanded="paletteOpen"
                aria-label="选择主题配色"
                @click="togglePaletteMenu"
                @keydown="onPaletteTriggerKeydown"
              >
                <span class="wl-palette-dots" aria-hidden="true">
                  <span :style="{ background: theme.scheme.primary }"></span>
                  <span :style="{ background: theme.scheme.tertiary }"></span>
                  <span :style="{ background: theme.scheme.secondary }"></span>
                </span>
                <span>配色</span>
                <span class="wl-palette-chevron" aria-hidden="true">
                  <WlIcon name="chevron" :size="14" />
                </span>
              </button>

              <Transition name="wl-popover">
                <div v-if="paletteOpen" class="wl-palette-popover wl-glass-strong" role="menu" aria-label="主题配色">
                  <div class="wl-palette-menu-header">主题配色 · Theme Palette</div>
                  <button
                    v-for="(item, index) in paletteItems"
                    :key="item.id"
                    class="wl-palette-menu-item wl-list-in"
                    :class="{
                      active: theme.palette === item.id,
                      'is-focused': index === paletteFocusIndex,
                    }"
                    :style="{ '--list-index': index }"
                    type="button"
                    role="menuitemradio"
                    :aria-checked="theme.palette === item.id"
                    @mouseenter="paletteFocusIndex = index"
                    @click="pickPalette(item.id, $event)"
                  >
                    <span class="wl-palette-item-swatch" aria-hidden="true">
                      <i :style="{ background: schemeFor(item.id, theme.tone === 'dark').primary }"></i>
                    </span>
                    <span class="wl-palette-item-name">{{ item.zh }} · {{ item.en }}</span>
                    <WlIcon v-if="theme.palette === item.id" name="check" :size="15" :stroke-width="2.6" />
                  </button>
                </div>
              </Transition>
            </div>

            <button
              class="wl-tone-toggle"
              type="button"
              :aria-label="theme.tone === 'dark' ? '切换为日间模式' : '切换为夜间模式'"
              :aria-pressed="theme.tone === 'dark'"
              @click="toggleTone"
            >
              <span class="icon-sun" aria-hidden="true"><WlIcon name="sun" :size="18" /></span>
              <span class="icon-moon" aria-hidden="true"><WlIcon name="moon" :size="18" /></span>
            </button>
          </div>
        </div>
      </header>

      <main class="wl-page">
        <RouterView v-slot="{ Component, route: activeRoute }">
          <Transition name="wl-page" mode="out-in">
            <div :key="activeRoute.fullPath" class="wl-route-page">
              <component :is="Component" />
            </div>
          </Transition>
        </RouterView>
      </main>
    </div>

    <WlToast />
    <WlConfirmDialog />
  </div>
</template>
