<script setup lang="ts">
import { computed } from 'vue'
import { WlBadge, WlButton, WlDialog, WlIcon, WlSkeleton } from './ui'
import { useClipboard } from '../composables/useClipboard'
import { useUpdateStore } from '../stores/update'
import { formatBytes, formatTime } from '../utils/format'
import { locale, t } from '../i18n'

interface InlineSegment {
  kind: 'text' | 'bold' | 'code'
  value: string
}

interface NotesBlock {
  kind: 'heading' | 'bullet' | 'paragraph'
  level?: number
  segments: InlineSegment[]
}

const update = useUpdateStore()
const copy = useClipboard()

function parseLocaleSections(raw: string): Record<string, string> {
  const markerPattern = /<!--\s*lang:([a-zA-Z0-9_-]+)\s*-->/g
  const matches: Array<{ lang: string; start: number; end: number }> = []
  let match: RegExpExecArray | null = markerPattern.exec(raw)
  while (match) {
    matches.push({
      lang: match[1].toLowerCase(),
      start: match.index,
      end: match.index + match[0].length,
    })
    match = markerPattern.exec(raw)
  }
  if (!matches.length) return {}

  const sections: Record<string, string> = {}
  for (let i = 0; i < matches.length; i++) {
    const current = matches[i]
    const nextStart = i + 1 < matches.length ? matches[i + 1].start : raw.length
    const body = raw.slice(current.end, nextStart).trim()
    if (body) sections[current.lang] = body
  }
  return sections
}

function selectLanguageMarkdown(raw: string): string {
  const trimmed = raw.trim()
  if (!trimmed) return ''
  const sections = parseLocaleSections(trimmed)
  const langs = Object.keys(sections)
  if (!langs.length) return trimmed
  const preferred = locale.value === 'zh' ? ['zh', 'zh-cn', 'en'] : ['en', 'zh', 'zh-cn']
  for (const candidate of preferred) {
    if (sections[candidate]) return sections[candidate]
  }
  return sections[langs[0]] || trimmed
}

