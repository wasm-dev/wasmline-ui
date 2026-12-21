<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, useId, watch } from 'vue'
import WlIcon from './WlIcon.vue'
import { t } from '../../i18n'

type OptionInput = string | number | { label: string; value: string | number }

const props = withDefaults(
  defineProps<{
    modelValue: string | number | null | undefined
    options: OptionInput[]
    placeholder?: string
    size?: 'normal' | 'small'
    disabled?: boolean
    ariaLabel?: string
    emptyText?: string
  }>(),
  {
    size: 'normal',
    disabled: false,
  },
)

const emit = defineEmits<{ (event: 'update:modelValue', value: string | number): void }>()

const resolvedPlaceholder = computed(() => props.placeholder ?? t('请选择', 'Select…'))
const resolvedEmptyText = computed(() => props.emptyText ?? t('暂无可选项', 'No options'))
const uid = useId()
const listboxId = `wl-listbox-${uid}`
const root = ref<HTMLElement | null>(null)
const triggerRef = ref<HTMLButtonElement | null>(null)
const popoverRef = ref<HTMLElement | null>(null)
const open = ref(false)
const activeIndex = ref(-1)
const dropUp = ref(false)
const popoverMaxHeight = ref(260)
const lastScrollTop = ref<number | null>(null)

function syncPopoverPlacement() {
  if (typeof window === 'undefined' || !triggerRef.value) return
  const rect = triggerRef.value.getBoundingClientRect()
  const safeMargin = 16
  const spaceBelow = window.innerHeight - rect.bottom - safeMargin
  const spaceAbove = rect.top - safeMargin
  const shouldFlip = spaceBelow < 220 && spaceAbove > spaceBelow
  dropUp.value = shouldFlip
  const available = shouldFlip ? spaceAbove : spaceBelow
  popoverMaxHeight.value = Math.max(120, Math.min(260, Math.floor(available - 10)))
}

const options = computed(() =>
  props.options.map((option) =>
    typeof option === 'object'
      ? { label: option.label, value: option.value }
      : { label: String(option), value: option },
  ),
)

const selectedIndex = computed(() => options.value.findIndex((option) => option.value === props.modelValue))
const selected = computed(() => (selectedIndex.value >= 0 ? options.value[selectedIndex.value] : undefined))

const activeDescendant = computed(() => {
  if (!open.value || activeIndex.value < 0 || activeIndex.value >= options.value.length) return undefined
  return `${listboxId}-opt-${activeIndex.value}`
})

function openMenu() {
  if (props.disabled) return
  syncPopoverPlacement()
  open.value = true
  activeIndex.value = selectedIndex.value >= 0 ? selectedIndex.value : options.value.length > 0 ? 0 : -1
  nextTick(() => restoreOrCenterScroll())
}

function closeMenu(returnFocus = false) {
  if (!open.value) return
  if (popoverRef.value) {
    lastScrollTop.value = popoverRef.value.scrollTop
  }
  open.value = false
  activeIndex.value = -1
  if (returnFocus) triggerRef.value?.focus()
}

function onPopoverScroll() {
  if (popoverRef.value) {
    lastScrollTop.value = popoverRef.value.scrollTop
  }
}

function toggle() {
  if (props.disabled) return
  if (open.value) closeMenu()
  else openMenu()
}

function choose(value: string | number) {
  if (props.disabled) return
  emit('update:modelValue', value)
  closeMenu(true)
}

function restoreOrCenterScroll() {
  const list = popoverRef.value
  if (!list) return
  const activeEl = activeIndex.value >= 0 ? document.getElementById(`${listboxId}-opt-${activeIndex.value}`) : null
  if (lastScrollTop.value !== null) {
    list.scrollTop = lastScrollTop.value
    if (activeEl) {
      const margin = Math.min(44, activeEl.offsetHeight + 8)
      const itemTop = activeEl.offsetTop
      const itemBottom = itemTop + activeEl.offsetHeight
      const viewTop = list.scrollTop
      const viewBottom = viewTop + list.clientHeight
      if (itemTop < viewTop + margin || itemBottom > viewBottom - margin) {
        list.scrollTop = Math.max(0, itemTop - (list.clientHeight - activeEl.offsetHeight) / 2)
      }
    }
    return
  }
  if (activeEl) {
    list.scrollTop = Math.max(0, activeEl.offsetTop - (list.clientHeight - activeEl.offsetHeight) / 2)
  }
}

