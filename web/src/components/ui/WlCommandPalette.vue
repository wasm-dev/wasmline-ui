<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import WlIcon from './WlIcon.vue'
import { useModalFocus } from '../../composables/useModalFocus'
import { useAboutStore } from '../../stores/about'
import { useNavigationStore } from '../../stores/navigation'
import { useThemeStore } from '../../stores/theme'
import { useUpdateStore } from '../../stores/update'
import { locale, setLocale, t } from '../../i18n'

export interface CommandItem {
  id: string
  group: string
  label: string
  hint?: string
  keywords?: string
  icon: string
  shortcut?: string
  run: () => void
}

const props = withDefaults(defineProps<{
  modelValue?: boolean
  extraCommands?: CommandItem[]
}>(), { modelValue: false, extraCommands: () => [] })
const emit = defineEmits<{ (event: 'update:modelValue', value: boolean): void }>()

const router = useRouter()
const theme = useThemeStore()
const navigation = useNavigationStore()
const update = useUpdateStore()
const about = useAboutStore()

const open = computed({
  get: () => props.modelValue,
  set: (v: boolean) => emit('update:modelValue', v),
})
const dialogRef = ref<HTMLElement | null>(null)
const inputRef = ref<HTMLInputElement | null>(null)
const query = ref('')
const activeIndex = ref(0)
const showShortcutsHelp = ref(false)

useModalFocus(open, dialogRef, () => { open.value = false })

