<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref } from 'vue'
import { WlBadge, WlButton, WlIcon, WlSelect, WlSwitch } from './ui'
import { useMotionStore, type PageMotionStyle, type TextMotionStyle } from '../stores/motion'
import { useToastStore } from '../stores/toast'
import {
  animateLayoutFlip,
  captureLayoutSnapshot,
  playTextTransitionBatch,
  prefersReducedMotion,
  type TextTransitionItem,
} from '../utils/motionEffects'
import { locale, t } from '../i18n'

const motion = useMotionStore()
const toast = useToastStore()

const textStageRef = ref<HTMLElement | null>(null)
const textSampleRef = ref<HTMLElement | null>(null)
const textSubSampleRef = ref<HTMLElement | null>(null)
const previewLang = ref<'zh' | 'en'>(locale.value === 'en' ? 'en' : 'zh')
const previewSampleIndex = ref(0)
let cancelTextPreview: (() => void) | null = null
let previewCleanupTimer: number | undefined

const layoutStageRef = ref<HTMLElement | null>(null)
const layoutExpanded = ref(false)

const pagePreviewIndex = ref(0)

const textStyleOptions = computed(() => [
  { label: t('擦除渐显（默认）', 'Erase & wipe (Default)'), value: 'wipe' },
  { label: t('粒子拆散重组（笔画点阵扩散模糊）', 'Glyph particle dissolve (Stroke scatter & blur)'), value: 'dot-matrix' },
  { label: t('柔焦溶变（景深模糊切换）', 'Blur depth morph'), value: 'blur-morph' },
  { label: t('滚动翻页（纵向卷动）', 'Vertical slot roll'), value: 'slide-roll' },
  { label: t('字符解码（逐字扫描还原）', 'Character decode scramble'), value: 'type-decode' },
  { label: t('逐字波浪浮现', 'Character wave rise'), value: 'wave-split' },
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

const previewSamples = [
  {
    zh: {
      title: '构建 Wasm 插件，检查兼容性与产物覆盖',
      sub: 'AOT 编译矩阵 · Profile SHA-256 精确匹配',
      chip: '简体中文',
    },
    en: {
      title: 'Build Wasm plugins, inspect compatibility & coverage',
      sub: 'AOT compile matrix · Exact Profile SHA-256 match',
      chip: 'English',
    },
  },
  {
    zh: {
      title: '已校验 4 组 Wasmtime 工具链与签名摘要',
      sub: 'Cranelift · Pulley64 · Ed25519 manifest.wlm 校验通过',
      chip: '编译就绪',
    },
    en: {
      title: 'Verified 4 Wasmtime toolchains and signature digests',
      sub: 'Cranelift · Pulley64 · Ed25519 manifest.wlm verified',
      chip: 'Ready',
    },
  },
  {
    zh: {
      title: '组件体积 184 KB · 热点函数占比 32.4%',
      sub: '代码段 112 KB · 数据段 48 KB · 自定义段 24 KB',
      chip: '分析完成',
    },
    en: {
      title: 'Component size 184 KB · Hot functions 32.4%',
      sub: 'Code 112 KB · Data 48 KB · Custom sections 24 KB',
      chip: 'Analyzed',
    },
  },
]

const previewCopy = computed(() => previewSamples[previewSampleIndex.value][previewLang.value])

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

function clearTextPreview() {
  if (previewCleanupTimer !== undefined) {
    window.clearTimeout(previewCleanupTimer)
    previewCleanupTimer = undefined
  }
  cancelTextPreview?.()
  cancelTextPreview = null
}

async function runTextPreview(mutate: () => void) {
  clearTextPreview()
  const stage = textStageRef.value
  const mainEl = textSampleRef.value
  const subEl = textSubSampleRef.value
  if (!stage || !mainEl) {
    mutate()
    return
  }

  const targets = [mainEl, subEl].filter((el): el is HTMLElement => Boolean(el))
  const beforeSnapshots = targets.map((el) => ({
    el,
    oldText: el.textContent || '',
    oldRect: el.getBoundingClientRect(),
    style: window.getComputedStyle(el),
  }))
  const beforeLayout = motion.settings.layoutEnabled ? captureLayoutSnapshot(stage) : new Map<HTMLElement, DOMRect>()

  mutate()
  await nextTick()

  const textItems: TextTransitionItem[] = beforeSnapshots.map((snap, index) => ({
    el: snap.el,
    oldText: snap.oldText,
    newText: snap.el.textContent || '',
    oldRect: snap.oldRect,
    newRect: snap.el.getBoundingClientRect(),
    style: snap.style,
    delay: index * 36,
    hasBox: false,
  }))

  const flipAnims = motion.settings.layoutEnabled && beforeLayout.size
    ? animateLayoutFlip(beforeLayout, motion.settings.layoutDuration, { root: stage })
    : []

  let cancelBatch: (() => void) | null = null
  let maxEnd = flipAnims.length ? motion.settings.layoutDuration : 0

  if (motion.settings.textStyle !== 'none' && !prefersReducedMotion()) {
    const runner = playTextTransitionBatch(
      textItems,
      motion.settings.textStyle,
      motion.settings.textDuration,
      { container: stage, fixed: false },
    )
    cancelBatch = runner.cancel
    maxEnd = Math.max(maxEnd, runner.maxEnd)
  }

  cancelTextPreview = () => {
    cancelBatch?.()
    for (const anim of flipAnims) {
      try { anim.cancel() } catch { /* ignore */ }
    }
  }

  previewCleanupTimer = window.setTimeout(() => {
    clearTextPreview()
  }, maxEnd + 90)
}

function previewLocaleTextMotion() {
  void runTextPreview(() => {
    previewLang.value = previewLang.value === 'zh' ? 'en' : 'zh'
  })
}

function previewContentTextMotion() {
  void runTextPreview(() => {
    previewSampleIndex.value = (previewSampleIndex.value + 1) % previewSamples.length
  })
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
  clearTextPreview()
})
</script>

<template>
  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('动效配置', 'Motion settings') }}</h2>
        <span class="wl-section-sub">{{ t('分别配置文本过渡、布局位移与页面切换效果，调整时长并即时预览。', 'Configure text transitions, layout shifts, and page transitions with live previews.') }}</span>
      </div>
      <WlButton variant="text" size="sm" icon="reset" @click="resetDefaults">{{ t('恢复默认', 'Reset defaults') }}</WlButton>
    </div>

    <!-- 1. Text transition -->
    <div class="wl-motion-panel">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h3 class="wl-form-section-title">{{ t('1. 文本动效（内容变化与语言切换）', '1. Text motion (Content & locale transitions)') }}</h3>
          <span class="wl-section-sub">{{ t('支持笔画粒子拆散重组、柔焦溶变、滚动翻页、字符解码、逐字波浪等 7 种过渡效果，同时作用于文本变化与语言切换。', '7 transition styles including glyph-stroke particle dissolve, blur morph, slot roll, decode scramble, and character wave for both content updates and locale switches.') }}</span>
        </div>
        <div class="wl-btn-row-tight">
          <WlButton variant="outlined" size="sm" icon="sparkles" @click="previewContentTextMotion">{{ t('文本切换预览', 'Preview text') }}</WlButton>
          <WlButton variant="tonal" size="sm" icon="languages" @click="previewLocaleTextMotion">{{ t('中英切换预览', 'Preview locale') }}</WlButton>
        </div>
      </div>

      <div class="wl-form-grid">
        <div class="wl-field">
          <label class="wl-field-label">{{ t('过渡样式', 'Transition style') }}</label>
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
            min="160"
            max="920"
            step="20"
            :value="motion.settings.textDuration"
            :disabled="motion.settings.textStyle === 'none'"
            :aria-label="t('文本动效时长', 'Text motion duration')"
            @input="motion.update({ textDuration: Number(($event.target as HTMLInputElement).value) })"
          />
        </div>
      </div>

      <div class="wl-form-grid">
        <div class="wl-field">
          <WlSwitch
            :model-value="motion.settings.textApplyToContent"
            :disabled="motion.settings.textStyle === 'none'"
            :label="t('应用于动态文本变化', 'Apply to dynamic text changes')"
            :description="t('面包屑标题、计数摘要、状态标签等文案更新时播放文本过渡。', 'Animates breadcrumbs, counters, and status summaries when their text changes.')"
            @update:model-value="motion.update({ textApplyToContent: $event })"
          />
        </div>
        <div class="wl-field">
          <WlSwitch
            :model-value="motion.settings.textApplyToLocale"
            :disabled="motion.settings.textStyle === 'none'"
            :label="t('应用于语言切换', 'Apply to language switching')"
            :description="t('切换中英文时为所有变化的可见文本节点播放过渡动画。', 'Animates every changed visible text node when switching languages.')"
            @update:model-value="motion.update({ textApplyToLocale: $event })"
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
          <h3 class="wl-form-section-title">{{ t('2. 布局动效（FLIP 位移与尺寸过渡）', '2. Layout motion (FLIP position & size transitions)') }}</h3>
          <span class="wl-section-sub">{{ t('语言切换或文本变化导致按钮宽度、卡片高度与元素位置改变时，自动平滑过渡。', 'Smoothly interpolates element positions, pill widths, and card heights when text or locale changes.') }}</span>
        </div>
        <WlButton variant="tonal" size="sm" icon="play" @click="previewLayoutMotion">{{ t('预览布局动效', 'Preview layout') }}</WlButton>
      </div>

      <div class="wl-form-grid">
        <div class="wl-field">
          <WlSwitch
            :model-value="motion.settings.layoutEnabled"
            :label="t('启用布局平滑过渡', 'Enable smooth layout transitions')"
            :description="t('语言变化、收起导航和切换页签时保持自然位移与尺寸过渡。', 'Animates layout shifts and size changes smoothly on locale, rail, and tab transitions.')"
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
