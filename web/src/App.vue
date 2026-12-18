<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { RouterLink, RouterView } from 'vue-router'
import WlIcon from './components/WlIcon.vue'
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
            <span class="wl-palette-chevron"><WlIcon name="chevron" :size="15" /></span>
          </button>
          <Transition name="wl-popover">
            <div v-if="paletteOpen" class="wl-palette-popover wl-glass-strong" role="menu">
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
                <WlIcon v-if="theme.palette === item.id" name="check" :size="15" :stroke-width="2.6" />
              </button>
            </div>
          </Transition>
        </div>
        <button class="wl-tone-toggle" type="button" aria-label="切换昼夜外观" :aria-pressed="theme.tone === 'dark'" @click="toggleTone">
          <span class="icon-sun"><WlIcon name="sun" :size="18" /></span>
          <span class="icon-moon"><WlIcon name="moon" :size="18" /></span>
        </button>
      </div>
    </div>
  </header>
  <main class="wl-page">
    <RouterView v-slot="{ Component, route }">
      <Transition name="wl-page" mode="out-in">
        <div :key="route.path" class="wl-route-page">
          <component :is="Component" />
        </div>
      </Transition>
    </RouterView>
  </main>
  <div class="wl-toast" :class="{ show: toast.visible }" role="status" aria-live="polite">
    <span>{{ toast.message }}</span>
    <button class="wl-toast-close" type="button" @click="toast.hide()">关闭</button>
  </div>
</template>
