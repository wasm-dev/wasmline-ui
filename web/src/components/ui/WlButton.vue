<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import WlIcon from './WlIcon.vue'

const props = withDefaults(
  defineProps<{
    variant?: 'primary' | 'tonal' | 'outlined' | 'text' | 'danger' | 'icon'
    size?: 'sm' | 'md'
    icon?: string
    iconRight?: string
    loading?: boolean
    disabled?: boolean
    block?: boolean
    type?: 'button' | 'submit' | 'reset'
    to?: string
    href?: string
    target?: string
    rel?: string
    ariaLabel?: string
    title?: string
  }>(),
  {
    variant: 'outlined',
    size: 'md',
    loading: false,
    disabled: false,
    block: false,
    type: 'button',
  },
)

const isDisabled = computed(() => props.disabled || props.loading)
const iconSize = computed(() => (props.size === 'sm' ? 14 : 16))
const classes = computed(() => [
  'wl-btn',
  `wl-btn-${props.variant}`,
  props.size === 'sm' ? 'wl-btn-sm' : '',
  props.block ? 'wl-btn-block' : '',
  isDisabled.value ? 'is-disabled' : '',
])
</script>

<template>
  <RouterLink
    v-if="to"
    :to="to"
    :class="classes"
    :aria-label="ariaLabel"
    :aria-disabled="isDisabled || undefined"
    :title="title"
  >
    <span v-if="loading" class="wl-spinner" aria-hidden="true"></span>
    <WlIcon v-else-if="icon" :name="icon" :size="iconSize" />
    <slot />
    <WlIcon v-if="iconRight && !loading" :name="iconRight" :size="iconSize" />
  </RouterLink>
  <a
    v-else-if="href"
    :href="href"
    :target="target"
    :rel="rel"
    :class="classes"
    :aria-label="ariaLabel"
    :aria-disabled="isDisabled || undefined"
    :title="title"
  >
    <span v-if="loading" class="wl-spinner" aria-hidden="true"></span>
    <WlIcon v-else-if="icon" :name="icon" :size="iconSize" />
    <slot />
    <WlIcon v-if="iconRight && !loading" :name="iconRight" :size="iconSize" />
  </a>
  <button
    v-else
    :type="type"
    :class="classes"
    :disabled="isDisabled"
    :aria-label="ariaLabel"
    :aria-busy="loading || undefined"
    :title="title"
  >
    <span v-if="loading" class="wl-spinner" aria-hidden="true"></span>
    <WlIcon v-else-if="icon" :name="icon" :size="iconSize" />
    <slot />
    <WlIcon v-if="iconRight && !loading" :name="iconRight" :size="iconSize" />
  </button>
</template>
