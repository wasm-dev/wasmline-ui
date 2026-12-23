<script setup lang="ts">
import { computed, nextTick, ref, useId } from 'vue'
import WlIcon from './WlIcon.vue'
import { useSelectionIndicator } from '../../composables/useSelectionIndicator'
import { getMotionSettings } from '../../stores/motion'
import { readStored, writeStored } from '../../utils/storage'
import { t } from '../../i18n'

export interface VerticalTabItem { id: string; label: string; icon?: string; count?: number }
const props = withDefaults(defineProps<{
  modelValue: string; items: VerticalTabItem[]; collapsible?: boolean; storageKey?: string; ariaLabel?: string
}>(), { collapsible: true })
const resolvedAriaLabel = computed(() => props.ariaLabel ?? t('分析视图页签', 'Analysis view tabs'))
const emit = defineEmits<{ (event: 'update:modelValue', value: string): void }>()
const uid = useId()
const listRef = ref<HTMLElement | null>(null)
const contentRef = ref<HTMLElement | null>(null)
const collapsed = ref(props.storageKey ? readStored(props.storageKey) === '1' : false)
const mobileExpanded = ref(false)
const transitionName = ref('wl-vtab-down')
const activeIndex = computed(() => props.items.findIndex((item) => item.id === props.modelValue))
const { top, height, visible } = useSelectionIndicator(listRef, '.wl-vtabs-tab.is-active', () => [props.modelValue, props.items, collapsed.value, mobileExpanded.value])

function selectTab(id: string) {
  mobileExpanded.value = false
  if (id === props.modelValue) return
  transitionName.value = props.items.findIndex((item) => item.id === id) >= activeIndex.value ? 'wl-vtab-down' : 'wl-vtab-up'
  emit('update:modelValue', id)
}
function toggleCollapse() {
  if (typeof window !== 'undefined' && window.innerWidth <= 640) {
    mobileExpanded.value = !mobileExpanded.value
    return
  }
  collapsed.value = !collapsed.value
  if (props.storageKey) writeStored(props.storageKey, collapsed.value ? '1' : '0')
}
function clearContainerMinHeight() {
  const container = contentRef.value
  if (!container) return
  container.style.minHeight = ''
}
function onBeforeLeave() {
  const container = contentRef.value
  if (!container) return
  const h = container.getBoundingClientRect().height
  if (h > 0) {
    container.style.minHeight = `${Math.max(320, Math.round(h))}px`
  }
}
function onEnter(el: Element) {
  const container = contentRef.value
  if (!container) return
  if (!getMotionSettings().layoutEnabled) {
    clearContainerMinHeight()
    return
  }
  const nextHeight = (el as HTMLElement).getBoundingClientRect().height
  if (nextHeight > 0) {
    void container.offsetHeight
    container.style.minHeight = `${Math.max(320, Math.round(nextHeight))}px`
  }
}
function onAfterEnter() {
  clearContainerMinHeight()
}
function onTabKeydown(event: KeyboardEvent, index: number) {
  const count = props.items.length
  if (!count) return
  let next = -1
  if (event.key === 'ArrowDown') next = (index + 1) % count
  else if (event.key === 'ArrowUp') next = (index - 1 + count) % count
  else if (event.key === 'Home') next = 0
  else if (event.key === 'End') next = count - 1
  else return
  event.preventDefault()
  selectTab(props.items[next].id)
  nextTick(() => document.getElementById(`${uid}-tab-${props.items[next].id}`)?.focus())
}
</script>

<template>
  <div class="wl-vtabs" :class="{ 'is-collapsed': collapsed, 'is-mobile-expanded': mobileExpanded }">
    <div class="wl-vtabs-rail">
      <div ref="listRef" class="wl-vtabs-list" role="tablist" aria-orientation="vertical" :aria-label="resolvedAriaLabel">
        <div class="wl-vtabs-indicator" :class="{ 'is-visible': visible }" :style="{ transform: `translateY(${top}px)`, height: `${height}px` }" aria-hidden="true"></div>
        <button v-for="(item, index) in items" :id="`${uid}-tab-${item.id}`" :key="item.id" type="button" role="tab"
          class="wl-vtabs-tab" :class="{ 'is-active': item.id === modelValue }" :aria-selected="item.id === modelValue"
          :aria-controls="`${uid}-panel-${item.id}`" :tabindex="item.id === modelValue || (activeIndex < 0 && index === 0) ? 0 : -1"
          :aria-label="item.label" :data-wl-tooltip="collapsed ? item.label : undefined" data-wl-tooltip-placement="right" data-wl-tooltip-instant="true"
          @click="selectTab(item.id)" @keydown="onTabKeydown($event, index)">
          <span v-if="item.icon" class="wl-vtabs-icon" aria-hidden="true"><WlIcon :name="item.icon" :size="16" /></span>
          <span class="wl-vtabs-label">{{ item.label }}</span>
          <span v-if="item.count !== undefined" class="wl-vtabs-count">{{ item.count }}</span>
        </button>
      </div>
      <div v-if="collapsible" class="wl-vtabs-toggle">
        <button class="wl-vtabs-toggle-btn" type="button" :aria-expanded="!collapsed" :aria-label="collapsed ? t('展开页签栏', 'Expand tab rail') : t('收起页签栏', 'Collapse tab rail')"
          :data-wl-tooltip="collapsed ? t('展开页签栏', 'Expand tab rail') : undefined" data-wl-tooltip-placement="right" data-wl-tooltip-instant="true" @click="toggleCollapse">
          <span class="wl-vtabs-toggle-icon" aria-hidden="true"><WlIcon name="chevron-left" :size="15" /></span><span class="wl-vtabs-label">{{ t('收起栏', 'Collapse') }}</span>
        </button>
      </div>
    </div>
    <div ref="contentRef" class="wl-vtabs-content">
      <Transition
        :name="transitionName"
        mode="out-in"
        @before-leave="onBeforeLeave"
        @enter="onEnter"
        @after-enter="onAfterEnter"
        @enter-cancelled="clearContainerMinHeight"
        @leave-cancelled="clearContainerMinHeight"
      >
        <div :id="`${uid}-panel-${modelValue}`" :key="modelValue" class="wl-vtabs-pane" role="tabpanel" :aria-labelledby="`${uid}-tab-${modelValue}`">
          <slot :active="modelValue" />
        </div>
      </Transition>
    </div>
  </div>
</template>
