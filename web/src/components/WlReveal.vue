<script setup lang="ts">
withDefaults(defineProps<{ show?: boolean }>(), { show: true })

function setAuto(el: Element) {
  const element = el as HTMLElement
  element.style.height = ''
  element.style.opacity = ''
  element.style.overflow = ''
}

function onEnter(el: Element) {
  const element = el as HTMLElement
  element.style.height = '0px'
  element.style.opacity = '0'
  element.style.overflow = 'hidden'
  void element.offsetHeight
  element.style.height = `${element.scrollHeight}px`
  element.style.opacity = '1'
}

function onAfterEnter(el: Element) {
  const element = el as HTMLElement
  element.style.height = 'auto'
  element.style.overflow = ''
}

function onLeave(el: Element) {
  const element = el as HTMLElement
  element.style.height = `${element.scrollHeight}px`
  element.style.opacity = '1'
  element.style.overflow = 'hidden'
  void element.offsetHeight
  element.style.height = '0px'
  element.style.opacity = '0'
}

function onAfterLeave(el: Element) {
  setAuto(el)
}
</script>

<template>
  <Transition name="wl-reveal" @enter="onEnter" @after-enter="onAfterEnter" @leave="onLeave" @after-leave="onAfterLeave">
    <div v-if="show" class="wl-reveal">
      <slot />
    </div>
  </Transition>
</template>
