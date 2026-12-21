<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { WlBadge, WlButton, WlDialog, WlIcon } from './ui'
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
const selectedNotesLang = ref<string>('auto')

watch(() => update.info?.tagName, () => {
  selectedNotesLang.value = 'auto'
})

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

const notesSections = computed(() => parseLocaleSections(update.info?.releaseNotes || ''))
const availableNotesLangs = computed(() => Object.keys(notesSections.value))

const activeNotesLang = computed(() => {
  const langs = availableNotesLangs.value
  if (!langs.length) return ''
  if (selectedNotesLang.value !== 'auto' && langs.includes(selectedNotesLang.value)) {
    return selectedNotesLang.value
  }
  const preferred = locale.value === 'zh' ? ['zh', 'zh-cn', 'en'] : ['en', 'zh', 'zh-cn']
  for (const candidate of preferred) {
    if (langs.includes(candidate)) return candidate
  }
  return langs[0]
})

const effectiveReleaseNotes = computed(() => {
  const raw = update.info?.releaseNotes?.trim() || ''
  if (!raw) return ''
  const lang = activeNotesLang.value
  if (lang && notesSections.value[lang]) return notesSections.value[lang]
  return raw
})

function langLabel(code: string): string {
  if (code === 'zh' || code === 'zh-cn') return '中文'
  if (code === 'en') return 'EN'
  return code.toUpperCase()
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

const parsedNotes = computed<NotesBlock[]>(() => {
  const raw = effectiveReleaseNotes.value
  if (!raw) return []
  const blocks: NotesBlock[] = []
  for (const line of raw.split(/\r?\n/)) {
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
})

const primaryActionLabel = computed(() => {
  if (!update.info) return ''
  if (update.restarting) return t('正在重启服务…', 'Restarting server…')
  if (update.applying) return t('正在下载并安装…', 'Downloading & installing…')
  if (update.needsUserMigration) {
    return t(`迁移并更新到 v${update.info.latestVersion}`, `Migrate & update to v${update.info.latestVersion}`)
  }
  return t(`立即更新到 v${update.info.latestVersion}`, `Update to v${update.info.latestVersion}`)
})
</script>

<template>
  <WlDialog
    :open="update.dialogOpen && !!update.info"
    :title="update.info?.updateAvailable ? t('发现新版本', 'Update available') : t('版本更新说明', 'Release notes')"
    icon="arrow-up"
    :persistent="update.applying || update.restarting"
    large
    @close="update.closeDialog"
  >
    <template v-if="update.info">
      <div class="wl-update-banner">
        <div class="wl-update-versions">
          <WlBadge variant="neutral">v{{ update.info.currentVersion }}</WlBadge>
          <WlIcon name="arrow-right" :size="15" />
          <WlBadge variant="primary" dot>v{{ update.info.latestVersion }}</WlBadge>
        </div>
        <span v-if="update.info.publishedAt" class="wl-section-sub">{{ formatTime(update.info.publishedAt) }}</span>
      </div>

      <div class="wl-update-notes-card">
        <div class="wl-update-notes-head">
          <span class="wl-form-section-title">{{ t('本次更新内容（Changelog）', 'What changed (Changelog)') }}</span>
          <div class="wl-row">
            <div v-if="availableNotesLangs.length > 1" class="wl-notes-lang-switch" role="group" :aria-label="t('更新说明语言', 'Release notes language')">
              <button
                v-for="code in availableNotesLangs"
                :key="code"
                type="button"
                class="wl-notes-lang-btn"
                :class="{ 'is-active': activeNotesLang === code }"
                @click="selectedNotesLang = code"
              >
                {{ langLabel(code) }}
              </button>
            </div>
            <span class="wl-section-sub wl-mono">{{ update.info.tagName }}</span>
          </div>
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
            `当前运行于只读系统目录（${update.info.installPath}）。点击下方按钮即可直接在线下载并安装到用户目录（${update.info.suggestedUserPath}），同步后台服务并自动重启至新版本，无需手动终端操作；如需命令行迁移可复制：`,
            `Currently running from a read-only system path (${update.info.installPath}). Click Update below to download directly into ${update.info.suggestedUserPath}, sync your user daemon, and restart automatically — or use the CLI command:`,
          )
        }}
        <div class="wl-row" style="margin-top: 8px;">
          <code class="wl-mono">{{ update.migrateCommand }}</code>
          <WlButton variant="outlined" size="sm" icon="copy" @click="copy(update.migrateCommand, t('迁移命令', 'Migration command'))">{{ t('复制命令', 'Copy command') }}</WlButton>
        </div>
      </div>

      <p v-if="update.error" class="wl-field-error" role="alert">{{ update.error }}</p>
    </template>

    <template #footer>
      <div class="wl-spread" style="width: 100%;">
        <WlButton v-if="update.info?.releaseUrl" variant="text" size="sm" icon="external" :href="update.info.releaseUrl" target="_blank">
          GitHub Release
        </WlButton>
        <span v-else></span>
        <div class="wl-btn-row">
          <WlButton variant="outlined" :disabled="update.applying || update.restarting" @click="update.closeDialog">
            {{ t('稍后更新', 'Later') }}
          </WlButton>
          <WlButton
            v-if="update.canOnlineUpdate && update.info"
            variant="primary"
            icon="download"
            :loading="update.applying || update.restarting"
            @click="update.applyUpdate"
          >
            {{ primaryActionLabel }}
          </WlButton>
        </div>
      </div>
    </template>
  </WlDialog>
</template>
