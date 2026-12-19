<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, useId, watch } from 'vue'
import WlIcon from './WlIcon.vue'

export interface VerticalTabItem {
  id: string
  label: string
  icon?: string
  count?: number
}

const props = withDefaults(
  defineProps<{
    modelValue: string
    items: VerticalTabItem[]
    collapsible?: boolean
    storageKey?: string
    ariaLabel?: string
  }>(),
  {
    collapsible: true,
    ariaLabel: '分析视图页签',
  },
)

const emit = defineEmits<{ (event: 'update:modelValue', value: string): void }>()

const uid = useId()
const listRef = ref<HTMLElement | null>(null)
const collapsed = ref(false)
const transitionName = ref('wl-vtab-down')
const indicatorTop = ref(0)
const indicatorHeight = ref(38)
const indicatorVisible = ref(false)

if (props.storageKey) {
  try {
    collapsed.value = localStorage.getItem(props.storageKey) === '1'
  } catch (_) {}
}

const activeIndex = computed(() => props.items.findIndex((item) => item.id === props.modelValue))

function selectTab(id: string) {
  if (id === props.modelValue) return
  const prevIdx = activeIndex.value
  const nextIdx = props.items.findIndex((item) => item.id === id)
  transitionName.value = nextIdx >= prevIdx ? 'wl-vtab-down' : 'wl-vtab-up'
  emit('update:modelValue', id)
}

function toggleCollapse() {
  collapsed.value = !collapsed.value
  if (props.storageKey) {
    try {
      localStorage.setItem(props.storageKey, collapsed.value ? '1' : '0')
    } catch (_) {}
  }
}

function updateIndicator() {
  const list = listRef.value
  if (!list) return
  const activeEl = list.querySelector<HTMLElement>('.wl-vtabs-tab.is-active')
  if (!activeEl) {
    indicatorVisible.value = false
    return
  }
  indicatorTop.value = activeEl.offsetTop
  indicatorHeight.value = activeEl.offsetHeight
  indicatorVisible.value = true
}

function onTabKeydown(event: KeyboardEvent, index: number) {
  const len = props.items.length
  if (len === 0) return
  let nextIndex = -1
  if (event.key === 'ArrowDown') nextIndex = (index + 1) % len
  else if (event.key === 'ArrowUp') nextIndex = (index - 1 + len) % len
  else if (event.key === 'Home') nextIndex = 0
  else if (event.key === 'End') nextIndex = len - 1
  else return

  event.preventDefault()
  const target = props.items[nextIndex]
  if (target) {
    selectTab(target.id)
    nextTick(() => {
      const btn = document.getElementById(`${uid}-tab-${target.id}`)
      btn?.focus()
    })
  }
}

watch(
  () => [props.modelValue, props.items.length, collapsed.value],
  async () => {
    await nextTick()
    updateIndicator()
  },
  { immediate: true },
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
  <div class="wl-vtabs" :class="{ 'is-collapsed': collapsed }">
    <div class="wl-vtabs-rail">
      <div
        ref="listRef"
        class="wl-vtabs-list"
        role="tablist"
        aria-orientation="vertical"
        :aria-label="ariaLabel"
      >
        <div
          class="wl-vtabs-indicator"
          :class="{ 'is-visible': indicatorVisible }"
          :style="{
            transform: `translateY(${indicatorTop}px)`,
            height: `${indicatorHeight}px`,
          }"
          aria-hidden="true"
        ></div>

        <button
          v-for="(item, index) in items"
          :id="`${uid}-tab-${item.id}`"
          :key="item.id"
          type="button"
          role="tab"
          class="wl-vtabs-tab"
          :class="{ 'is-active': item.id === modelValue }"
          :aria-selected="item.id === modelValue"
          :aria-controls="`${uid}-panel-${item.id}`"
          :tabindex="item.id === modelValue ? 0 : -1"
          :title="collapsed ? item.label : undefined"
          @click="selectTab(item.id)"
          @keydown="onTabKeydown($event, index)"
        >
          <WlIcon v-if="item.icon" :name="item.icon" :size="16" />
          <span class="wl-vtabs-label">{{ item.label }}</span>
          <span v-if="item.count !== undefined" class="wl-vtabs-count">{{ item.count }}</span>
        </button>
      </div>

      <div v-if="collapsible" class="wl-vtabs-toggle">
        <button
          type="button"
          class="wl-vtabs-toggle-btn"
          :aria-expanded="!collapsed"
          :aria-label="collapsed ? '展开页签栏' : '收起页签栏'"
          :title="collapsed ? '展开页签栏' : '收起页签栏'"
          @click="toggleCollapse"
        >
          <span class="wl-vtabs-toggle-icon" aria-hidden="true">
            <WlIcon name="chevron-left" :size="15" />
          </span>
          <span class="wl-vtabs-label">收起栏</span>
        </button>
      </div>
    </div>

    <div class="wl-vtabs-content">
      <Transition :name="transitionName" mode="out-in">
        <div
          :id="`${uid}-panel-${modelValue}`"
          :key="modelValue"
          class="wl-vtabs-pane"
          role="tabpanel"
          :aria-labelledby="`${uid}-tab-${modelValue}`"
        >
          <slot :active="modelValue" />
        </div>
      </Transition>
    </div>
  </div>
</template>