function scrollActiveIntoView() {
  const list = popoverRef.value
  if (!root.value || activeIndex.value < 0) return
  const el = document.getElementById(`${listboxId}-opt-${activeIndex.value}`)
  if (!el) return
  if (list && list.clientHeight > 0) {
    const pad = Math.min(42, el.offsetHeight + 6)
    const top = el.offsetTop
    const bottom = top + el.offsetHeight
    if (top < list.scrollTop + pad) {
      list.scrollTop = Math.max(0, top - pad)
    } else if (bottom > list.scrollTop + list.clientHeight - pad) {
      list.scrollTop = Math.max(0, bottom - list.clientHeight + pad)
    }
  } else {
    el.scrollIntoView?.({ block: 'nearest' })
  }
}

function onPointerDown(event: PointerEvent) {
  if (open.value && root.value && !root.value.contains(event.target as Node)) {
    closeMenu(false)
  }
}

function onKeydown(event: KeyboardEvent) {
  if (props.disabled) return
  const len = options.value.length

  if (event.key === 'Escape') {
    if (open.value) {
      event.preventDefault()
      event.stopPropagation()
      closeMenu(true)
    }
    return
  }

  if (event.key === 'Tab') {
    closeMenu(false)
    return
  }

  if (event.key === 'ArrowDown') {
    event.preventDefault()
    if (!open.value) {
      openMenu()
      return
    }
    if (len > 0) {
      activeIndex.value = activeIndex.value < 0 ? 0 : (activeIndex.value + 1) % len
      nextTick(scrollActiveIntoView)
    }
    return
  }

  if (event.key === 'ArrowUp') {
    event.preventDefault()
    if (!open.value) {
      openMenu()
      return
    }
    if (len > 0) {
      activeIndex.value = activeIndex.value <= 0 ? len - 1 : activeIndex.value - 1
      nextTick(scrollActiveIntoView)
    }
    return
  }

  if (event.key === 'Home') {
    if (open.value && len > 0) {
      event.preventDefault()
      activeIndex.value = 0
      nextTick(scrollActiveIntoView)
    }
    return
  }

  if (event.key === 'End') {
    if (open.value && len > 0) {
      event.preventDefault()
      activeIndex.value = len - 1
      nextTick(scrollActiveIntoView)
    }
    return
  }

  if (event.key === 'Enter' || event.key === ' ') {
    event.preventDefault()
    if (!open.value) {
      openMenu()
    } else if (activeIndex.value >= 0 && options.value[activeIndex.value]) {
      choose(options.value[activeIndex.value].value)
    } else {
      closeMenu(true)
    }
  }
}

watch(() => props.disabled, (disabled) => { if (disabled) closeMenu() })
watch(options, () => {
  if (!open.value) return
  activeIndex.value = options.value.length ? Math.max(0, Math.min(activeIndex.value, options.value.length - 1)) : -1
  nextTick(scrollActiveIntoView)
})

onMounted(() => document.addEventListener('pointerdown', onPointerDown))
onBeforeUnmount(() => document.removeEventListener('pointerdown', onPointerDown))
</script>

<template>
  <div ref="root" class="wl-select" :class="{ 'wl-select-sm': size === 'small' }">
    <button
      ref="triggerRef"
      class="wl-select-trigger"
      type="button"
      role="combobox"
      :disabled="disabled"
      :aria-expanded="open"
      :aria-controls="listboxId"
      :aria-activedescendant="activeDescendant"
      aria-haspopup="listbox"
      :aria-label="ariaLabel"
      @click="toggle"
      @keydown="onKeydown"
    >
      <span class="wl-select-value" :class="{ 'wl-select-placeholder': !selected }">
        {{ selected?.label ?? resolvedPlaceholder }}
      </span>
      <span class="wl-select-chevron" aria-hidden="true">
        <WlIcon name="chevron" :size="15" />
      </span>
    </button>
    <Transition name="wl-popover">
      <div
        v-if="open"
        :id="listboxId"
        ref="popoverRef"
        class="wl-select-popover wl-glass-strong"
        :class="{ 'is-dropup': dropUp }"
        :style="{ maxHeight: `${popoverMaxHeight}px` }"
        role="listbox"
        :aria-label="ariaLabel || resolvedPlaceholder"
        @scroll.passive="onPopoverScroll"
      >
        <div v-if="options.length === 0" class="wl-select-empty">{{ resolvedEmptyText }}</div>
        <button
          v-for="(option, index) in options"
          :id="`${listboxId}-opt-${index}`"
          :key="String(option.value)"
          class="wl-select-option"
          :class="{
            'is-selected': option.value === modelValue,
            'is-highlighted': index === activeIndex,
          }"
          type="button"
          role="option"
          tabindex="-1"
          :aria-selected="option.value === modelValue"
          @mouseenter="activeIndex = index"
          @click="choose(option.value)"
        >
          <span>{{ option.label }}</span>
          <WlIcon v-if="option.value === modelValue" name="check" :size="15" :stroke-width="2.6" />
        </button>
      </div>
    </Transition>
  </div>
</template>
