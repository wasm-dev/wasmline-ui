<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref } from 'vue'
import { WlBadge, WlButton, WlIcon, WlSelect, WlSwitch } from './ui'
import { useMotionStore, type PageMotionStyle, type TextMotionStyle } from '../stores/motion'
import { useToastStore } from '../stores/toast'
import { animateLayoutFlip, captureLayoutSnapshot, playTextPreviewOnElement } from '../utils/motionEffects'
import { t } from '../i18n'

const motion = useMotionStore()
const toast = useToastStore()

const textStageRef = ref<HTMLElement | null>(null)
const textSampleRef = ref<HTMLElement | null>(null)
const textSubSampleRef = ref<HTMLElement | null>(null)
const previewLang = ref<'zh' | 'en'>('zh')
let cancelTextPreview: (() => void) | null = null

const layoutStageRef = ref<HTMLElement | null>(null)
const layoutExpanded = ref(false)

const pagePreviewIndex = ref(0)

const textStyleOptions = computed(() => [
  { label: t('擦除渐显（默认）', 'Erase & wipe (Default)'), value: 'wipe' },
  { label: t('点阵粒子模糊淡入（新）', 'Dot-matrix particle blur (New)'), value: 'dot-matrix' },
  { label: t('柔和淡入淡出', 'Soft crossfade'), value: 'fade' },
  { label: t('关闭文本动效', 'Disabled'), value: 'none' },
])

const pageStyleOptions = computed(() => [
  { label: t('上浮切入（默认）', 'Slide up (Default)'), value: 'slide-up' },
  { label: t('柔和淡入', 'Fade'), value: 'fade' },
  { label: t('缩放聚焦', 'Scale zoom'), value: 'scale' },
  { label: t('模糊景深', 'Blur depth'), value: 'blur' },
  { label: t('关闭页面动效', 'Disabled'), value: 'none' },
])

const previewCopy = computed(() =>
  previewLang.value === 'zh'
    ? {
        title: '构建 Wasm 插件，检查兼容性与产物覆盖',
        sub: 'AOT 编译矩阵 · Profile SHA-256 精确匹配',
        chip: '简体中文',
      }
    : {
        title: 'Build Wasm plugins, inspect compatibility & coverage',
        sub: 'AOT compile matrix · Exact Profile SHA-256 match',
        chip: 'English',
      },
)

const layoutDemoItems = computed(() =>
  layoutExpanded.value
    ? [
        { id: 'a', label: 'Compatibility Matrix' },
        { id: 'b', label: 'Build Center' },
        { id: 'c', label: 'Artifact Store' },
      ]
    : [
        { id: 'a', label: '兼容矩阵' },
        { id: 'b', label: '构建中心' },
        { id: 'c', label: '产物仓库' },
      ],
)

const pageDemoCards = computed(() => [
  { key: 'overview', icon: 'overview', title: t('总览面板', 'Overview panel'), desc: t('实时展示 Catalog、构建任务和产物分布。', 'Live Catalog, build jobs, and artifact metrics.') },
  { key: 'matrix', icon: 'matrix', title: t('兼容矩阵', 'Compatibility Matrix'), desc: t('按完整 Profile ID 与目标平台精确校验。', 'Exact match by full Profile ID and target.') },
  { key: 'wasm', icon: 'wasm', title: t('Wasm 分析', 'Wasm analysis'), desc: t('深入分析段体积、热点函数与 AOT 对比。', 'Inspect section sizes, hot functions, and AOT ratios.') },
])

function previewTextMotion() {
  cancelTextPreview?.()
  const stage = textStageRef.value
  const mainEl = textSampleRef.value
  const subEl = textSubSampleRef.value
  if (!stage || !mainEl) return

  const beforeLayout = motion.settings.layoutEnabled ? captureLayoutSnapshot(stage) : new Map<HTMLElement, DOMRect>()
  const stopMain = playTextPreviewOnElement(
    stage,
    mainEl,
    () => {
      previewLang.value = previewLang.value === 'zh' ? 'en' : 'zh'
    },
    motion.settings.textStyle,
    motion.settings.textDuration,
  )

  let stopSub: (() => void) | null = null
  if (subEl) {
    stopSub = playTextPreviewOnElement(
      stage,
      subEl,
      () => {},
      motion.settings.textStyle,
      motion.settings.textDuration,
    )
  }

  void nextTick(() => {
    if (motion.settings.layoutEnabled && beforeLayout.size) {
      animateLayoutFlip(beforeLayout, motion.settings.layoutDuration, { root: stage })
    }
  })

  cancelTextPreview = () => {
    stopMain()
    stopSub?.()
  }
}