function parseInline(text: string): InlineSegment[] {
  const segments: InlineSegment[] = []
  const pattern = /(`[^`]+`|\*\*[^*]+\*\*)/g
  let cursor = 0
  let match: RegExpExecArray | null = pattern.exec(text)
  while (match) {
    if (match.index > cursor) {
      segments.push({ kind: 'text', value: text.slice(cursor, match.index) })
    }
    const token = match[0]
    if (token.startsWith('`') && token.endsWith('`')) {
      segments.push({ kind: 'code', value: token.slice(1, -1) })
    } else if (token.startsWith('**') && token.endsWith('**')) {
      segments.push({ kind: 'bold', value: token.slice(2, -2) })
    }
    cursor = match.index + token.length
    match = pattern.exec(text)
  }
  if (cursor < text.length) {
    segments.push({ kind: 'text', value: text.slice(cursor) })
  }
  return segments
}

function parseMarkdownBlocks(raw: string): NotesBlock[] {
  const effective = selectLanguageMarkdown(raw)
  if (!effective) return []
  const blocks: NotesBlock[] = []
  for (const line of effective.split(/\r?\n/)) {
    const trimmed = line.trim()
    if (!trimmed || trimmed.startsWith('<!--')) continue
    const headingMatch = /^(#{1,4})\s+(.+)$/.exec(trimmed)
    if (headingMatch) {
      blocks.push({ kind: 'heading', level: headingMatch[1].length, segments: parseInline(headingMatch[2]) })
      continue
    }
    const bulletMatch = /^[-*•]\s+(.+)$/.exec(trimmed)
    if (bulletMatch) {
      blocks.push({ kind: 'bullet', segments: parseInline(bulletMatch[1]) })
      continue
    }
    blocks.push({ kind: 'paragraph', segments: parseInline(trimmed) })
  }
  return blocks
}

const parsedNotes = computed<NotesBlock[]>(() => parseMarkdownBlocks(update.info?.releaseNotes || ''))

const parsedHistory = computed(() =>
  update.history.map((entry) => ({
    ...entry,
    blocks: parseMarkdownBlocks(entry.body),
    isCurrent: entry.version === update.appVersion,
  })),
)

const dialogTitle = computed(() => {
  if (update.dialogTab === 'history') return t('版本更新历史', 'Release history')
  return update.info?.updateAvailable ? t('发现新版本', 'Update available') : t('版本更新说明', 'Release notes')
})

const taskPercent = computed(() => {
  const pct = update.task?.percent
  if (typeof pct === 'number' && Number.isFinite(pct)) return Math.max(0, Math.min(100, pct))
  return 0
})

const taskStageLabel = computed(() => {
  const status = update.task?.status
  if (status === 'starting') return t('正在准备下载…', 'Preparing download…')
  if (status === 'downloading') return t('正在下载更新包…', 'Downloading update package…')
  if (status === 'verifying') return t('正在校验 SHA-256 摘要…', 'Verifying SHA-256 checksum…')
  if (status === 'installing') return t('正在替换安装二进制…', 'Installing updated binary…')
  if (status === 'restarting') return t('安装完成，正在重启服务…', 'Installed; restarting server…')
  if (status === 'cancelled') return t('下载已取消', 'Download cancelled')
  if (status === 'failed') return t('更新失败', 'Update failed')
  return ''
})

const primaryActionLabel = computed(() => {
  if (!update.info) return ''
  if (update.restarting) return t('正在重启服务…', 'Restarting server…')
  if (update.isDownloading || update.applying) return t('下载更新中…', 'Updating…')
  if (update.needsUserMigration) {
    return t(`迁移并更新到 v${update.info.latestVersion}`, `Migrate & update to v${update.info.latestVersion}`)
  }
  return t(`立即更新到 v${update.info.latestVersion}`, `Update to v${update.info.latestVersion}`)
})
</script>

<template>
  <WlDialog
    :open="update.dialogOpen"
    :title="dialogTitle"
    :icon="update.dialogTab === 'history' ? 'book' : 'arrow-up'"
    large
    @close="update.closeDialog"
  >
    <!-- Switch between Latest Update & Full Release History -->
    <div v-if="update.info" class="wl-spread">
      <div
        class="wl-batch-toggle"
        :class="{ 'is-all': update.dialogTab === 'latest', 'is-none': update.dialogTab === 'history' }"
        role="tablist"
        :aria-label="t('更新视图切换', 'Release view switch')"
      >
        <span class="wl-batch-toggle-thumb" aria-hidden="true"></span>
        <button
          type="button"
          role="tab"
          class="wl-batch-toggle-btn"
          :class="{ 'is-active': update.dialogTab === 'latest' }"
          :aria-selected="update.dialogTab === 'latest'"
          @click="update.dialogTab = 'latest'"
        >
          <WlIcon name="arrow-up" :size="13" />
          <span>{{ t('本次更新', 'Latest update') }}</span>
        </button>
        <button
          type="button"
          role="tab"
          class="wl-batch-toggle-btn"
          :class="{ 'is-active': update.dialogTab === 'history' }"
          :aria-selected="update.dialogTab === 'history'"
          @click="update.dialogTab = 'history'; update.loadHistory()"
        >
          <WlIcon name="clock" :size="13" />
          <span>{{ t('全部版本历史', 'Version history') }}</span>
        </button>
      </div>
      <WlBadge variant="neutral">v{{ update.appVersion }}</WlBadge>
    </div>

    <Transition name="wl-panel" mode="out-in">
      <!-- Tab 1: Latest Update -->
      <div v-if="update.dialogTab === 'latest' && update.info" key="tab-latest" class="wl-stack">
        <div class="wl-update-banner">
          <div class="wl-update-versions">
            <WlBadge variant="neutral">v{{ update.info.currentVersion }}</WlBadge>
            <WlIcon name="arrow-right" :size="15" />
            <WlBadge variant="primary" dot>v{{ update.info.latestVersion }}</WlBadge>
          </div>
          <span v-if="update.info.publishedAt" class="wl-section-sub">{{ formatTime(update.info.publishedAt) }}</span>
        </div>

        <Transition name="wl-panel">
          <div v-if="update.task && update.task.status !== 'idle'" class="wl-update-progress-card">
            <div class="wl-spread">
              <div class="wl-row">
                <span v-if="update.isDownloading || update.restarting" class="wl-spinner" aria-hidden="true"></span>
                <strong class="wl-cleanup-title">{{ taskStageLabel }}</strong>
              </div>
              <span class="wl-mono wl-motion-value">{{ taskPercent.toFixed(1) }}%</span>
            </div>
            <div class="wl-progress-track">
              <span class="wl-progress-fill" :style="{ width: `${taskPercent}%` }"></span>
            </div>
            <div class="wl-spread wl-section-sub wl-mono">
              <span>
                {{ formatBytes(update.task.downloadedBytes) }}
                <template v-if="update.task.totalBytes"> / {{ formatBytes(update.task.totalBytes) }}</template>
              </span>
              <span v-if="update.task.speedBytesPerSec > 0">{{ formatBytes(update.task.speedBytesPerSec) }}/s</span>
            </div>
          </div>
        </Transition>

        <div class="wl-update-notes-card">
          <div class="wl-update-notes-head">
            <span class="wl-form-section-title">{{ t('本次更新内容', 'Release notes') }}</span>
            <span class="wl-section-sub wl-mono">{{ update.info.tagName }}</span>
          </div>
          <div v-if="parsedNotes.length" class="wl-update-notes-body">
            <template v-for="(block, index) in parsedNotes" :key="index">
              <h4 v-if="block.kind === 'heading'" class="wl-notes-heading">
                <template v-for="(seg, si) in block.segments" :key="si">
                  <strong v-if="seg.kind === 'bold'">{{ seg.value }}</strong>
                  <code v-else-if="seg.kind === 'code'">{{ seg.value }}</code>
                  <template v-else>{{ seg.value }}</template>
                </template>
              </h4>
              <div v-else-if="block.kind === 'bullet'" class="wl-notes-bullet">
                <span class="wl-notes-dot" aria-hidden="true"></span>
                <span>
                  <template v-for="(seg, si) in block.segments" :key="si">
                    <strong v-if="seg.kind === 'bold'">{{ seg.value }}</strong>
                    <code v-else-if="seg.kind === 'code'">{{ seg.value }}</code>
                    <template v-else>{{ seg.value }}</template>
                  </template>
                </span>
              </div>
              <p v-else class="wl-notes-para">
                <template v-for="(seg, si) in block.segments" :key="si">
                  <strong v-if="seg.kind === 'bold'">{{ seg.value }}</strong>
                  <code v-else-if="seg.kind === 'code'">{{ seg.value }}</code>
                  <template v-else>{{ seg.value }}</template>
                </template>
              </p>
            </template>
          </div>
          <p v-else class="wl-section-sub">
            {{ t('该 Release 未附带更新摘要，可前往 GitHub 查看完整变更。', 'No release summary was attached; open GitHub Release for full details.') }}
          </p>
        </div>

        <dl class="wl-kv wl-update-meta">
          <dt>{{ t('目标资产', 'Asset') }}</dt>
          <dd class="wl-mono">{{ update.info.assetName }}<template v-if="update.info.assetSize"> · {{ formatBytes(update.info.assetSize) }}</template></dd>
          <dt>{{ t('当前安装位置', 'Current binary') }}</dt>
          <dd class="wl-mono">{{ update.info.installPath }}</dd>
        </dl>

        <div v-if="update.needsUserMigration" class="wl-info-box">
          {{
            t(
              `当前运行于只读系统目录（${update.info.installPath}）。点击下方更新按钮即可直接在线下载安装到用户目录（${update.info.suggestedUserPath}），同步后台服务并自动重启切换；如需命令行迁移可复制：`,
              `Currently running from a read-only system path (${update.info.installPath}). Click Update below to download directly into ${update.info.suggestedUserPath}, sync your user daemon, and restart automatically — or use the CLI command:`,
            )
          }}
          <div class="wl-row" style="margin-top: 8px;">
            <code class="wl-mono">{{ update.migrateCommand }}</code>
            <WlButton variant="outlined" size="sm" icon="copy" @click="copy(update.migrateCommand, t('迁移命令', 'Migration command'))">{{ t('复制命令', 'Copy command') }}</WlButton>
          </div>
        </div>

        <p v-if="update.error" class="wl-field-error" role="alert">{{ update.error }}</p>
      </div>

      <!-- Tab 2: Full Bundled Version History -->
      <div v-else key="tab-history" class="wl-update-notes-card wl-history-scroll">
        <WlSkeleton v-if="update.historyLoading && !parsedHistory.length" variant="card" :count="3" />
        <template v-else-if="parsedHistory.length">
          <article v-for="release in parsedHistory" :key="release.tagName" class="wl-history-entry">
            <div class="wl-spread">
              <div class="wl-row">
                <strong class="wl-section-title wl-mono">{{ release.tagName }}</strong>
                <WlBadge v-if="release.isCurrent" variant="primary" dot>{{ t('当前版本', 'Current') }}</WlBadge>
              </div>
              <WlButton
                variant="text"
                size="sm"
                icon="external"
                :href="`https://github.com/wasm-dev/wasmline-ui/releases/tag/${release.tagName}`"
                target="_blank"
              >
                Release
              </WlButton>
            </div>
            <div class="wl-update-notes-body">
              <template v-for="(block, index) in release.blocks" :key="index">
                <h4 v-if="block.kind === 'heading'" class="wl-notes-heading">
                  <template v-for="(seg, si) in block.segments" :key="si">
                    <strong v-if="seg.kind === 'bold'">{{ seg.value }}</strong>
                    <code v-else-if="seg.kind === 'code'">{{ seg.value }}</code>
                    <template v-else>{{ seg.value }}</template>
                  </template>
                </h4>
                <div v-else-if="block.kind === 'bullet'" class="wl-notes-bullet">
                  <span class="wl-notes-dot" aria-hidden="true"></span>
                  <span>
                    <template v-for="(seg, si) in block.segments" :key="si">
                      <strong v-if="seg.kind === 'bold'">{{ seg.value }}</strong>
                      <code v-else-if="seg.kind === 'code'">{{ seg.value }}</code>
                      <template v-else>{{ seg.value }}</template>
                    </template>
                  </span>
                </div>
                <p v-else class="wl-notes-para">
                  <template v-for="(seg, si) in block.segments" :key="si">
                    <strong v-if="seg.kind === 'bold'">{{ seg.value }}</strong>
                    <code v-else-if="seg.kind === 'code'">{{ seg.value }}</code>
                    <template v-else>{{ seg.value }}</template>
                  </template>
                </p>
              </template>
            </div>
          </article>
        </template>
        <p v-else class="wl-section-sub">{{ t('暂未加载到版本更新历史，可前往 GitHub Releases 查看。', 'No version history loaded yet; view full releases on GitHub.') }}</p>
      </div>
    </Transition>

    <template #footer>
      <div class="wl-spread" style="width: 100%;">
        <WlButton
          variant="text"
          size="sm"
          icon="external"
          :href="update.info?.releaseUrl || 'https://github.com/wasm-dev/wasmline-ui/releases'"
          target="_blank"
        >
          GitHub Releases
        </WlButton>
        <div class="wl-btn-row">
          <template v-if="update.dialogTab === 'latest' && (update.isDownloading || update.restarting)">
            <WlButton
              v-if="update.canCancelDownload"
              variant="danger"
              size="sm"
              icon="close"
              :loading="update.cancelling"
              @click="update.cancelUpdate"
            >
              {{ t('取消下载', 'Cancel download') }}
            </WlButton>
            <WlButton variant="tonal" size="sm" @click="update.minimizeToBackground">
              {{ t('放到后台更新', 'Run in background') }}
            </WlButton>
          </template>
          <template v-else-if="update.dialogTab === 'latest' && update.canOnlineUpdate && update.info">
            <WlButton variant="outlined" @click="update.closeDialog">
              {{ t('稍后更新', 'Later') }}
            </WlButton>
            <WlButton variant="primary" icon="download" @click="update.applyUpdate">
              {{ primaryActionLabel }}
            </WlButton>
          </template>
          <WlButton v-else variant="primary" @click="update.closeDialog">
            {{ t('关闭', 'Close') }}
          </WlButton>
        </div>
      </div>
    </template>
  </WlDialog>
</template>
