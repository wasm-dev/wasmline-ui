<script setup lang="ts">
import { computed, ref } from 'vue'
import { WlBadge, WlButton, WlDialog, WlIcon, WlSkeleton } from './ui'
import { useClipboard } from '../composables/useClipboard'
import { useConfirmStore } from '../stores/confirm'
import { getMotionSettings } from '../stores/motion'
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
const confirm = useConfirmStore()
const copy = useClipboard()
const aurUpgradeCommand = computed(() => {
  if (update.info?.packageManagerCommand) return update.info.packageManagerCommand
  const path = update.info?.installPath || ''
  if (path.includes('/Cellar/') || path.startsWith('/opt/homebrew/')) return 'brew upgrade wasmline-ui'
  if (path.startsWith('/usr/bin/') || path.startsWith('/bin/')) return 'yay -Syu wasmline-ui-bin'
  return ''
})
const tabStageRef = ref<HTMLElement | null>(null)
const tabTransitionName = ref<'wl-htab-next' | 'wl-htab-prev'>('wl-htab-next')

function switchDialogTab(next: 'latest' | 'history') {
  if (update.dialogTab === next) return
  tabTransitionName.value = next === 'history' ? 'wl-htab-next' : 'wl-htab-prev'
  update.dialogTab = next
  if (next === 'history') {
    void update.loadHistory()
  }
}

function clearStageHeight() {
  const stage = tabStageRef.value
  if (!stage) return
  stage.style.height = ''
  stage.style.overflow = ''
}

function onTabBeforeLeave() {
  const stage = tabStageRef.value
  if (!stage || !getMotionSettings().layoutEnabled) return
  const h = stage.getBoundingClientRect().height
  if (h > 0) {
    stage.style.height = `${Math.round(h)}px`
    stage.style.overflow = 'hidden'
  }
}

function onTabEnter(el: Element) {
  const stage = tabStageRef.value
  if (!stage || !getMotionSettings().layoutEnabled) return
  const nextHeight = (el as HTMLElement).getBoundingClientRect().height
  if (nextHeight > 0) {
    void stage.offsetHeight
    stage.style.height = `${Math.round(nextHeight)}px`
  }
}

function onProgressEnter(el: Element) {
  const target = el as HTMLElement
  const height = Math.ceil(target.scrollHeight)
  if (height <= 0) return
  target.style.transition = 'none'
  target.style.height = '0px'
  target.style.marginTop = '-12px'
  target.style.opacity = '0'
  target.style.transform = 'translateY(-6px) scale(0.985)'
  target.style.overflow = 'hidden'
  void target.offsetHeight
  target.style.transition = ''
  target.style.height = `${height}px`
  target.style.marginTop = '0px'
  target.style.opacity = '1'
  target.style.transform = 'translateY(0) scale(1)'
}

function onProgressBeforeLeave(el: Element) {
  const target = el as HTMLElement
  const height = Math.ceil(target.scrollHeight)
  if (height <= 0) return
  target.style.transition = 'none'
  target.style.height = `${height}px`
  target.style.marginTop = '0px'
  target.style.opacity = '1'
  target.style.transform = 'translateY(0) scale(1)'
  target.style.overflow = 'hidden'
  void target.offsetHeight
  target.style.transition = ''
}

function onProgressLeave(el: Element) {
  const target = el as HTMLElement
  if (!target.style.height) return
  void target.offsetHeight
  target.style.height = '0px'
  target.style.marginTop = '-12px'
  target.style.opacity = '0'
  target.style.transform = 'translateY(-6px) scale(0.985)'
}

function clearProgressStyle(el: Element) {
  const target = el as HTMLElement
  target.style.transition = ''
  target.style.height = ''
  target.style.marginTop = ''
  target.style.opacity = ''
  target.style.transform = ''
  target.style.overflow = ''
}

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
    return t(`强制在线更新到 v${update.info.latestVersion}`, `Force online update to v${update.info.latestVersion}`)
  }
  return t(`立即更新到 v${update.info.latestVersion}`, `Update to v${update.info.latestVersion}`)
})

