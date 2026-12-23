<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch, watchEffect } from 'vue'
import { RouterLink, RouterView, useRoute } from 'vue-router'
import { WlCommandPalette, WlConfirmDialog, WlIcon, WlSidebar, WlTextTransition, WlToast } from './components/ui'
import AboutDialog from './components/AboutDialog.vue'
import GlobalDropOverlay from './components/GlobalDropOverlay.vue'
import ThemeControls from './components/ThemeControls.vue'
import UpdateDialog from './components/UpdateDialog.vue'
import WlTooltipLayer from './components/WlTooltipLayer.vue'
import { groupLabels, navigationGroups, type PageGroupId } from './app/navigation'
import { useMotionStore } from './stores/motion'
import { useNavigationStore } from './stores/navigation'
import { useUpdateStore } from './stores/update'
import { t } from './i18n'

const route = useRoute()
const navigation = useNavigationStore()
const update = useUpdateStore()
useMotionStore()

const groups = computed(() => navigationGroups())
const showBottomFade = ref(false)
const commandPaletteOpen = ref(false)
let scrollRaf = 0

function syncScrollEdges() {
  if (typeof window === 'undefined' || typeof document === 'undefined') return
  const doc = document.documentElement
  const remaining = doc.scrollHeight - (window.scrollY + window.innerHeight)
  showBottomFade.value = remaining > 10
}

function scheduleScrollEdgeCheck() {
  if (scrollRaf) return
  scrollRaf = window.requestAnimationFrame(() => {
    scrollRaf = 0
    syncScrollEdges()
  })
}

function metaText(value: unknown): string {
  if (typeof value === 'function') return String((value as () => string)())
  return typeof value === 'string' ? value : ''
}
const breadcrumb = computed(() => {
  const meta = route.meta
  const groupId = typeof meta.groupId === 'string' ? meta.groupId : ''
  return {
    icon: typeof meta.icon === 'string' ? meta.icon : 'overview',
    group: groupId ? groupLabels[groupId as PageGroupId]?.() ?? metaText(meta.group) : metaText(meta.group),
    parentTitle: metaText(meta.parentTitle),
    parentPath: typeof meta.parentPath === 'string' ? meta.parentPath : '',
    title: metaText(meta.title) || 'wasmline-ui',
  }
})
watchEffect(() => {
  document.title = breadcrumb.value.title ? `${breadcrumb.value.title} · wasmline-ui` : 'wasmline-ui'
})
function openMobile(event: MouseEvent) {
  (event.currentTarget as HTMLButtonElement).focus()
  navigation.mobileOpen = true
}
watch(() => route.path, () => {
  navigation.closeMobile()
  void nextTick(() => window.setTimeout(syncScrollEdges, 80))
})

let resizeObserver: ResizeObserver | undefined
onMounted(() => {
  void update.init()
  syncScrollEdges()
  window.addEventListener('scroll', scheduleScrollEdgeCheck, { passive: true })
  window.addEventListener('resize', scheduleScrollEdgeCheck, { passive: true })
  if (typeof ResizeObserver !== 'undefined' && document.body) {
    resizeObserver = new ResizeObserver(scheduleScrollEdgeCheck)
    resizeObserver.observe(document.body)
  }
})

onBeforeUnmount(() => {
  if (scrollRaf) window.cancelAnimationFrame(scrollRaf)
  window.removeEventListener('scroll', scheduleScrollEdgeCheck)
  window.removeEventListener('resize', scheduleScrollEdgeCheck)
  resizeObserver?.disconnect()
})
</script>

<template>
  <div class="wl-app-shell" :class="{ 'is-collapsed': navigation.collapsed }">
    <a class="wl-skip-link" href="#wl-main-content">{{ t('跳转到页面内容', 'Skip to main content') }}</a>
    <WlSidebar id="wl-sidebar-nav" :groups="groups" :collapsed="navigation.collapsed" :mobile-open="navigation.mobileOpen"
      :version="update.appVersion" @toggle-collapse="navigation.toggleCollapse" @close-mobile="navigation.closeMobile" />
    <div class="wl-shell-main" :inert="navigation.mobileOpen || undefined">
      <div class="wl-scroll-fade-top" aria-hidden="true"></div>
      <header class="wl-topbar">
        <div class="wl-topbar-inner">
          <div class="wl-topbar-left">
            <button class="wl-mobile-menu-btn" type="button" aria-controls="wl-sidebar-nav" :aria-expanded="navigation.mobileOpen"
              :aria-label="t('打开导航菜单', 'Open navigation menu')" @click="openMobile"><WlIcon name="menu" :size="18" /></button>
            <nav class="wl-breadcrumb" :aria-label="t('当前位置', 'Breadcrumb')">
              <span class="wl-breadcrumb-icon" aria-hidden="true">
                <Transition name="wl-icon-swap" mode="out-in">
                  <WlIcon :key="breadcrumb.icon" :name="breadcrumb.icon" :size="16" />
                </Transition>
              </span>
              <template v-if="breadcrumb.parentTitle && breadcrumb.parentPath">
                <RouterLink :to="breadcrumb.parentPath" class="wl-breadcrumb-parent"><WlTextTransition :text="breadcrumb.parentTitle" /></RouterLink>
                <span class="wl-breadcrumb-sep" aria-hidden="true">/</span>
              </template>
              <template v-else-if="breadcrumb.group">
                <span class="wl-breadcrumb-group"><WlTextTransition :text="breadcrumb.group" /></span><span class="wl-breadcrumb-sep" aria-hidden="true">/</span>
              </template>
              <span class="wl-breadcrumb-current"><WlTextTransition :text="breadcrumb.title" /></span>
            </nav>
          </div>
          <ThemeControls @open-command-palette="commandPaletteOpen = true" />
        </div>
      </header>
      <main id="wl-main-content" class="wl-page" tabindex="-1">
        <RouterView v-slot="{ Component, route: activeRoute }">
          <Transition name="wl-page" mode="out-in" @after-enter="syncScrollEdges">
            <div :key="activeRoute.path" class="wl-route-page"><component :is="Component" /></div>
          </Transition>
        </RouterView>
      </main>
      <div class="wl-scroll-fade-bottom" :class="{ 'is-visible': showBottomFade }" aria-hidden="true"></div>
    </div>
    <WlCommandPalette v-model="commandPaletteOpen" />
    <GlobalDropOverlay />
    <WlToast /><WlConfirmDialog /><UpdateDialog /><AboutDialog /><WlTooltipLayer />
  </div>
</template>
