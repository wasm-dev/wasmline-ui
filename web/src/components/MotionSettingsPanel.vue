<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { WlBadge, WlButton, WlIcon, WlSelect, WlSlider, WlSwitch, WlTextTransition } from './ui'
import {
  useMotionStore,
  type GlobalTextMotionStyle,
  type IconMotionStyle,
  type LayoutMotionStyle,
  type MotionPace,
  type PageMotionStyle,
  type TextMotionKind,
  type TextMotionStyle,
  type ThemeMotionStyle,
  type UiMotionStyle,
  resolveTextMotionStyle,
} from '../stores/motion'
import { PRESETS, useThemeStore } from '../stores/theme'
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
const theme = useThemeStore()
const toast = useToastStore()

const textStageRef = ref<HTMLElement | null>(null)
const textSampleRef = ref<HTMLElement | null>(null)
const textSubSampleRef = ref<HTMLElement | null>(null)
const previewLang = ref<'zh' | 'en'>(locale.value === 'en' ? 'en' : 'zh')
const previewSampleIndex = ref(0)
const previewMetric = ref(184)
let cancelTextPreview: (() => void) | null = null
let previewCleanupTimer: number | undefined

const iconPreviewList = ['sparkles', 'shield', 'build', 'wasm', 'check', 'sun', 'moon'] as const
const iconPreviewIdx = ref(0)
const iconPreviewLoading = ref(false)
let iconLoadingTimer: number | undefined

const layoutStageRef = ref<HTMLElement | null>(null)
const layoutExpanded = ref(false)
const uiPreviewIndex = ref(0)

const uiPreviewCards = computed(() => [
  {
    key: 'matches',
    badge: t('已匹配 4 项', '4 matches'),
    variant: 'success' as const,
    text: t('查询结果卡片：兼容矩阵已精确匹配 4 组 AOT Profile。', 'Result card: Compatibility Matrix matched 4 AOT Profiles.'),
  },
  {
    key: 'verified',
    badge: t('校验通过', 'Verified'),
    variant: 'info' as const,
    text: t('签名检查结果：manifest.wlm Ed25519 信封与摘要校验通过。', 'Inspection result: manifest.wlm Ed25519 envelope verified.'),
  },
  {
    key: 'cached',
    badge: t('已缓存 2 组', '2 cached'),
    variant: 'primary' as const,
    text: t('工具链状态：Wasmtime Cranelift 与 Pulley64 编译器已就绪。', 'Toolchain status: Wasmtime Cranelift and Pulley64 ready.'),
  },
])

const pagePreviewIndex = ref(0)
const customGlobalMs = ref(motion.settings.textDuration)
let selectPreviewTimer: number | undefined

function scheduleSelectPreview(run: () => void) {
  window.clearTimeout(selectPreviewTimer)
  // Wait for WlSelect popover close transition (~180ms) to finish before playing preview.
  selectPreviewTimer = window.setTimeout(() => {
    selectPreviewTimer = undefined
    run()
  }, 220)
}

function applyCustomGlobalDuration(raw: number) {
  const base = Math.max(120, Math.min(920, Math.round(raw)))
  customGlobalMs.value = base
  motion.update({
    pace: 'custom',
    textDuration: base,
    layoutDuration: Math.max(110, Math.min(600, Math.round(base * 0.76))),
    pageDuration: Math.max(110, Math.min(600, Math.round(base * 0.82))),
    iconDuration: Math.max(100, Math.min(460, Math.round(base * 0.56))),
    themeDuration: Math.max(180, Math.min(920, Math.round(base * 1.2))),
    uiDuration: Math.max(100, Math.min(520, Math.round(base * 0.68))),
  })
  previewContentTextMotion()
  void previewLayoutMotion()
}

watch(locale, (next) => {
  previewLang.value = next === 'en' ? 'en' : 'zh'
})

const globalTextLocked = computed(() => motion.settings.globalTextStyle !== 'custom')

const pacePresets = computed<Array<{ id: Exclude<MotionPace, 'custom'>; label: string; desc: string }>>(() => [
  { id: 'minimal', label: t('瞬捷', 'Instant'), desc: t('~140ms · 干练轻快', '~140ms · Swift') },
  { id: 'crisp', label: t('轻快', 'Crisp'), desc: t('~200ms · 灵敏响应', '~200ms · Snappy') },
  { id: 'smooth', label: t('标准流畅', 'Standard'), desc: t('~300ms · 推荐默认', '~300ms · Default') },
  { id: 'graceful', label: t('舒缓优雅', 'Graceful'), desc: t('~450ms · 柔润从容', '~450ms · Silky') },
  { id: 'cinematic', label: t('细腻缓慢', 'Deliberate'), desc: t('~620ms · 细节展示', '~620ms · Expressive') },
])

