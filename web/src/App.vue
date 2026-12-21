<script setup lang="ts">
import { computed, watch, watchEffect } from 'vue'
import { RouterLink, RouterView, useRoute } from 'vue-router'
import { WlConfirmDialog, WlIcon, WlSidebar, WlToast } from './components/ui'
import ThemeControls from './components/ThemeControls.vue'
import { groupLabels, navigationGroups, type PageGroupId } from './app/navigation'
import { useNavigationStore } from './stores/navigation'
import { t } from './i18n'

const route = useRoute()
const navigation = useNavigationStore()
const groups = computed(() => navigationGroups())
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
watch(() => route.path, navigation.closeMobile)
</script>

<template>
  <div class="wl-app-shell" :class="{ 'is-collapsed': navigation.collapsed }">
    <a class="wl-skip-link" href="#wl-main-content">{{ t('跳转到页面内容', 'Skip to main content') }}</a>
    <WlSidebar id="wl-sidebar-nav" :groups="groups" :collapsed="navigation.collapsed" :mobile-open="navigation.mobileOpen"
      @toggle-collapse="navigation.toggleCollapse" @close-mobile="navigation.closeMobile" />
    <div class="wl-shell-main" :inert="navigation.mobileOpen || undefined">
      <header class="wl-topbar">
        <div class="wl-topbar-inner">
          <div class="wl-topbar-left">
            <button class="wl-mobile-menu-btn" type="button" aria-controls="wl-sidebar-nav" :aria-expanded="navigation.mobileOpen"
              :aria-label="t('打开导航菜单', 'Open navigation menu')" @click="openMobile"><WlIcon name="menu" :size="18" /></button>
            <nav class="wl-breadcrumb" :aria-label="t('当前位置', 'Breadcrumb')">
              <span class="wl-breadcrumb-icon" aria-hidden="true"><WlIcon :name="breadcrumb.icon" :size="16" /></span>
              <template v-if="breadcrumb.parentTitle && breadcrumb.parentPath">
                <RouterLink :to="breadcrumb.parentPath" class="wl-breadcrumb-parent">{{ breadcrumb.parentTitle }}</RouterLink>
                <span class="wl-breadcrumb-sep" aria-hidden="true">/</span>
              </template>
              <template v-else-if="breadcrumb.group">
                <span class="wl-breadcrumb-group">{{ breadcrumb.group }}</span><span class="wl-breadcrumb-sep" aria-hidden="true">/</span>
              </template>
              <span class="wl-breadcrumb-current">{{ breadcrumb.title }}</span>
            </nav>
          </div>
          <ThemeControls />
        </div>
      </header>
      <main id="wl-main-content" class="wl-page" tabindex="-1">
        <RouterView v-slot="{ Component, route: activeRoute }">
          <Transition name="wl-page" mode="out-in">
            <div :key="activeRoute.path" class="wl-route-page"><component :is="Component" /></div>
          </Transition>
        </RouterView>
      </main>
    </div>
    <WlToast /><WlConfirmDialog />
  </div>
</template>