async function previewLayoutMotion() {
  const stage = layoutStageRef.value
  const before = stage && motion.settings.layoutEnabled ? captureLayoutSnapshot(stage) : new Map<HTMLElement, DOMRect>()
  layoutExpanded.value = !layoutExpanded.value
  await nextTick()
  if (stage && motion.settings.layoutEnabled && before.size) {
    animateLayoutFlip(before, motion.settings.layoutDuration, { root: stage })
  }
}

function previewPageMotion() {
  pagePreviewIndex.value = (pagePreviewIndex.value + 1) % pageDemoCards.value.length
}

function resetDefaults() {
  motion.reset()
  toast.show(t('动效配置已恢复默认', 'Motion settings restored to defaults'))
}

onBeforeUnmount(() => {
  cancelTextPreview?.()
})
</script>

<template>
  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('动效配置', 'Motion settings') }}</h2>
        <span class="wl-section-sub">{{ t('分别配置文本切换、布局位移与页面过渡效果，调整时长并即时预览。', 'Configure text transitions, layout shifts, and page transitions with live previews.') }}</span>
      </div>
      <WlButton variant="text" size="sm" icon="reset" @click="resetDefaults">{{ t('恢复默认', 'Reset defaults') }}</WlButton>
    </div>

    <!-- 1. Text transition -->
    <div class="wl-motion-panel">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h3 class="wl-form-section-title">{{ t('1. 文本动效（语言切换）', '1. Text motion (Locale switch)') }}</h3>
          <span class="wl-section-sub">{{ t('切换中英文时每个变化文本节点的过渡样式，新增「点阵粒子模糊淡入」效果。', 'Per-text-node transition style when switching languages, including the new dot-matrix particle blur.') }}</span>
        </div>
        <WlButton variant="tonal" size="sm" icon="play" @click="previewTextMotion">{{ t('预览文本动效', 'Preview text') }}</WlButton>
      </div>

      <div class="wl-form-grid">
        <div class="wl-field">
          <label class="wl-field-label">{{ t('动效样式', 'Transition style') }}</label>
          <WlSelect
            :model-value="motion.settings.textStyle"
            :options="textStyleOptions"
            :aria-label="t('文本动效样式', 'Text motion style')"
            @update:model-value="motion.update({ textStyle: $event as TextMotionStyle })"
          />
        </div>
        <div class="wl-field">
          <div class="wl-spread">
            <label class="wl-field-label">{{ t('动效时长', 'Duration') }}</label>
            <span class="wl-motion-value wl-mono">{{ motion.settings.textDuration }} ms</span>
          </div>
          <input
            class="wl-range"
            type="range"
            min="140"
            max="760"
            step="20"
            :value="motion.settings.textDuration"
            :disabled="motion.settings.textStyle === 'none'"
            :aria-label="t('文本动效时长', 'Text motion duration')"
            @input="motion.update({ textDuration: Number(($event.target as HTMLInputElement).value) })"
          />
        </div>
      </div>

      <div ref="textStageRef" class="wl-motion-stage">
        <div class="wl-motion-stage-row">
          <div class="wl-motion-stage-copy">
            <div ref="textSampleRef" class="wl-motion-stage-title">{{ previewCopy.title }}</div>
            <div ref="textSubSampleRef" class="wl-motion-stage-sub">{{ previewCopy.sub }}</div>
          </div>
          <WlBadge variant="primary">{{ previewCopy.chip }}</WlBadge>
        </div>
      </div>
    </div>

    <!-- 2. Layout transition -->
    <div class="wl-motion-panel">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h3 class="wl-form-section-title">{{ t('2. 布局动效（FLIP 位置与容器过渡）', '2. Layout motion (FLIP shifts & rails)') }}</h3>
          <span class="wl-section-sub">{{ t('控制语言切换导致的按钮/标签重排、侧边栏收起与垂直页签高度变化的平滑过渡。', 'Smooths element shifts after locale changes, sidebar collapse, and vertical tab height transitions.') }}</span>
        </div>
        <WlButton variant="tonal" size="sm" icon="play" @click="previewLayoutMotion">{{ t('预览布局动效', 'Preview layout') }}</WlButton>
      </div>

      <div class="wl-form-grid">
        <div class="wl-field">
          <WlSwitch
            :model-value="motion.settings.layoutEnabled"
            :label="t('启用布局平滑过渡', 'Enable smooth layout transitions')"
            :description="t('语言变化、收起导航和切换页签时保持自然位移。', 'Animates layout shifts smoothly on locale, rail, and tab changes.')"
            @update:model-value="motion.update({ layoutEnabled: $event })"
          />
        </div>
        <div class="wl-field">
          <div class="wl-spread">
            <label class="wl-field-label">{{ t('布局过渡时长', 'Layout duration') }}</label>
            <span class="wl-motion-value wl-mono">{{ motion.settings.layoutDuration }} ms</span>
          </div>
          <input
            class="wl-range"
            type="range"
            min="120"
            max="560"
            step="20"
            :value="motion.settings.layoutDuration"
            :disabled="!motion.settings.layoutEnabled"
            :aria-label="t('布局过渡时长', 'Layout motion duration')"
            @input="motion.update({ layoutDuration: Number(($event.target as HTMLInputElement).value) })"
          />
        </div>
      </div>

      <div ref="layoutStageRef" class="wl-motion-stage">
        <div class="wl-motion-layout-demo" :class="{ 'is-shifted': layoutExpanded }">
          <span v-for="item in layoutDemoItems" :key="item.id" class="wl-badge wl-badge-neutral wl-motion-demo-pill">
            {{ item.label }}
          </span>
          <span class="wl-badge wl-badge-primary wl-motion-demo-pill">{{ layoutExpanded ? 'EN Layout' : '中文布局' }}</span>
        </div>
      </div>
    </div>

    <!-- 3. Page transition -->
    <div class="wl-motion-panel">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h3 class="wl-form-section-title">{{ t('3. 页面过渡动效', '3. Page transition motion') }}</h3>
          <span class="wl-section-sub">{{ t('主导航切换路由页面时的离场与入场效果。', 'Exit and enter transition when switching main routes.') }}</span>
        </div>
        <WlButton variant="tonal" size="sm" icon="play" @click="previewPageMotion">{{ t('预览页面过渡', 'Preview page') }}</WlButton>
      </div>

      <div class="wl-form-grid">
        <div class="wl-field">
          <label class="wl-field-label">{{ t('过渡样式', 'Transition style') }}</label>
          <WlSelect
            :model-value="motion.settings.pageStyle"
            :options="pageStyleOptions"
            :aria-label="t('页面过渡样式', 'Page transition style')"
            @update:model-value="motion.update({ pageStyle: $event as PageMotionStyle })"
          />
        </div>
        <div class="wl-field">
          <div class="wl-spread">
            <label class="wl-field-label">{{ t('页面过渡时长', 'Page duration') }}</label>
            <span class="wl-motion-value wl-mono">{{ motion.settings.pageDuration }} ms</span>
          </div>
          <input
            class="wl-range"
            type="range"
            min="120"
            max="560"
            step="20"
            :value="motion.settings.pageDuration"
            :disabled="motion.settings.pageStyle === 'none'"
            :aria-label="t('页面过渡时长', 'Page transition duration')"
            @input="motion.update({ pageDuration: Number(($event.target as HTMLInputElement).value) })"
          />
        </div>
      </div>

      <div class="wl-motion-stage wl-motion-page-stage">
        <Transition name="wl-page" mode="out-in">
          <div :key="pageDemoCards[pagePreviewIndex].key" class="wl-motion-page-card">
            <span class="wl-kpi-icon" aria-hidden="true">
              <WlIcon :name="pageDemoCards[pagePreviewIndex].icon" :size="18" />
            </span>
            <div class="wl-motion-stage-copy">
              <div class="wl-motion-stage-title">{{ pageDemoCards[pagePreviewIndex].title }}</div>
              <div class="wl-motion-stage-sub">{{ pageDemoCards[pagePreviewIndex].desc }}</div>
            </div>
          </div>
        </Transition>
      </div>
    </div>
  </section>
</template>