const textStyleOptions = computed(() => [
  { label: t('擦除渐显', 'Erase & wipe'), value: 'wipe' },
  { label: t('粒子拆散重组（笔画点阵模糊）', 'Glyph particle dissolve (Stroke blur)'), value: 'dot-matrix' },
  { label: t('柔焦溶变（景深模糊）', 'Blur depth morph'), value: 'blur-morph' },
  { label: t('滚动翻页（纵向卷动）', 'Vertical slot roll'), value: 'slide-roll' },
  { label: t('字符解码（逐字扫描还原）', 'Character decode scramble'), value: 'type-decode' },
  { label: t('逐字波浪浮现', 'Character wave rise'), value: 'wave-split' },
  { label: t('3D 翻转切换', '3D perspective flip'), value: 'flip-3d' },
  { label: t('弹性缩放弹出', 'Elastic pop'), value: 'elastic-pop' },
  { label: t('故障切片微移', 'Glitch slice shift'), value: 'glitch-shift' },
  { label: t('柔和淡入淡出', 'Soft crossfade'), value: 'fade' },
  { label: t('关闭', 'Disabled'), value: 'none' },
])

const globalTextStyleOptions = computed(() => [
  { label: t('按下方独立配置（自定义）', 'Configure per scenario below (Custom)'), value: 'custom' },
  ...textStyleOptions.value,
])

const iconStyleOptions = computed(() => [
  { label: t('旋缩放切换（默认）', 'Rotate & scale (Default)'), value: 'rotate-scale' },
  { label: t('弹性跃动', 'Spring bounce'), value: 'bounce' },
  { label: t('立体 Y 轴翻转', '3D flip'), value: 'flip' },
  { label: t('柔焦模糊切换', 'Blur dissolve'), value: 'blur' },
  { label: t('上下滑入滑出', 'Slide up'), value: 'slide-up' },
  { label: t('柔和淡入', 'Soft fade'), value: 'fade' },
  { label: t('关闭图标动效', 'Disabled'), value: 'none' },
])

const themeStyleOptions = computed(() => [
  { label: t('圆形光波扩散/收缩（默认）', 'Circle ripple reveal (Default)'), value: 'circle-reveal' },
  { label: t('菱形波纹展开', 'Diamond reveal'), value: 'diamond-reveal' },
  { label: t('水平帘幕扫过', 'Horizontal curtain wipe'), value: 'curtain-wipe' },
  { label: t('对角线光幕扫过', 'Diagonal light sweep'), value: 'diagonal-sweep' },
  { label: t('全局柔焦溶变', 'Global blur dissolve'), value: 'blur-dissolve' },
  { label: t('平滑交叉淡入', 'Smooth crossfade'), value: 'crossfade' },
  { label: t('立即切换（无动画）', 'Instant (Disabled)'), value: 'none' },
])

const layoutStyleOptions = computed(() => [
  { label: t('平滑缓出（默认）', 'Smooth ease-out (Default)'), value: 'smooth' },
  { label: t('弹簧微回弹', 'Spring overshoot'), value: 'spring' },
  { label: t('丝滑长尾滑移', 'Silky glide'), value: 'glide' },
  { label: t('干脆直达', 'Snappy direct'), value: 'snappy' },
  { label: t('关闭布局动效', 'Disabled'), value: 'none' },
])

const uiStyleOptions = computed(() => [
  { label: t('上浮淡入（默认）', 'Slide & fade (Default)'), value: 'slide-fade' },
  { label: t('缩放弹出', 'Scale pop'), value: 'scale-pop' },
  { label: t('柔焦上浮', 'Blur rise'), value: 'blur-rise' },
  { label: t('柔和淡入', 'Soft fade'), value: 'fade' },
  { label: t('关闭组件动效', 'Disabled'), value: 'none' },
])

