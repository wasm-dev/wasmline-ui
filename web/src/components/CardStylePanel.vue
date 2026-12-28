<script setup lang="ts">
import { computed, ref } from 'vue'
import { WlBadge, WlButton, WlIcon } from './ui'
import {
  DEFAULT_CARD_STYLE,
  OPTICAL_CARD_STYLES,
  useThemeStore,
  type CardStyleId,
} from '../stores/theme'
import { locale, t } from '../i18n'

type StageBg = 'aurora' | 'sunset' | 'grid'

const theme = useThemeStore()
const stageBg = ref<StageBg>('aurora')

const activeMeta = computed(() => theme.cardStyleMeta(theme.cardStyle))

const stageOptions = computed<{ id: StageBg; label: string }[]>(() => [
  { id: 'aurora', label: t('极光夜幕', 'Aurora') },
  { id: 'sunset', label: t('暖阳晚霞', 'Sunset') },
  { id: 'grid', label: t('高对比网格', 'Grid') },
])

function pickCardStyle(id: CardStyleId, event?: MouseEvent) {
  const el = event?.currentTarget as HTMLElement | null
  const rect = el?.getBoundingClientRect()
  const origin = rect ? { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 } : undefined
  theme.setCardStyle(id, origin)
}
</script>

<template>
  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <div class="wl-row">
          <h2 class="wl-section-title">{{ t('卡片材质与光学样式', 'Card surface & optical glass') }}</h2>
          <WlBadge variant="primary">
            {{ locale === 'en' ? activeMeta.en : `${activeMeta.zh} · ${activeMeta.en}` }}
          </WlBadge>
        </div>
        <span class="wl-section-sub">
          {{ t('导航栏、顶部栏、侧边页签与内容卡片默认采用柔和通透磨砂玻璃；可在默认磨砂与 9 种明暗正交的光学玻璃材质间实时预览和切换。', 'Sidebar, topbar, vertical tab rails, and cards use refined frosted glass by default; preview and switch across 9 light/dark-compatible optical glass materials globally.') }}
        </span>
      </div>
      <div class="wl-row">
        <div class="wl-seg-control" role="group" :aria-label="t('预览背景切换', 'Preview backdrop')">
          <button
            v-for="bg in stageOptions"
            :key="bg.id"
            type="button"
            class="wl-seg-btn"
            :class="{ 'is-active': stageBg === bg.id }"
            :aria-pressed="stageBg === bg.id"
            @click="stageBg = bg.id"
          >
            {{ bg.label }}
          </button>
        </div>
        <WlButton
          v-if="theme.cardStyle !== 'default'"
          variant="text"
          size="sm"
          icon="reset"
          @click="pickCardStyle('default', $event)"
        >
          {{ t('恢复默认', 'Reset') }}
        </WlButton>
      </div>
    </div>

    <button
      type="button"
      class="wl-card-style-default-bar"
      :class="{ 'is-selected': theme.cardStyle === 'default' }"
      :aria-pressed="theme.cardStyle === 'default'"
      @click="pickCardStyle('default', $event)"
    >
      <div class="wl-card-style-default-main">
        <div class="wl-card-style-default-head">
          <span class="wl-badge wl-badge-neutral">{{ DEFAULT_CARD_STYLE.code }}</span>
          <span class="wl-card-style-default-title">
            {{ locale === 'en' ? DEFAULT_CARD_STYLE.en : `${DEFAULT_CARD_STYLE.zh} · ${DEFAULT_CARD_STYLE.en}` }}
          </span>
          <span class="wl-section-sub">{{ locale === 'en' ? DEFAULT_CARD_STYLE.tagEn : DEFAULT_CARD_STYLE.tagZh }}</span>
        </div>
        <span class="wl-section-sub">{{ locale === 'en' ? DEFAULT_CARD_STYLE.descEn : DEFAULT_CARD_STYLE.descZh }}</span>
      </div>
      <span class="wl-palette-card-check" :style="{ opacity: theme.cardStyle === 'default' ? 1 : 0, transform: theme.cardStyle === 'default' ? 'scale(1)' : 'scale(0.5)' }" aria-hidden="true">
        <WlIcon name="check" :size="12" />
      </span>
    </button>

    <div class="wl-card-style-stage" :data-stage-bg="stageBg">
      <div class="wl-card-style-grid" role="group" :aria-label="t('光学玻璃卡片样式', 'Optical glass card styles')">
        <button
          v-for="item in OPTICAL_CARD_STYLES"
          :key="item.id"
          type="button"
          class="wl-glass-card"
          :class="[`is-glass-${item.id}`, { 'is-selected': theme.cardStyle === item.id }]"
          :aria-pressed="theme.cardStyle === item.id"
          @click="pickCardStyle(item.id, $event)"
        >
          <div class="wl-glass-card-top">
            <span class="wl-glass-badge">{{ item.code }}</span>
            <div class="wl-glass-card-top-right">
              <span class="wl-glass-tag">{{ locale === 'en' ? item.tagEn : item.tagZh }}</span>
              <span class="wl-glass-check" aria-hidden="true">
                <WlIcon name="check" :size="12" />
              </span>
            </div>
          </div>
          <div class="wl-glass-title">{{ locale === 'en' ? item.en : item.zh }}</div>
          <div class="wl-glass-desc">{{ locale === 'en' ? item.descEn : item.descZh }}</div>
          <div class="wl-glass-sample-row">
            <span class="wl-glass-sample-dot" aria-hidden="true"></span>
            <div class="wl-glass-sample-text">
              <div class="wl-glass-sample-title">{{ locale === 'en' ? item.sampleTitleEn : item.sampleTitleZh }}</div>
              <div class="wl-glass-sample-sub">{{ locale === 'en' ? item.sampleSubEn : item.sampleSubZh }}</div>
            </div>
            <span class="wl-glass-sample-val">{{ locale === 'en' ? item.sampleValEn : item.sampleValZh }}</span>
          </div>
          <div class="wl-glass-meta">
            <span>{{ item.spec }}</span>
            <span>{{ theme.cardStyle === item.id ? t('已启用', 'Active') : t('点击切换', 'Apply') }}</span>
          </div>
        </button>
      </div>
    </div>
  </section>
</template>
