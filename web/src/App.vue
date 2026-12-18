<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { RouterLink, RouterView } from 'vue-router'
import { useThemeStore, PRESETS, schemeFor } from './stores/theme'
import { useToastStore } from './stores/toast'

const theme = useThemeStore()
const toast = useToastStore()
const paletteOpen = ref(false)
const paletteMenuRef = ref<HTMLElement | null>(null)

const paletteItems = computed(() => [
  ...PRESETS,
  { id: 'custom', zh: '自定义', en: 'Custom', seeds: [0x006a6b, 0x4b6462, 0x795a30] },
])

function toggleMenu() {
  paletteOpen.value = !paletteOpen.value
}

function pickPalette(id: string, event: MouseEvent) {
  paletteOpen.value = false
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  theme.setAppearance(id, theme.tone, { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}

function toggleTone(event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  theme.toggleTone({ x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
}

function onPointerDown(event: PointerEvent) {
  if (paletteOpen.value && paletteMenuRef.value && !paletteMenuRef.value.contains(event.target as Node)) {
    paletteOpen.value = false
  }
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') paletteOpen.value = false
}

onMounted(() => {
  document.addEventListener('pointerdown', onPointerDown)
  document.addEventListener('keydown', onKeydown)
})
onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', onPointerDown)
  document.removeEventListener('keydown', onKeydown)
})

const navItems = [
  { to: '/', label: '总览' },
  { to: '/builds', label: '构建' },
  { to: '/artifacts', label: '产物' },
  { to: '/matrix', label: '矩阵' },
  { to: '/wlm', label: 'wlm' },
  { to: '/wasm', label: 'Wasm' },
  { to: '/compilers', label: '编译器' },
  { to: '/github', label: 'GitHub' },
  { to: '/settings', label: '设置' },
]
</script>

<template>
  <header class="wl-topbar">
    <div class="wl-topbar-inner">
      <RouterLink to="/" class="wl-brand">
        <span class="wl-brand-mark" aria-hidden="true">W</span>
        <span>
          <span class="wl-brand-title">wasmline-ui</span><br />
          <span class="wl-brand-sub">AOT · Matrix · Manifest · Analysis</span>
        </span>
      </RouterLink>
      <nav class="wl-nav-links" aria-label="主导航">
        <RouterLink v-for="item in navItems" :key="item.to" :to="item.to">{{ item.label }}</RouterLink>
      </nav>
      <div class="wl-theme-controls">
        <div ref="paletteMenuRef" class="wl-palette-menu">
          <button class="wl-palette-trigger" type="button" aria-haspopup="menu" :aria-expanded="paletteOpen" @click="toggleMenu">
            <span class="wl-palette-dots">
              <span :style="{ background: theme.scheme.primary }"></span>
              <span :style="{ background: theme.scheme.tertiary }"></span>
              <span :style="{ background: theme.scheme.secondary }"></span>
            </span>
            <span>配色</span>
            <svg class="wl-icon wl-palette-chevron" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
          </button>
          <div v-if="paletteOpen" class="wl-palette-popover wl-glass-strong wl-menu-in" role="menu">
            <div class="wl-palette-menu-header">Theme Palette · 主题配色</div>
            <button
              v-for="(item, index) in paletteItems"
              :key="item.id"
              class="wl-palette-menu-item wl-list-in"
              :class="{ active: theme.palette === item.id }"
              :style="{ '--list-index': index }"
              type="button"
              role="menuitemradio"
              :aria-checked="theme.palette === item.id"
              @click="pickPalette(item.id, $event)"
            >
              <span class="wl-palette-item-swatch"><i :style="{ background: schemeFor(item.id, theme.tone === 'dark').primary }"></i></span>
              <span class="wl-palette-item-name">{{ item.zh }} · {{ item.en }}</span>
              <span v-if="theme.palette === item.id">✓</span>
            </button>
          </div>
        </div>
        <button class="wl-tone-toggle" type="button" aria-label="切换昼夜外观" :aria-pressed="theme.tone === 'dark'" @click="toggleTone">
          <svg class="wl-icon icon-sun" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4" /><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" /></svg>
          <svg class="wl-icon icon-moon" viewBox="0 0 24 24" aria-hidden="true"><path d="M20 15.5A8.5 8.5 0 0 1 8.5 4 8.5 8.5 0 1 0 20 15.5z" /></svg>
        </button>
      </div>
    </div>
  </header>
  <main class="wl-page">
    <RouterView />
  </main>
  <div class="wl-toast" :class="{ show: toast.visible }" role="status" aria-live="polite">
    <span>{{ toast.message }}</span>
    <button class="wl-toast-close" type="button" @click="toast.hide()">关闭</button>
  </div>
</template>