const builtInCommands = computed<CommandItem[]>(() => [
  { id: 'nav-overview', group: t('导航', 'Navigate'), label: t('总览', 'Overview'), hint: '/', keywords: 'dashboard home overview', icon: 'overview', shortcut: 'G D', run: () => void router.push('/') },
  { id: 'nav-builds', group: t('导航', 'Navigate'), label: t('构建中心 · 新建构建', 'Build Center · New build'), hint: '/builds', keywords: 'build compile aot cwasm pwasm', icon: 'build', shortcut: 'G B', run: () => void router.push('/builds') },
  { id: 'nav-builds-history', group: t('导航', 'Navigate'), label: t('构建中心 · 任务记录', 'Build Center · Job history'), hint: '/builds?tab=history', keywords: 'jobs history builds', icon: 'jobs', run: () => void router.push('/builds?tab=history') },
  { id: 'nav-artifacts', group: t('导航', 'Navigate'), label: t('产物仓库', 'Artifact Store'), hint: '/artifacts', keywords: 'artifacts sha256 cwasm pwasm download', icon: 'package', shortcut: 'G A', run: () => void router.push('/artifacts') },
  { id: 'nav-matrix', group: t('导航', 'Navigate'), label: t('兼容矩阵', 'Compatibility Matrix'), hint: '/matrix', keywords: 'matrix profile catalog generation', icon: 'matrix', shortcut: 'G M', run: () => void router.push('/matrix') },
  { id: 'nav-wlm', group: t('导航', 'Navigate'), label: t('manifest.wlm 检查器', 'manifest.wlm Inspector'), hint: '/wlm', keywords: 'wlm manifest sign verify inspect', icon: 'manifest', run: () => void router.push('/wlm') },
  { id: 'nav-wlm-keys', group: t('导航', 'Navigate'), label: t('密钥管理与 Ed25519 生成', 'Key Manager & Ed25519 Keygen'), hint: '/wlm?tab=keys', keywords: 'keys ed25519 keygen trusted sign', icon: 'shield', run: () => void router.push('/wlm?tab=keys') },
  { id: 'nav-wlm-diff', group: t('导航', 'Navigate'), label: t('Manifest 对比 (Diff)', 'Manifest Diff'), hint: '/wlm?tab=diff', keywords: 'diff compare manifest wlm', icon: 'layers', run: () => void router.push('/wlm?tab=diff') },
  { id: 'nav-wasm', group: t('导航', 'Navigate'), label: t('Wasm 与大小分析', 'Wasm & Size Analysis'), hint: '/wasm', keywords: 'wasm analyze size functions treemap preflight', icon: 'wasm', shortcut: 'G W', run: () => void router.push('/wasm') },
  { id: 'nav-wasm-diff', group: t('导航', 'Navigate'), label: t('Wasm 二进制对比 (Diff)', 'Wasm Binary Diff'), hint: '/wasm?tab=diff', keywords: 'wasm diff compare size regression', icon: 'chart', run: () => void router.push('/wasm?tab=diff') },
  { id: 'nav-compilers', group: t('导航', 'Navigate'), label: t('编译器管理', 'Compiler Assets'), hint: '/compilers', keywords: 'wasmtime compiler cache download', icon: 'terminal', shortcut: 'G C', run: () => void router.push('/compilers') },
  { id: 'nav-github', group: t('导航', 'Navigate'), label: t('GitHub 解析', 'GitHub Resolver'), hint: '/github', keywords: 'github release url', icon: 'github', run: () => void router.push('/github') },
  { id: 'nav-settings', group: t('设置', 'Settings'), label: t('设置 · 外观与字体', 'Settings · Appearance & font'), hint: '/settings', keywords: 'theme palette font appearance card style glass surface', icon: 'sun', shortcut: 'G S', run: () => void router.push('/settings') },
  { id: 'nav-settings-motion', group: t('设置', 'Settings'), label: t('设置 · 动效配置', 'Settings · Motion Studio'), hint: '/settings?tab=motion', keywords: 'motion animation transitions', icon: 'sliders', run: () => void router.push('/settings?tab=motion') },
  { id: 'nav-settings-service', group: t('设置', 'Settings'), label: t('设置 · 服务与端口', 'Settings · Service & port'), hint: '/settings?tab=service', keywords: 'service port daemon systemd launchd', icon: 'server', run: () => void router.push('/settings?tab=service') },
  { id: 'nav-settings-webhooks', group: t('设置', 'Settings'), label: t('设置 · Webhooks 事件通知', 'Settings · Webhooks'), hint: '/settings?tab=webhooks', keywords: 'webhooks notification hmac', icon: 'globe', run: () => void router.push('/settings?tab=webhooks') },
  { id: 'nav-settings-audit', group: t('设置', 'Settings'), label: t('设置 · 审计日志', 'Settings · Audit Log'), hint: '/settings?tab=audit', keywords: 'audit log security history', icon: 'shield', run: () => void router.push('/settings?tab=audit') },
  { id: 'nav-settings-obs', group: t('设置', 'Settings'), label: t('设置 · 运行日志与指标', 'Settings · Logs & Metrics'), hint: '/settings?tab=observability', keywords: 'metrics prometheus logs journalctl', icon: 'chart', run: () => void router.push('/settings?tab=observability') },
  { id: 'nav-settings-storage', group: t('设置', 'Settings'), label: t('设置 · 内存、缓存与备份', 'Settings · Memory, Cache & Backup'), hint: '/settings?tab=storage', keywords: 'storage cleanup vacuum backup restore', icon: 'database', run: () => void router.push('/settings?tab=storage') },
  { id: 'act-tone', group: t('快捷操作', 'Actions'), label: theme.tone === 'dark' ? t('切换为日间模式', 'Switch to light mode') : t('切换为夜间模式', 'Switch to dark mode'), keywords: 'dark light theme tone', icon: theme.tone === 'dark' ? 'sun' : 'moon', run: () => theme.toggleTone() },
  { id: 'act-locale', group: t('快捷操作', 'Actions'), label: locale.value === 'zh' ? 'Switch interface to English' : '切换界面为简体中文', keywords: 'language locale zh en i18n', icon: 'globe', run: () => setLocale(locale.value === 'zh' ? 'en' : 'zh', { animate: true }) },
  { id: 'act-sidebar', group: t('快捷操作', 'Actions'), label: navigation.collapsed ? t('展开左侧导航栏', 'Expand left sidebar') : t('收起左侧导航栏', 'Collapse left sidebar'), keywords: 'sidebar collapse expand', icon: 'menu', run: () => navigation.toggleCollapse() },
  { id: 'act-update', group: t('快捷操作', 'Actions'), label: t('检查软件更新', 'Check for updates'), keywords: 'update version release changelog', icon: 'arrow-up', run: () => { void update.checkUpdates(); update.openDialog() } },
  { id: 'act-about', group: t('快捷操作', 'Actions'), label: t('关于 wasmline-ui', 'About wasmline-ui'), keywords: 'about version info', icon: 'info', run: () => about.show() },
])

