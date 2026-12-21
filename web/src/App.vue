<script setup lang="ts">
import { computed, watch } from 'vue'
import { RouterLink, RouterView, useRoute } from 'vue-router'
import { WlConfirmDialog, WlIcon, WlSidebar, WlToast } from './components/ui'
import ThemeControls from './components/ThemeControls.vue'
import { navigationGroups } from './app/navigation'
import { useNavigationStore } from './stores/navigation'

const route = useRoute()
const navigation = useNavigationStore()
const breadcrumb = computed(() => ({
  group: typeof route.meta.group === 'string' ? route.meta.group : '',
  parentTitle: typeof route.meta.parentTitle === 'string' ? route.meta.parentTitle : '',
  parentPath: typeof route.meta.parentPath === 'string' ? route.meta.parentPath : '',
  title: typeof route.meta.title === 'string' ? route.meta.title : 'wasmline-ui',
}))
function openMobile(event: MouseEvent) {
  (event.currentTarget as HTMLButtonElement).focus()
  navigation.mobileOpen = true
}
watch(() => route.path, navigation.closeMobile)
</script>

<template>
  <div class="wl-app-shell" :class="{ 'is-collapsed': navigation.collapsed }">
    <a class="wl-skip-link" href="#wl-main-content">跳转到页面内容</a>
    <WlSidebar id="wl-sidebar-nav" :groups="navigationGroups" :collapsed="navigation.collapsed" :mobile-open="navigation.mobileOpen"
      @toggle-collapse="navigation.toggleCollapse" @close-mobile="navigation.closeMobile" />
    <div class="wl-shell-main" :inert="navigation.mobileOpen || undefined">
      <header class="wl-topbar">
        <div class="wl-topbar-inner">
          <div class="wl-topbar-left">
            <button class="wl-mobile-menu-btn" type="button" aria-controls="wl-sidebar-nav" :aria-expanded="navigation.mobileOpen"
              aria-label="打开导航菜单" @click="openMobile"><WlIcon name="menu" :size="18" /></button>
            <nav class="wl-breadcrumb" aria-label="当前位置">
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
