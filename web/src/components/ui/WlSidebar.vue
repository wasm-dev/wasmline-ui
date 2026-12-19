<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import WlButton from './WlButton.vue'
import WlIcon from './WlIcon.vue'

export interface SidebarItem {
  to: string
  label: string
  icon: string
}

export interface SidebarGroup {
  id: string
  label: string
  items: SidebarItem[]
}

const props = defineProps<{
  groups: SidebarGroup[]
  collapsed: boolean
  mobileOpen: boolean
}>()

const emit = defineEmits<{
  (event: 'toggle-collapse'): void
  (event: 'close-mobile'): void
}>()

const route = useRoute()
const navRef = ref<HTMLElement | null>(null)
const indicatorTop = ref(0)
const indicatorHeight = ref(40)
const indicatorVisible = ref(false)

function isItemActive(to: string): boolean {
  const activeNav = typeof route.meta.activeNav === 'string' ? route.meta.activeNav : ''
  if (activeNav) return activeNav === to
  if (to === '/') return route.path === '/'
  return route.path === to || route.path.startsWith(`${to}/`)
}

function updateIndicator() {
  const nav = navRef.value
  if (!nav) return
  const activeEl = nav.querySelector<HTMLElement>('.wl-sidebar-item.is-active')
  if (!activeEl) {
    indicatorVisible.value = false
    return
  }
  const navRect = nav.getBoundingClientRect()
  const itemRect = activeEl.getBoundingClientRect()
  indicatorTop.value = itemRect.top - navRect.top + nav.scrollTop
  indicatorHeight.value = itemRect.height
  indicatorVisible.value = true
}

watch(
  () => [route.fullPath, props.collapsed, props.mobileOpen],
  async () => {
    await nextTick()
    updateIndicator()
    window.setTimeout(updateIndicator, 250)
  },
  { immediate: true },
)

watch(
  () => route.fullPath,
  () => {
    if (props.mobileOpen) emit('close-mobile')
  },
)

onMounted(() => {
  updateIndicator()
  window.addEventListener('resize', updateIndicator)
})

onBeforeUnmount(() => {
  window.removeEventListener('resize', updateIndicator)
})
</script>

<template>
  <Transition name="wl-fade">
    <div
      v-if="mobileOpen"
      class="wl-sidebar-backdrop"
      aria-hidden="true"
      @click="emit('close-mobile')"
    ></div>
  </Transition>

  <aside
    id="wl-sidebar-nav"
    class="wl-sidebar"
    :class="{ 'is-collapsed': collapsed, 'is-drawer-open': mobileOpen }"
    aria-label="主侧边栏"
  >
    <div class="wl-sidebar-header">
      <RouterLink to="/" class="wl-brand" :title="collapsed ? 'wasmline-ui' : undefined">
        <span class="wl-brand-mark" aria-hidden="true">W</span>
        <span class="wl-brand-text">
          <span class="wl-brand-title">wasmline-ui</span>
          <span class="wl-brand-sub">AOT · Matrix · Analysis</span>
        </span>
      </RouterLink>
      <WlButton
        class="wl-sidebar-mobile-close"
        variant="icon"
        size="sm"
        icon="close"
        aria-label="关闭导航菜单"
        @click="emit('close-mobile')"
      />
    </div>

    <nav ref="navRef" class="wl-sidebar-nav" aria-label="主导航">
      <div
        class="wl-sidebar-indicator"
        :class="{ 'is-visible': indicatorVisible }"
        :style="{
          transform: `translateY(${indicatorTop}px)`,
          height: `${indicatorHeight}px`,
        }"
        aria-hidden="true"
      ></div>

      <div v-for="group in groups" :key="group.id" class="wl-sidebar-group">
        <div class="wl-sidebar-group-header">
          <span class="wl-sidebar-group-label">{{ group.label }}</span>
          <span class="wl-sidebar-group-divider" aria-hidden="true"></span>
        </div>
        <RouterLink
          v-for="item in group.items"
          :key="item.to"
          :to="item.to"
          class="wl-sidebar-item"
          :class="{ 'is-active': isItemActive(item.to) }"
          :aria-current="isItemActive(item.to) ? 'page' : undefined"
          :title="collapsed ? item.label : undefined"
        >
          <span class="wl-sidebar-item-icon" aria-hidden="true">
            <WlIcon :name="item.icon" :size="18" />
          </span>
          <span class="wl-sidebar-item-label">{{ item.label }}</span>
          <span class="wl-sidebar-tooltip" role="tooltip">{{ item.label }}</span>
        </RouterLink>
      </div>
    </nav>

    <div class="wl-sidebar-footer">
      <button
        class="wl-sidebar-toggle"
        type="button"
        :aria-expanded="!collapsed"
        :aria-label="collapsed ? '展开侧边栏' : '收起侧边栏'"
        :title="collapsed ? '展开侧边栏' : '收起侧边栏'"
        @click="emit('toggle-collapse')"
      >
        <span class="wl-sidebar-toggle-icon" aria-hidden="true">
          <WlIcon name="chevron-left" :size="16" />
        </span>
        <span class="wl-sidebar-toggle-label">收起导航</span>
      </button>
    </div>
  </aside>
</template>