const filtered = computed(() => {
  const all = [...props.extraCommands, ...builtInCommands.value]
  const q = query.value.trim().toLowerCase()
  if (!q) return all
  const terms = q.split(/\s+/).filter(Boolean)
  return all.filter((item) => {
    const haystack = `${item.label} ${item.group} ${item.hint || ''} ${item.keywords || ''}`.toLowerCase()
    return terms.every((term) => haystack.includes(term))
  })
})

watch(open, (isOpen) => {
  if (isOpen) {
    query.value = ''
    activeIndex.value = 0
    void nextTick(() => inputRef.value?.focus())
  } else {
    showShortcutsHelp.value = false
  }
})
watch(query, () => { activeIndex.value = 0 })

function execute(item?: CommandItem) {
  if (!item) return
  open.value = false
  item.run()
}

function onInputKeydown(event: KeyboardEvent) {
  const count = filtered.value.length
  if (!count) return
  if (event.key === 'ArrowDown') {
    event.preventDefault()
    activeIndex.value = (activeIndex.value + 1) % count
  } else if (event.key === 'ArrowUp') {
    event.preventDefault()
    activeIndex.value = (activeIndex.value - 1 + count) % count
  } else if (event.key === 'Enter') {
    event.preventDefault()
    execute(filtered.value[activeIndex.value])
  }
}

let pendingChord = ''
let chordTimer: ReturnType<typeof setTimeout> | undefined

function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false
  const tag = target.tagName
  return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable
}

function onGlobalKeydown(event: KeyboardEvent) {
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
    event.preventDefault()
    showShortcutsHelp.value = false
    open.value = !open.value
    return
  }
  if (open.value || event.metaKey || event.ctrlKey || event.altKey || isEditableTarget(event.target)) return
  if (event.key === '?') {
    event.preventDefault()
    showShortcutsHelp.value = true
    open.value = true
    return
  }
  const key = event.key.toLowerCase()
  if (pendingChord === 'g') {
    clearTimeout(chordTimer)
    pendingChord = ''
    const routes: Record<string, string> = {
      d: '/', b: '/builds', a: '/artifacts', m: '/matrix', w: '/wasm', c: '/compilers', s: '/settings',
    }
    if (routes[key]) {
      event.preventDefault()
      void router.push(routes[key])
    }
    return
  }
  if (key === 'g') {
    pendingChord = 'g'
    clearTimeout(chordTimer)
    chordTimer = setTimeout(() => { pendingChord = '' }, 900)
  }
}

onMounted(() => window.addEventListener('keydown', onGlobalKeydown))
onBeforeUnmount(() => {
  clearTimeout(chordTimer)
  window.removeEventListener('keydown', onGlobalKeydown)
})
</script>