const pageStyleOptions = computed(() => [
  { label: t('上浮切入（默认）', 'Slide up (Default)'), value: 'slide-up' },
  { label: t('横向滑动切页', 'Horizontal slide'), value: 'slide-left' },
  { label: t('缩放聚焦', 'Scale zoom'), value: 'scale' },
  { label: t('模糊景深', 'Blur depth'), value: 'blur' },
  { label: t('立体微倾翻转', '3D tilt flip'), value: 'flip' },
  { label: t('帘幕展开', 'Curtain clip reveal'), value: 'clip-wipe' },
  { label: t('柔和淡入', 'Fade'), value: 'fade' },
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
        { id: 'a', label: t('兼容矩阵 · 全量视图', 'Compatibility Matrix · Full') },
        { id: 'b', label: t('构建中心 · 队列中', 'Build Center · Queued') },
        { id: 'c', label: t('产物仓库 · 已签名', 'Artifact Store · Signed') },
      ]
    : [
        { id: 'a', label: t('兼容矩阵', 'Matrix') },
        { id: 'b', label: t('构建中心', 'Builds') },
        { id: 'c', label: t('产物仓库', 'Artifacts') },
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

async function runTextPreview(kind: TextMotionKind, mutate: () => void) {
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
  const layoutActive = motion.settings.layoutEnabled && motion.settings.layoutStyle !== 'none'
  const beforeLayout = layoutActive ? captureLayoutSnapshot(stage) : new Map<HTMLElement, DOMRect>()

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

  const flipAnims = layoutActive && beforeLayout.size
    ? animateLayoutFlip(beforeLayout, motion.settings.layoutDuration, { root: stage })
    : []

  const activeStyle = resolveTextMotionStyle(kind, motion.settings)
  let cancelBatch: (() => void) | null = null
  let maxEnd = flipAnims.length ? motion.settings.layoutDuration : 0

  if (activeStyle !== 'none' && !prefersReducedMotion()) {
    const runner = playTextTransitionBatch(
      textItems,
      activeStyle,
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
  void runTextPreview('locale', () => {
    previewLang.value = previewLang.value === 'zh' ? 'en' : 'zh'
  })
}

function previewContentTextMotion() {
  void runTextPreview('content', () => {
    previewSampleIndex.value = (previewSampleIndex.value + 1) % previewSamples.length
  })
}

function previewNumberMotion() {
  previewMetric.value += Math.floor(Math.random() * 47) + 13
}

function previewIconSwap() {
  iconPreviewIdx.value = (iconPreviewIdx.value + 1) % iconPreviewList.length
}

function previewIconLoading() {
  if (iconPreviewLoading.value) return
  iconPreviewLoading.value = true
  window.clearTimeout(iconLoadingTimer)
  iconLoadingTimer = window.setTimeout(() => {
    iconPreviewLoading.value = false
    iconPreviewIdx.value = (iconPreviewIdx.value + 1) % iconPreviewList.length
  }, 720)
}

function previewThemeTone(event?: MouseEvent) {
  const rect = event ? (event.currentTarget as HTMLElement).getBoundingClientRect() : null
  theme.toggleTone(rect ? { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 } : undefined)
}

function previewThemePalette(event?: MouseEvent) {
  const rect = event ? (event.currentTarget as HTMLElement).getBoundingClientRect() : null
  const idx = PRESETS.findIndex((item) => item.id === theme.palette)
  const next = PRESETS[(idx + 1) % PRESETS.length]
  theme.setAppearance(next.id, theme.tone, rect ? { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 } : undefined)
}

async function previewLayoutMotion() {
  const stage = layoutStageRef.value
  const layoutActive = motion.settings.layoutEnabled && motion.settings.layoutStyle !== 'none'
  const before = stage && layoutActive ? captureLayoutSnapshot(stage) : new Map<HTMLElement, DOMRect>()
  layoutExpanded.value = !layoutExpanded.value
  await nextTick()
  if (stage && layoutActive && before.size) {
    animateLayoutFlip(before, motion.settings.layoutDuration, { root: stage })
  }
}

function previewUiPanelMotion() {
  uiPreviewIndex.value = (uiPreviewIndex.value + 1) % uiPreviewCards.value.length
}

function previewPageMotion() {
  pagePreviewIndex.value = (pagePreviewIndex.value + 1) % pageDemoCards.value.length
}

function pickPace(pace: Exclude<MotionPace, 'custom'>) {
  motion.applyPace(pace)
  customGlobalMs.value = motion.settings.textDuration
  const meta = pacePresets.value.find((item) => item.id === pace)
  toast.show(t(`已全局应用动效节奏：${meta?.label || pace}`, `Applied global motion pace: ${meta?.label || pace}`))
  previewContentTextMotion()
  previewIconSwap()
  void previewLayoutMotion()
}

function onGlobalTextStyleChange(val: string | number) {
  motion.update({ globalTextStyle: val as GlobalTextMotionStyle })
  scheduleSelectPreview(() => {
    previewContentTextMotion()
    previewNumberMotion()
  })
}

function onLocaleTextStyleChange(val: string | number) {
  motion.update({ localeTextStyle: val as TextMotionStyle })
  scheduleSelectPreview(previewLocaleTextMotion)
}

function onContentTextStyleChange(val: string | number) {
  motion.update({ contentTextStyle: val as TextMotionStyle })
  scheduleSelectPreview(previewContentTextMotion)
}

function onNumberTextStyleChange(val: string | number) {
  motion.update({ numberTextStyle: val as TextMotionStyle })
  scheduleSelectPreview(previewNumberMotion)
}

function onIconStyleChange(val: string | number) {
  motion.update({ iconStyle: val as IconMotionStyle })
  scheduleSelectPreview(previewIconSwap)
}

function onThemeStyleChange(val: string | number) {
  motion.update({ themeStyle: val as ThemeMotionStyle })
  if (val !== 'none') {
    scheduleSelectPreview(() => previewThemePalette())
  }
}

function onLayoutStyleChange(val: string | number) {
  motion.update({ layoutStyle: val as LayoutMotionStyle })
  scheduleSelectPreview(() => { void previewLayoutMotion() })
}

function onUiStyleChange(val: string | number) {
  motion.update({ uiStyle: val as UiMotionStyle })
  scheduleSelectPreview(previewUiPanelMotion)
}

function onPageStyleChange(val: string | number) {
  motion.update({ pageStyle: val as PageMotionStyle })
  scheduleSelectPreview(previewPageMotion)
}

function resetDefaults() {
  motion.reset()
  customGlobalMs.value = motion.settings.textDuration
  toast.show(t('动效配置已恢复默认', 'Motion settings restored to defaults'))
  previewContentTextMotion()
  void previewLayoutMotion()
}

onBeforeUnmount(() => {
  clearTextPreview()
  window.clearTimeout(iconLoadingTimer)
  window.clearTimeout(selectPreviewTimer)
})
</script>

<template>
  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('动效配置中心', 'Motion studio') }}</h2>
        <span class="wl-section-sub">{{ t('选择全局动效节奏或任意动效样式将即时自动预览，所有滑条均平滑过渡并对齐排版。', 'Selecting any pace preset or transition style previews immediately with smoothly animated sliders.') }}</span>
      </div>
      <WlButton variant="text" size="sm" icon="reset" @click="resetDefaults">{{ t('恢复默认', 'Reset defaults') }}</WlButton>
    </div>

    <!-- 0. Global Motion Pace Preset -->
    <div class="wl-motion-panel">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h3 class="wl-form-section-title">{{ t('全局动效时长节奏（一键应用）', 'Global motion pace (applies everywhere)') }}</h3>
          <span class="wl-section-sub">{{ t('点击即可全局同步所有文本、图标、主题、布局、组件与页面时长，下方滑条平滑过渡并自动演示。', 'Applies harmonized timings globally; all sliders glide smoothly and trigger live previews.') }}</span>
        </div>
        <Transition name="wl-pill-pop">
          <WlBadge v-if="motion.settings.pace === 'custom'" variant="info">{{ t('自定义时长', 'Custom durations') }}</WlBadge>
        </Transition>
      </div>

      <div class="wl-pace-grid" role="group" :aria-label="t('全局动效节奏', 'Global motion pace')">
        <button
          v-for="preset in pacePresets"
          :key="preset.id"
          type="button"
          class="wl-pace-card"
          :class="{ 'is-active': motion.settings.pace === preset.id }"
          :aria-pressed="motion.settings.pace === preset.id"
          @click="pickPace(preset.id)"
        >
          <span class="wl-pace-name">{{ preset.label }}</span>
          <span class="wl-pace-desc">{{ preset.desc }}</span>
        </button>
      </div>

      <div class="wl-pace-custom-row">
        <span class="wl-field-label">{{ t('自定义全局基准时长（自动按比例应用到全部动效）', 'Custom global base duration (scales all motions proportionally)') }}</span>
        <div class="wl-row-nowrap">
          <input
            class="wl-motion-ms-input wl-mono"
            type="number"
            min="120"
            max="920"
            step="10"
            :value="customGlobalMs"
            :aria-label="t('自定义全局基准时长（毫秒）', 'Custom global base duration (ms)')"
            @change="applyCustomGlobalDuration(Number(($event.target as HTMLInputElement).value))"
          />
          <span class="wl-section-sub wl-mono">ms</span>
          <WlButton variant="outlined" size="sm" @click="applyCustomGlobalDuration(customGlobalMs)">
            {{ t('全局应用', 'Apply all') }}
          </WlButton>
        </div>
      </div>
    </div>

    <!-- 1. Text transition -->
    <div class="wl-motion-panel">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h3 class="wl-form-section-title">{{ t('1. 文本动效（语言切换 · 动态文案 · 数值变化）', '1. Text motion (Locale · Content · Numbers)') }}</h3>
          <span class="wl-section-sub">{{ t('支持 10 种过渡效果；可分别配置语言、文案与数值动效，或用「全局文本动效」统一控制。', '10 styles available; customize locale, content, and number transitions separately or lock all three globally.') }}</span>
        </div>
        <div class="wl-btn-row-tight">
          <WlButton variant="outlined" size="sm" icon="sparkles" @click="previewContentTextMotion">{{ t('预览文案', 'Preview copy') }}</WlButton>
          <WlButton variant="outlined" size="sm" icon="gauge" @click="previewNumberMotion">{{ t('预览数值', 'Preview number') }}</WlButton>
          <WlButton variant="tonal" size="sm" icon="globe" @click="previewLocaleTextMotion">{{ t('预览语言', 'Preview locale') }}</WlButton>
        </div>
      </div>

      <div class="wl-form-grid">
        <div class="wl-field">
          <label class="wl-field-label">{{ t('全局文本动效（设置后统一接管以下三项）', 'Global text override (locks all three below)') }}</label>
          <WlSelect
            :model-value="motion.settings.globalTextStyle"
            :options="globalTextStyleOptions"
            :aria-label="t('全局文本动效', 'Global text motion')"
            @update:model-value="onGlobalTextStyleChange"
          />
        </div>
        <div class="wl-field">
          <div class="wl-spread">
            <label class="wl-field-label">{{ t('文本动效时长', 'Text duration') }}</label>
            <label class="wl-motion-ms-wrap">
              <input
                class="wl-motion-ms-input wl-mono"
                type="number"
                min="140"
                max="920"
                step="10"
                :value="motion.settings.textDuration"
                :aria-label="t('输入文本动效时长', 'Enter text duration')"
                @change="motion.update({ textDuration: Number(($event.target as HTMLInputElement).value) })"
              />
              <span class="wl-motion-value wl-mono">ms</span>
            </label>
          </div>
          <WlSlider
            :model-value="motion.settings.textDuration"
            :min="140"
            :max="920"
            :step="20"
            :aria-label="t('文本动效时长', 'Text motion duration')"
            @update:model-value="motion.update({ textDuration: $event })"
          />
        </div>
      </div>

      <div class="wl-motion-split-grid" :class="{ 'is-overridden': globalTextLocked }">
        <div class="wl-motion-split-card">
          <div class="wl-spread">
            <label class="wl-field-label">{{ t('语言切换文本动效', 'Locale switch text') }}</label>
            <WlSwitch
              :model-value="motion.settings.textApplyToLocale"
              :aria-label="t('启用语言切换文本动效', 'Enable locale text motion')"
              @update:model-value="motion.update({ textApplyToLocale: $event })"
            />
          </div>
          <WlSelect
            :model-value="globalTextLocked ? (motion.settings.globalTextStyle as TextMotionStyle) : motion.settings.localeTextStyle"
            :options="textStyleOptions"
            size="small"
            :disabled="globalTextLocked || !motion.settings.textApplyToLocale"
            :aria-label="t('语言切换文本样式', 'Locale text style')"
            @update:model-value="onLocaleTextStyleChange"
          />
        </div>

        <div class="wl-motion-split-card">
          <div class="wl-spread">
            <label class="wl-field-label">{{ t('动态文案过渡动效', 'Dynamic copy text') }}</label>
            <WlSwitch
              :model-value="motion.settings.textApplyToContent"
              :aria-label="t('启用动态文案动效', 'Enable dynamic copy motion')"
              @update:model-value="motion.update({ textApplyToContent: $event })"
            />
          </div>
          <WlSelect
            :model-value="globalTextLocked ? (motion.settings.globalTextStyle as TextMotionStyle) : motion.settings.contentTextStyle"
            :options="textStyleOptions"
            size="small"
            :disabled="globalTextLocked || !motion.settings.textApplyToContent"
            :aria-label="t('动态文案样式', 'Dynamic copy style')"
            @update:model-value="onContentTextStyleChange"
          />
        </div>

        <div class="wl-motion-split-card">
          <div class="wl-spread">
            <label class="wl-field-label">{{ t('数值变化过渡动效', 'Numeric counter text') }}</label>
            <WlSwitch
              :model-value="motion.settings.textApplyToNumber"
              :aria-label="t('启用数值变化动效', 'Enable number change motion')"
              @update:model-value="motion.update({ textApplyToNumber: $event })"
            />
          </div>
          <WlSelect
            :model-value="globalTextLocked ? (motion.settings.globalTextStyle as TextMotionStyle) : motion.settings.numberTextStyle"
            :options="textStyleOptions"
            size="small"
            :disabled="globalTextLocked || !motion.settings.textApplyToNumber"
            :aria-label="t('数值变化样式', 'Number change style')"
            @update:model-value="onNumberTextStyleChange"
          />
        </div>
      </div>

      <p v-if="globalTextLocked" class="wl-field-hint">
        {{ t('当前已启用「全局文本动效」统一控制，上方三项独立下拉已置灰锁定；切换回「按下方独立配置」即可分别定制。', 'Global text override is active, locking the three individual selectors above; switch back to Custom to configure each separately.') }}
      </p>

      <div ref="textStageRef" class="wl-motion-stage">
        <div class="wl-motion-stage-row">
          <div class="wl-motion-stage-copy">
            <div ref="textSampleRef" class="wl-motion-stage-title">{{ previewCopy.title }}</div>
            <div ref="textSubSampleRef" class="wl-motion-stage-sub">{{ previewCopy.sub }}</div>
          </div>
          <div class="wl-row">
            <WlBadge variant="neutral">
              {{ t('数值', 'Count') }}: <WlTextTransition :text="`${previewMetric} KB`" kind="number" />
            </WlBadge>
            <WlBadge variant="primary">{{ previewCopy.chip }}</WlBadge>
          </div>
        </div>
      </div>
    </div>

    <!-- 2. Icon transition -->
    <div class="wl-motion-panel">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h3 class="wl-form-section-title">{{ t('2. 图标与按钮状态过渡动效', '2. Icon & button state transitions') }}</h3>
          <span class="wl-section-sub">{{ t('作用于按钮图标、加载旋转切换、面包屑图标及状态图标的进入与退场过渡。', 'Applies to button icons, loading spinners, breadcrumb icons, and status glyph swaps.') }}</span>
        </div>
        <div class="wl-btn-row-tight">
          <WlButton variant="outlined" size="sm" :icon="iconPreviewList[iconPreviewIdx]" @click="previewIconSwap">{{ t('切换图标预览', 'Swap icon') }}</WlButton>
          <WlButton variant="tonal" size="sm" icon="save" :loading="iconPreviewLoading" @click="previewIconLoading">
            {{ iconPreviewLoading ? t('保存中…', 'Saving…') : t('预览加载过渡', 'Preview loading') }}
          </WlButton>
        </div>
      </div>

      <div class="wl-form-grid">
        <div class="wl-field">
          <label class="wl-field-label">{{ t('图标过渡样式', 'Icon transition style') }}</label>
          <WlSelect
            :model-value="motion.settings.iconStyle"
            :options="iconStyleOptions"
            :aria-label="t('图标过渡样式', 'Icon transition style')"
            @update:model-value="onIconStyleChange"
          />
        </div>
        <div class="wl-field">
          <div class="wl-spread">
            <label class="wl-field-label">{{ t('图标过渡时长', 'Icon duration') }}</label>
            <label class="wl-motion-ms-wrap">
              <input
                class="wl-motion-ms-input wl-mono"
                type="number"
                min="100"
                max="460"
                step="10"
                :value="motion.settings.iconDuration"
                :disabled="motion.settings.iconStyle === 'none'"
                :aria-label="t('输入图标过渡时长', 'Enter icon duration')"
                @change="motion.update({ iconDuration: Number(($event.target as HTMLInputElement).value) })"
              />
              <span class="wl-motion-value wl-mono">ms</span>
            </label>
          </div>
          <WlSlider
            :model-value="motion.settings.iconDuration"
            :min="100"
            :max="460"
            :step="20"
            :disabled="motion.settings.iconStyle === 'none'"
            :aria-label="t('图标过渡时长', 'Icon transition duration')"
            @update:model-value="motion.update({ iconDuration: $event })"
          />
        </div>
      </div>

      <div class="wl-motion-stage">
        <div class="wl-motion-stage-row">
          <div class="wl-row">
            <span class="wl-kpi-icon" aria-hidden="true">
              <Transition name="wl-icon-swap" mode="out-in">
                <WlIcon :key="iconPreviewList[iconPreviewIdx]" :name="iconPreviewList[iconPreviewIdx]" :size="18" />
              </Transition>
            </span>
            <div class="wl-motion-stage-copy">
              <div class="wl-motion-stage-title">{{ t('图标状态实时预览', 'Live icon swap preview') }}</div>
              <div class="wl-motion-stage-sub">{{ t(`当前图标：${iconPreviewList[iconPreviewIdx]} · 样式：${motion.settings.iconStyle}`, `Active icon: ${iconPreviewList[iconPreviewIdx]} · Style: ${motion.settings.iconStyle}`) }}</div>
            </div>
          </div>
          <WlBadge variant="neutral">{{ motion.settings.iconDuration }} ms</WlBadge>
        </div>
      </div>
    </div>

    <!-- 3. Theme & Day/Night transition -->
    <div class="wl-motion-panel">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h3 class="wl-form-section-title">{{ t('3. 配色与昼夜切换动效', '3. Theme palette & day/night transition') }}</h3>
          <span class="wl-section-sub">{{ t('切换主题配色方案或日间/夜间模式时的全屏视图过渡效果，切换样式即刻演示。', 'Full-viewport reveal animation for palette and light/dark toggles; changing style previews immediately.') }}</span>
        </div>
        <div class="wl-btn-row-tight">
          <WlButton variant="outlined" size="sm" icon="palette" @click="previewThemePalette">{{ t('预览配色切换', 'Preview palette') }}</WlButton>
          <WlButton variant="tonal" size="sm" :icon="theme.tone === 'dark' ? 'sun' : 'moon'" @click="previewThemeTone">{{ t('预览昼夜切换', 'Preview day/night') }}</WlButton>
        </div>
      </div>

      <div class="wl-form-grid">
        <div class="wl-field">
          <label class="wl-field-label">{{ t('主题过渡样式', 'Theme transition style') }}</label>
          <WlSelect
            :model-value="motion.settings.themeStyle"
            :options="themeStyleOptions"
            :aria-label="t('主题过渡样式', 'Theme transition style')"
            @update:model-value="onThemeStyleChange"
          />
        </div>
        <div class="wl-field">
          <div class="wl-spread">
            <label class="wl-field-label">{{ t('主题过渡时长', 'Theme duration') }}</label>
            <label class="wl-motion-ms-wrap">
              <input
                class="wl-motion-ms-input wl-mono"
                type="number"
                min="180"
                max="920"
                step="10"
                :value="motion.settings.themeDuration"
                :disabled="motion.settings.themeStyle === 'none'"
                :aria-label="t('输入主题过渡时长', 'Enter theme duration')"
                @change="motion.update({ themeDuration: Number(($event.target as HTMLInputElement).value) })"
              />
              <span class="wl-motion-value wl-mono">ms</span>
            </label>
          </div>
          <WlSlider
            :model-value="motion.settings.themeDuration"
            :min="180"
            :max="920"
            :step="20"
            :disabled="motion.settings.themeStyle === 'none'"
            :aria-label="t('主题过渡时长', 'Theme transition duration')"
            @update:model-value="motion.update({ themeDuration: $event })"
          />
        </div>
      </div>
    </div>

    <!-- 4. Layout & UI panel transition -->
    <div class="wl-motion-panel">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h3 class="wl-form-section-title">{{ t('4. 布局位移与结果面板过渡动效', '4. Layout FLIP & result panel transitions') }}</h3>
          <span class="wl-section-sub">{{ t('控制元素重排位移、胶囊宽高变化、侧边栏折叠以及查询结果/表格/卡片浮现的过渡曲线。', 'Controls FLIP reflows, pill width/height morphs, sidebar collapse, and query result / card reveals.') }}</span>
        </div>
        <div class="wl-btn-row-tight">
          <WlButton variant="outlined" size="sm" icon="layers" @click="previewUiPanelMotion">{{ t('预览结果浮现', 'Preview result card') }}</WlButton>
          <WlButton variant="tonal" size="sm" icon="play" @click="previewLayoutMotion">{{ t('预览布局位移', 'Preview layout') }}</WlButton>
        </div>
      </div>

      <div class="wl-form-grid">
        <div class="wl-field">
          <label class="wl-field-label">{{ t('布局 FLIP 曲线', 'Layout FLIP style') }}</label>
          <WlSelect
            :model-value="motion.settings.layoutStyle"
            :options="layoutStyleOptions"
            :aria-label="t('布局过渡样式', 'Layout motion style')"
            @update:model-value="onLayoutStyleChange"
          />
        </div>
        <div class="wl-field">
          <div class="wl-spread">
            <label class="wl-field-label">{{ t('布局过渡时长', 'Layout duration') }}</label>
            <label class="wl-motion-ms-wrap">
              <input
                class="wl-motion-ms-input wl-mono"
                type="number"
                min="120"
                max="600"
                step="10"
                :value="motion.settings.layoutDuration"
                :disabled="motion.settings.layoutStyle === 'none'"
                :aria-label="t('输入布局过渡时长', 'Enter layout duration')"
                @change="motion.update({ layoutDuration: Number(($event.target as HTMLInputElement).value) })"
              />
              <span class="wl-motion-value wl-mono">ms</span>
            </label>
          </div>
          <WlSlider
            :model-value="motion.settings.layoutDuration"
            :min="120"
            :max="600"
            :step="20"
            :disabled="motion.settings.layoutStyle === 'none'"
            :aria-label="t('布局过渡时长', 'Layout motion duration')"
            @update:model-value="motion.update({ layoutDuration: $event })"
          />
        </div>
        <div class="wl-field">
          <label class="wl-field-label">{{ t('结果卡片 / 组件浮现样式', 'Result panel / UI reveal style') }}</label>
          <WlSelect
            :model-value="motion.settings.uiStyle"
            :options="uiStyleOptions"
            :aria-label="t('组件过渡样式', 'UI panel motion style')"
            @update:model-value="onUiStyleChange"
          />
        </div>
        <div class="wl-field">
          <div class="wl-spread">
            <label class="wl-field-label">{{ t('组件浮现时长', 'UI reveal duration') }}</label>
            <label class="wl-motion-ms-wrap">
              <input
                class="wl-motion-ms-input wl-mono"
                type="number"
                min="100"
                max="520"
                step="10"
                :value="motion.settings.uiDuration"
                :disabled="motion.settings.uiStyle === 'none'"
                :aria-label="t('输入组件浮现时长', 'Enter UI duration')"
                @change="motion.update({ uiDuration: Number(($event.target as HTMLInputElement).value) })"
              />
              <span class="wl-motion-value wl-mono">ms</span>
            </label>
          </div>
          <WlSlider
            :model-value="motion.settings.uiDuration"
            :min="100"
            :max="520"
            :step="20"
            :disabled="motion.settings.uiStyle === 'none'"
            :aria-label="t('组件浮现时长', 'UI reveal duration')"
            @update:model-value="motion.update({ uiDuration: $event })"
          />
        </div>
      </div>

      <div ref="layoutStageRef" class="wl-motion-stage">
        <div class="wl-motion-layout-demo" :class="{ 'is-shifted': layoutExpanded }">
          <span v-for="item in layoutDemoItems" :key="item.id" class="wl-badge wl-badge-neutral wl-motion-demo-pill">
            {{ item.label }}
          </span>
          <span class="wl-badge wl-badge-primary wl-motion-demo-pill">
            {{ layoutExpanded ? t('展开布局', 'Expanded') : t('紧凑布局', 'Compact') }}
          </span>
        </div>
      </div>

      <div class="wl-motion-stage wl-motion-page-stage">
        <Transition name="wl-panel" mode="out-in">
          <div :key="uiPreviewCards[uiPreviewIndex].key" class="wl-spread" style="width: 100%;">
            <span class="wl-motion-stage-sub">{{ uiPreviewCards[uiPreviewIndex].text }}</span>
            <WlBadge :variant="uiPreviewCards[uiPreviewIndex].variant" dot>{{ uiPreviewCards[uiPreviewIndex].badge }}</WlBadge>
          </div>
        </Transition>
      </div>
    </div>

    <!-- 5. Page transition -->
    <div class="wl-motion-panel">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h3 class="wl-form-section-title">{{ t('5. 页面路由过渡动效', '5. Page route transitions') }}</h3>
          <span class="wl-section-sub">{{ t('主导航切换页面时的离场与入场效果，共 7 种风格可选。', 'Exit and enter transition across main routes with 7 selectable styles.') }}</span>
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
            @update:model-value="onPageStyleChange"
          />
        </div>
        <div class="wl-field">
          <div class="wl-spread">
            <label class="wl-field-label">{{ t('页面过渡时长', 'Page duration') }}</label>
            <label class="wl-motion-ms-wrap">
              <input
                class="wl-motion-ms-input wl-mono"
                type="number"
                min="120"
                max="600"
                step="10"
                :value="motion.settings.pageDuration"
                :disabled="motion.settings.pageStyle === 'none'"
                :aria-label="t('输入页面过渡时长', 'Enter page duration')"
                @change="motion.update({ pageDuration: Number(($event.target as HTMLInputElement).value) })"
              />
              <span class="wl-motion-value wl-mono">ms</span>
            </label>
          </div>
          <WlSlider
            :model-value="motion.settings.pageDuration"
            :min="120"
            :max="600"
            :step="20"
            :disabled="motion.settings.pageStyle === 'none'"
            :aria-label="t('页面过渡时长', 'Page transition duration')"
            @update:model-value="motion.update({ pageDuration: $event })"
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
