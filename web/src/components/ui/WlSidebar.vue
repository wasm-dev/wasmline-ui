<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import WlButton from './WlButton.vue'
import WlIcon from './WlIcon.vue'
import { useMediaQuery } from '../../composables/useMediaQuery'
import { useModalFocus } from '../../composables/useModalFocus'
import { useSelectionIndicator } from '../../composables/useSelectionIndicator'
import { useAboutStore } from '../../stores/about'
import { t } from '../../i18n'

export interface SidebarItem { to: string; label: string; icon: string }
export interface SidebarGroup { id: string; label: string; items: SidebarItem[] }
const props = defineProps<{ groups: SidebarGroup[]; collapsed: boolean; mobileOpen: boolean; id?: string; version?: string }>()
const emit = defineEmits<{ (event: 'toggle-collapse'): void; (event: 'close-mobile'): void }>()
const route = useRoute()
const about = useAboutStore()
const uid = `wl-sidebar-${useId()}`
const sidebarId = computed(() => props.id || uid)
const displayVersion = computed(() => props.version || (typeof __APP_VERSION__ !== 'undefined' ? __APP_VERSION__ : ''))
const brandIconUrl = `${import.meta.env.BASE_URL}brand-icon.png`
const asideRef = ref<HTMLElement | null>(null)
const navRef = ref<HTMLElement | null>(null)
const hoveredTooltip = ref<{ label: string; top: number } | null>(null)
const mobile = useMediaQuery('(max-width: 900px)')
const modalOpen = computed(() => mobile.value && props.mobileOpen)
useModalFocus(modalOpen, asideRef, () => emit('close-mobile'))
const { top, height, visible } = useSelectionIndicator(navRef, '.wl-sidebar-item.is-active', () => [route.path, props.collapsed, props.mobileOpen, props.groups])
function isItemActive(to: string) {
  const active = typeof route.meta.activeNav === 'string' ? route.meta.activeNav : ''
  return active ? active === to : to === '/' ? route.path === '/' : route.path === to || route.path.startsWith(`${to}/`)
}
function showTooltip(label: string, event: MouseEvent | FocusEvent) {
  if (!props.collapsed || mobile.value || !asideRef.value) return
  const item = event.currentTarget as HTMLElement | null
  if (!item) return
  const asideRect = asideRef.value.getBoundingClientRect()
  const itemRect = item.getBoundingClientRect()
  hoveredTooltip.value = { label, top: itemRect.top - asideRect.top + itemRect.height / 2 }
}
function hideTooltip() {
  hoveredTooltip.value = null
}
watch(() => props.collapsed, (value) => { if (!value) hideTooltip() })
watch(() => route.fullPath, () => { hideTooltip(); if (props.mobileOpen) emit('close-mobile') })
watch(mobile, (value) => { hideTooltip(); if (!value && props.mobileOpen) emit('close-mobile') })
</script>

<template>
  <Transition name="wl-fade"><div v-if="modalOpen" class="wl-sidebar-backdrop" aria-hidden="true" @click="emit('close-mobile')"></div></Transition>
  <aside :id="sidebarId" ref="asideRef" class="wl-sidebar" :class="{ 'is-collapsed': collapsed, 'is-drawer-open': mobileOpen }"
    :role="modalOpen ? 'dialog' : undefined" :aria-modal="modalOpen ? true : undefined" :aria-label="t('主导航', 'Main navigation')"
    :inert="mobile && !mobileOpen || undefined" tabindex="-1">
    <div class="wl-sidebar-header">
      <RouterLink to="/" class="wl-brand" :data-wl-tooltip="collapsed ? (displayVersion ? `wasmline-ui v${displayVersion}` : 'wasmline-ui') : undefined"
        data-wl-tooltip-placement="right" data-wl-tooltip-instant="true" :aria-label="t('wasmline-ui 总览', 'wasmline-ui overview')">
        <span class="wl-brand-mark" aria-hidden="true">
          <img :src="brandIconUrl" alt="" class="wl-brand-mark-img" width="38" height="38" />
        </span>
        <span class="wl-brand-text">
          <span class="wl-brand-title-row">
            <span class="wl-brand-title">wasmline-ui</span>
            <span v-if="displayVersion" class="wl-brand-version">v{{ displayVersion }}</span>
          </span>
          <span class="wl-brand-sub">AOT · Matrix · Analysis</span>
        </span>
      </RouterLink>
      <WlButton class="wl-sidebar-mobile-close" variant="icon" size="sm" icon="close" :aria-label="t('关闭导航菜单', 'Close navigation menu')" @click="emit('close-mobile')" />
    </div>
    <nav ref="navRef" class="wl-sidebar-nav" :aria-label="t('主导航', 'Main navigation')" @scroll="hideTooltip">
      <div class="wl-sidebar-indicator" :class="{ 'is-visible': visible }" :style="{ transform: `translateY(${top}px)`, height: `${height}px` }" aria-hidden="true"></div>
      <div v-for="group in groups" :key="group.id" class="wl-sidebar-group">
        <div class="wl-sidebar-group-header"><span class="wl-sidebar-group-label">{{ group.label }}</span><span class="wl-sidebar-group-divider" aria-hidden="true"></span></div>
        <RouterLink v-for="item in group.items" :key="item.to" :to="item.to" class="wl-sidebar-item" :class="{ 'is-active': isItemActive(item.to) }"
          :aria-current="isItemActive(item.to) ? 'page' : undefined" :aria-label="item.label"
          @mouseenter="showTooltip(item.label, $event)" @mouseleave="hideTooltip" @focus="showTooltip(item.label, $event)" @blur="hideTooltip">
          <span class="wl-sidebar-item-icon" aria-hidden="true"><WlIcon :name="item.icon" :size="18" /></span>
          <span class="wl-sidebar-item-label">{{ item.label }}</span>
        </RouterLink>
      </div>
    </nav>
    <div v-if="collapsed && hoveredTooltip" class="wl-sidebar-tooltip is-visible" :style="{ top: `${hoveredTooltip.top}px` }" aria-hidden="true">{{ hoveredTooltip.label }}</div>
    <div class="wl-sidebar-footer">
      <button class="wl-sidebar-toggle wl-sidebar-about-btn" type="button" :aria-label="t('关于 wasmline-ui', 'About wasmline-ui')"
        :data-wl-tooltip="collapsed ? t('关于 wasmline-ui', 'About wasmline-ui') : undefined" data-wl-tooltip-placement="right" data-wl-tooltip-instant="true" @click="about.show">
        <span class="wl-sidebar-toggle-icon is-static" aria-hidden="true"><WlIcon name="info" :size="16" /></span><span class="wl-sidebar-toggle-label">{{ t('关于', 'About') }}</span>
      </button>
      <button class="wl-sidebar-toggle wl-sidebar-collapse-btn" type="button" :aria-expanded="!collapsed" :aria-label="collapsed ? t('展开侧边栏', 'Expand sidebar') : t('收起侧边栏', 'Collapse sidebar')"
        :data-wl-tooltip="collapsed ? t('展开侧边栏', 'Expand sidebar') : undefined" data-wl-tooltip-placement="right" data-wl-tooltip-instant="true" @click="emit('toggle-collapse')">
        <span class="wl-sidebar-toggle-icon" aria-hidden="true"><WlIcon name="chevron-left" :size="16" /></span><span class="wl-sidebar-toggle-label">{{ t('收起导航', 'Collapse navigation') }}</span>
      </button>
    </div>
  </aside>
</template>