<template>
  <Teleport to="body">
    <Transition name="wl-dialog">
      <div v-if="open" class="wl-dialog-backdrop wl-cmd-backdrop" @click.self="open = false">
        <div
          ref="dialogRef"
          class="wl-cmd-palette wl-glass-strong"
          role="dialog"
          aria-modal="true"
          :aria-label="t('命令面板', 'Command palette')"
        >
          <div class="wl-cmd-head">
            <WlIcon name="search" :size="17" class="wl-cmd-search-icon" />
            <input
              ref="inputRef"
              v-model="query"
              type="text"
              class="wl-cmd-input"
              :placeholder="t('搜索页面、设置、Diff、快捷键或操作…', 'Search pages, settings, diff tools, or actions…')"
              :aria-label="t('搜索命令', 'Search commands')"
              @keydown="onInputKeydown"
            />
            <button
              type="button"
              class="wl-cmd-kbd-btn"
              :class="{ 'is-active': showShortcutsHelp }"
              :aria-label="t('快捷键列表', 'Keyboard shortcuts')"
              @click="showShortcutsHelp = !showShortcutsHelp"
            >
              ?
            </button>
            <kbd class="wl-kbd">Esc</kbd>
          </div>

          <div v-if="showShortcutsHelp" class="wl-cmd-shortcuts">
            <div class="wl-cmd-group-label">{{ t('全局快捷键', 'Global keyboard shortcuts') }}</div>
            <div class="wl-cmd-shortcut-grid">
              <div><kbd class="wl-kbd">Ctrl/⌘ K</kbd> <span>{{ t('打开 / 关闭命令面板', 'Toggle command palette') }}</span></div>
              <div><kbd class="wl-kbd">?</kbd> <span>{{ t('查看快捷键说明', 'Show shortcut help') }}</span></div>
              <div><kbd class="wl-kbd">G</kbd> <kbd class="wl-kbd">D</kbd> <span>{{ t('前往总览', 'Go to Overview') }}</span></div>
              <div><kbd class="wl-kbd">G</kbd> <kbd class="wl-kbd">B</kbd> <span>{{ t('前往构建中心', 'Go to Build Center') }}</span></div>
              <div><kbd class="wl-kbd">G</kbd> <kbd class="wl-kbd">A</kbd> <span>{{ t('前往产物仓库', 'Go to Artifact Store') }}</span></div>
              <div><kbd class="wl-kbd">G</kbd> <kbd class="wl-kbd">M</kbd> <span>{{ t('前往兼容矩阵', 'Go to Matrix') }}</span></div>
              <div><kbd class="wl-kbd">G</kbd> <kbd class="wl-kbd">W</kbd> <span>{{ t('前往 Wasm 分析', 'Go to Wasm Analysis') }}</span></div>
              <div><kbd class="wl-kbd">G</kbd> <kbd class="wl-kbd">C</kbd> <span>{{ t('前往编译器管理', 'Go to Compilers') }}</span></div>
              <div><kbd class="wl-kbd">G</kbd> <kbd class="wl-kbd">S</kbd> <span>{{ t('前往设置', 'Go to Settings') }}</span></div>
            </div>
          </div>

          <div v-else class="wl-cmd-list" role="listbox" :aria-label="t('命令列表', 'Command list')">
            <div v-if="!filtered.length" class="wl-cmd-empty">
              {{ t('没有匹配的命令', 'No matching commands') }}
            </div>
            <button
              v-for="(item, index) in filtered"
              :key="item.id"
              type="button"
              role="option"
              class="wl-cmd-item"
              :class="{ 'is-active': index === activeIndex }"
              :aria-selected="index === activeIndex"
              @mouseenter="activeIndex = index"
              @click="execute(item)"
            >
              <span class="wl-cmd-item-icon" aria-hidden="true"><WlIcon :name="item.icon" :size="16" /></span>
              <span class="wl-cmd-item-main">
                <span class="wl-cmd-item-label">{{ item.label }}</span>
                <span v-if="item.hint" class="wl-cmd-item-hint">{{ item.hint }}</span>
              </span>
              <span class="wl-cmd-item-meta">
                <span class="wl-cmd-item-group">{{ item.group }}</span>
                <kbd v-if="item.shortcut" class="wl-kbd">{{ item.shortcut }}</kbd>
              </span>
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