async function triggerUpdate() {
  if (!update.info) return
  if (update.needsUserMigration) {
    const ok = await confirm.ask({
      title: t('强制在线更新（将与系统包并存）', 'Force online update (side-by-side install)'),
      message: t(
        `当前程序由系统包管理器安装在 ${update.info.installPath}。强制在线更新会将 v${update.info.latestVersion} 安装到 ${update.info.suggestedUserPath || '~/.local/bin/wasmline-ui'}，同步后台服务并重启切换；原有的 /usr/bin/wasmline-ui 仍会保留，建议后续执行 yay -R wasmline-ui-bin 或仅通过包管理器更新以避免冲突。`,
        `Current binary is managed by the system package manager at ${update.info.installPath}. Forcing an online update installs v${update.info.latestVersion} into ${update.info.suggestedUserPath || '~/.local/bin/wasmline-ui'}, syncs the user daemon, and restarts into it while leaving the system package in place.`,
      ),
      confirmText: t('确认强制更新', 'Force update'),
      cancelText: t('取消', 'Cancel'),
      variant: 'primary',
    })
    if (!ok) return
  }
  await update.applyUpdate()
}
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
          @click="switchDialogTab('latest')"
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
          @click="switchDialogTab('history')"
        >
          <WlIcon name="clock" :size="13" />
          <span>{{ t('全部版本历史', 'Version history') }}</span>
        </button>
      </div>
      <WlBadge variant="neutral">v{{ update.appVersion }}</WlBadge>
    </div>

    <div ref="tabStageRef" class="wl-dialog-tab-stage">
      <Transition
        :name="tabTransitionName"
        mode="out-in"
        @before-leave="onTabBeforeLeave"
        @enter="onTabEnter"
        @after-enter="clearStageHeight"
        @enter-cancelled="clearStageHeight"
        @leave-cancelled="clearStageHeight"
      >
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

        <Transition
          name="wl-expand-card"
          @enter="onProgressEnter"
          @after-enter="clearProgressStyle"
          @enter-cancelled="clearProgressStyle"
          @before-leave="onProgressBeforeLeave"
          @leave="onProgressLeave"
          @after-leave="clearProgressStyle"
          @leave-cancelled="clearProgressStyle"
        >
          <div v-if="update.task && update.task.status !== 'idle'" class="wl-expand-card-wrap">
            <div class="wl-update-progress-card">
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
          </div>
        </Transition>

        <div class="wl-update-notes-card">
          <div class="wl-update-notes-scroll">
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
        </div>

        <dl class="wl-kv wl-update-meta">
          <div class="wl-kv-item is-wide">
            <dt>{{ t('目标资产', 'Asset') }}</dt>
            <dd class="wl-mono">{{ update.info.assetName }}<template v-if="update.info.assetSize"> · {{ formatBytes(update.info.assetSize) }}</template></dd>
          </div>
          <div class="wl-kv-item is-wide">
            <dt>{{ t('当前安装位置', 'Current binary') }}</dt>
            <dd class="wl-mono">{{ update.info.installPath }}</dd>
          </div>
        </dl>

        <div v-if="update.needsUserMigration" class="wl-info-box">
          {{
            t(
              `检测到当前通过系统包管理器（如 AUR / yay）安装于 ${update.info.installPath}。推荐直接通过包管理器升级以避免与用户目录产生双份冲突；若仍需立即在线更新，可点击下方「强制在线更新」将新版本写入 ${update.info.suggestedUserPath} 并重启切换：`,
              `Detected a system package-manager installation at ${update.info.installPath}. Upgrading via your package manager is recommended to avoid duplicate binaries, or use Force online update below to install into ${update.info.suggestedUserPath}:`,
            )
          }}
          <div v-if="aurUpgradeCommand" class="wl-row" style="margin-top: 8px;">
            <code class="wl-mono">{{ aurUpgradeCommand }}</code>
            <WlButton variant="outlined" size="sm" icon="copy" @click="copy(aurUpgradeCommand, t('包管理器升级命令', 'Package upgrade command'))">{{ t('复制升级命令', 'Copy command') }}</WlButton>
          </div>
        </div>

        <p v-if="update.error" class="wl-field-error" role="alert">{{ update.error }}</p>
      </div>

      <!-- Tab 2: Full Bundled Version History -->
      <div v-else key="tab-history" class="wl-update-notes-card wl-history-scroll">
        <div class="wl-update-notes-scroll">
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
      </div>
      </Transition>
    </div>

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
        <Transition name="wl-panel" mode="out-in">
          <div
            :key="update.dialogTab === 'latest' && (update.isDownloading || update.restarting) ? 'dl' : update.dialogTab === 'latest' && update.canOnlineUpdate && update.info ? 'ready' : 'close'"
            class="wl-btn-row"
          >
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
              <WlButton :variant="update.needsUserMigration ? 'tonal' : 'primary'" icon="download" @click="triggerUpdate">
                {{ primaryActionLabel }}
              </WlButton>
            </template>
            <WlButton v-else variant="primary" @click="update.closeDialog">
              {{ t('关闭', 'Close') }}
            </WlButton>
          </div>
        </Transition>
      </div>
    </template>
  </WlDialog>
</template>
