<script setup lang="ts">
import { computed } from 'vue'
import { WlBadge, WlButton, WlDialog, WlIcon } from './ui'
import { useAboutStore } from '../stores/about'
import { useUpdateStore } from '../stores/update'
import { t } from '../i18n'

const about = useAboutStore()
const update = useUpdateStore()
const brandIconUrl = `${import.meta.env.BASE_URL}brand-icon.png`

interface AboutLink {
  id: string
  icon: string
  title: string
  desc: string
  href: string
}

const links = computed<AboutLink[]>(() => [
  {
    id: 'repo',
    icon: 'github',
    title: t('wasmline-ui GitHub 仓库', 'wasmline-ui GitHub Repository'),
    desc: t('查看项目源码、提交记录与构建脚本', 'Browse source code, commits, and build scripts'),
    href: 'https://github.com/wasm-dev/wasmline-ui',
  },
  {
    id: 'wasmline-docs',
    icon: 'book',
    title: t('Wasmline 文档与核心项目', 'Wasmline Docs & Core Repository'),
    desc: t('了解 Wasmline 运行时架构、AOT 兼容策略与插件开发指南', 'Runtime architecture, AOT compatibility contract, and plugin docs'),
    href: 'https://github.com/wasm-dev/wasmline',
  },
  {
    id: 'wasmtime',
    icon: 'terminal',
    title: t('Wasmline 定制 Wasmtime 工具链', 'Wasmline Custom Wasmtime Toolchain'),
    desc: t('查看各平台 AOT 编译器发行包与构建配置', 'Compiler toolchain releases and cross-target assets'),
    href: 'https://github.com/wasm-dev/wasmtime',
  },
  {
    id: 'releases',
    icon: 'tag',
    title: t('版本发布与变更日志', 'Releases & Changelogs'),
    desc: t('下载各平台预编译单文件二进制与历史版本说明', 'Prebuilt single-file binaries and release notes'),
    href: 'https://github.com/wasm-dev/wasmline-ui/releases',
  },
])

async function checkUpdatesFromAbout() {
  const result = await update.checkUpdates()
  if (result?.updateAvailable) {
    about.close()
  }
}

function openHistoryFromAbout() {
  about.close()
  update.openHistory()
}
</script>

<template>
  <WlDialog
    :open="about.open"
    :title="t('关于 wasmline-ui', 'About wasmline-ui')"
    icon="info"
    wide
    @close="about.close"
  >
    <div class="wl-about-hero">
      <div class="wl-about-brand">
        <span class="wl-about-mark" aria-hidden="true">
          <img :src="brandIconUrl" alt="" class="wl-brand-mark-img" width="52" height="52" />
        </span>
        <div class="wl-about-title-block">
          <div class="wl-row">
            <h3 class="wl-about-name">wasmline-ui</h3>
            <WlBadge variant="primary" dot>v{{ update.appVersion }}</WlBadge>
            <WlBadge variant="neutral">Apache-2.0</WlBadge>
          </div>
          <p class="wl-about-tagline">
            {{
              t(
                'wasmline 的一体化 AOT 构建、兼容矩阵、manifest.wlm 签名检查与 Wasm 模块分析平台。单个 Rust 可执行文件内嵌 Web 界面、HTTP API 与构建工作线程。',
                'All-in-one AOT build, compatibility matrix, manifest.wlm inspection/signing, and Wasm analysis workbench for wasmline — shipped as a single self-contained Rust binary.',
              )
            }}
          </p>
        </div>
      </div>
    </div>

    <div class="wl-about-meta-grid">
      <div class="wl-about-meta-card">
        <span class="wl-about-meta-icon" aria-hidden="true"><WlIcon name="user" :size="15" /></span>
        <div class="wl-about-meta-body">
          <span class="wl-about-meta-label">{{ t('作者 / 组织', 'Author / Organization') }}</span>
          <span class="wl-about-meta-value">crowforkotlin · wasm-dev</span>
        </div>
      </div>
      <div class="wl-about-meta-card">
        <span class="wl-about-meta-icon" aria-hidden="true"><WlIcon name="scale" :size="15" /></span>
        <div class="wl-about-meta-body">
          <span class="wl-about-meta-label">{{ t('开源协议', 'License') }}</span>
          <span class="wl-about-meta-value">Apache License 2.0</span>
        </div>
      </div>
      <div class="wl-about-meta-card">
        <span class="wl-about-meta-icon" aria-hidden="true"><WlIcon name="code" :size="15" /></span>
        <div class="wl-about-meta-body">
          <span class="wl-about-meta-label">{{ t('技术栈', 'Tech stack') }}</span>
          <span class="wl-about-meta-value">Rust (Axum · SQLite) · Vue 3 · ECharts</span>
        </div>
      </div>
      <div class="wl-about-meta-card">
        <span class="wl-about-meta-icon" aria-hidden="true"><WlIcon name="sparkles" :size="15" /></span>
        <div class="wl-about-meta-body">
          <span class="wl-about-meta-label">{{ t('视觉字体', 'Typography') }}</span>
          <span class="wl-about-meta-value">{{ t('寒蝉半圆体 (ChillRound)', 'ChillRound (寒蝉半圆体)') }}</span>
        </div>
      </div>
    </div>

    <div class="wl-about-links-section">
      <span class="wl-form-section-title">{{ t('相关链接与文档', 'Links & documentation') }}</span>
      <div class="wl-about-links">
        <a
          v-for="item in links"
          :key="item.id"
          :href="item.href"
          target="_blank"
          rel="noopener noreferrer"
          class="wl-about-link-card"
        >
          <span class="wl-about-link-icon" aria-hidden="true"><WlIcon :name="item.icon" :size="18" /></span>
          <span class="wl-about-link-copy">
            <span class="wl-about-link-title">{{ item.title }}</span>
            <span class="wl-about-link-desc">{{ item.desc }}</span>
          </span>
          <span class="wl-about-link-arrow" aria-hidden="true"><WlIcon name="external" :size="15" /></span>
        </a>
      </div>
    </div>

    <template #footer>
      <div class="wl-spread" style="width: 100%;">
        <div class="wl-btn-row-tight">
          <WlButton
            variant="text"
            size="sm"
            icon="refresh"
            :loading="update.checking"
            @click="checkUpdatesFromAbout"
          >
            {{ t('检查更新', 'Check updates') }}
          </WlButton>
          <WlButton
            variant="text"
            size="sm"
            icon="clock"
            @click="openHistoryFromAbout"
          >
            {{ t('更新历史', 'History') }}
          </WlButton>
          <WlButton
            variant="text"
            size="sm"
            icon="bug"
            href="https://github.com/wasm-dev/wasmline-ui/issues"
            target="_blank"
          >
            {{ t('反馈问题', 'Issues') }}
          </WlButton>
        </div>
        <WlButton variant="primary" @click="about.close">{{ t('关闭', 'Close') }}</WlButton>
      </div>
    </template>
  </WlDialog>
</template>
