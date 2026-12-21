<script setup lang="ts">
import { computed, ref } from 'vue'
import * as UI from '../components/ui'
import { componentIndex } from '../design/componentIndex'
import { useMediaQuery } from '../composables/useMediaQuery'
import { PRESETS, schemeFor } from '../design/palettes'
import { horizontalBars } from '../features/analysis/charts'
import { useConfirm } from '../stores/confirm'
import { useToastStore } from '../stores/toast'

// The reference deliberately contains fixtures only. It never calls an API.
const toast = useToastStore()
const { confirm } = useConfirm()
const indexCollapsed = ref(false)
const narrow = useMediaQuery('(max-width: 640px)')
const compactIndex = computed(() => narrow.value || indexCollapsed.value)
function scrollComponent(name: string) { document.getElementById(name)?.scrollIntoView({ block: 'start' }) }
const text = ref('very-long-component-example-name-for-wasmline-reference.wasm')
const number = ref(2)
const checked = ref(true)
const selection = ref(['pulley64'])
const selected = ref('pulley64')
const show = ref(true)
const tabs = ref('overview')
const sidebarCollapsed = ref(false)
const dialogOpen = ref(false)
const tableLoading = ref(false)
const buttonLoading = ref(false)
const file = ref<File | null>(null)
const sampleFile = new File([new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0])], 'very-long-fixed-reference-example-module-name.wasm', { type: 'application/wasm' })
const options = ['pulley64', 'x86_64-linux', 'aarch64-macos']
const tabItems = [{ id: 'overview', label: '总览', icon: 'overview' }, { id: 'sections', label: 'Sections', icon: 'layers', count: 14 }, { id: 'functions', label: 'Functions', icon: 'code', count: 60 }]
const groups = [{ id: 'example', label: '固定示例导航', items: [{ to: '/reference', label: '总览', icon: 'overview' }, { to: '/reference?view=builds', label: '构建记录', icon: 'build' }, { to: '/reference?view=wasm', label: 'Wasm 分析', icon: 'wasm' }] }]
const columns = [{ key: 'name', label: '固定示例文件', sortable: true }, { key: 'status', label: '示例状态', sortable: true }, { key: 'size', label: '示例字节数', align: 'right' as const, sortable: true }]
const rows = Array.from({ length: 42 }, (_, index) => ({ id: String(index), name: `fixed-reference-${index + 1}-with-a-long-module-name.wasm`, status: ['queued', 'running', 'failed', 'succeeded', 'cancelled'][index % 5], size: 1024 + index * 337 }))
const chart = horizontalBars([{ name: '固定示例 module-a.wasm', value: 2048 }, { name: '固定示例 long-module-b.wasm', value: 16384 }, { name: '固定示例 component-c.wasm', value: 8192 }])
const metadata = computed(() => JSON.stringify({ components: componentIndex, presets: PRESETS.map((preset) => ({ id: preset.id, zh: preset.zh, en: preset.en, light: schemeFor(preset.id, false), dark: schemeFor(preset.id, true) })) }))
function notify() { toast.show('固定组件示例：未执行业务请求') }
function ask() { void confirm({ title: '固定确认示例', message: '此处只展示确认状态，不删除文件、不调用 API。', detail: 'fixed-reference-example.wasm', variant: 'danger', confirmText: '确认示例', onConfirm: async () => { await new Promise((resolve) => setTimeout(resolve, 700)); notify() } }) }
</script>

<template>
  <UI.WlPageHeader eyebrow="Design Reference" title="共享组件参考" description="全部 26 个共享组件。以下全部为固定示例，不读取或修改业务数据。" />
  <div class="wl-info-box">设计值来自 web/src/design/，组件来自 web/src/components/ui/。Hover、pressed 与 focus 用实际鼠标/键盘触发；未实现的业务能力不在此模拟。</div>
  <pre id="wl-reference-meta" hidden>{{ metadata }}</pre>
  <div class="wl-reference-layout" :class="{ 'is-collapsed': compactIndex }">
  <nav class="wl-reference-index" aria-label="左侧组件索引"><UI.WlButton variant="icon" size="sm" :icon="compactIndex ? 'chevron-right' : 'chevron-left'" :aria-label="compactIndex ? '展开组件索引' : '收起组件索引'" :disabled="narrow" @click="indexCollapsed = !indexCollapsed" /><a v-for="(entry, index) in componentIndex" :key="entry.name" :href="`#${entry.name}`" :aria-label="entry.name" :title="entry.name" @click.prevent="scrollComponent(entry.name)"><span class="wl-reference-link-number">{{ index + 1 }}</span><span class="wl-reference-link-name">{{ entry.name }}</span></a></nav>
  <div class="wl-reference-content">
  <section v-for="entry in componentIndex" :id="entry.name" :key="entry.name" class="wl-card wl-card-spaced wl-reference-component" :data-component="entry.name">
    <div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ entry.name }}</h2><span class="wl-section-sub">{{ entry.category }} · 固定示例，非业务数据</span></div><UI.WlBadge variant="neutral">真实组件</UI.WlBadge></div>
    <p class="wl-section-sub">{{ entry.source }}</p><p class="wl-section-sub">变体：{{ entry.variants }}<br />状态：{{ entry.states }}</p>
    <div class="wl-reference-preview">
      <div v-if="entry.name === 'WlButton'" class="wl-btn-row"><UI.WlButton variant="primary" icon="plus" @click="notify">主操作</UI.WlButton><UI.WlButton variant="tonal" @click="notify">次操作</UI.WlButton><UI.WlButton variant="outlined">描边</UI.WlButton><UI.WlButton variant="text">文本</UI.WlButton><UI.WlButton variant="danger">危险示例</UI.WlButton><UI.WlButton variant="icon" icon="settings" aria-label="图标按钮示例" /><UI.WlButton disabled>禁用</UI.WlButton><UI.WlButton loading icon="build">处理中</UI.WlButton><UI.WlButton size="sm">小尺寸</UI.WlButton><UI.WlCheckbox v-model="buttonLoading" label="切换按钮加载" /><UI.WlButton :loading="buttonLoading" icon="build">{{ buttonLoading ? '正在处理…' : '构建示例' }}</UI.WlButton></div>
      <div v-else-if="entry.name === 'WlInput'" class="wl-grid-2"><UI.WlInput v-model="text" clearable copyable prefix-icon="file" aria-label="文本输入示例" /><UI.WlInput model-value="固定错误示例" error="需要完整输入" aria-label="错误输入示例" /><UI.WlInput model-value="只读示例" readonly copyable aria-label="只读输入示例" /><UI.WlInput model-value="禁用示例" disabled aria-label="禁用输入示例" /></div>
      <div v-else-if="entry.name === 'WlNumberInput'" class="wl-grid-2"><UI.WlNumberInput v-model="number" :min="1" :max="5" aria-label="数字示例" /><UI.WlNumberInput :model-value="1" :min="1" :max="5" disabled aria-label="禁用数字示例" /></div>
      <div v-else-if="entry.name === 'WlPasswordInput'" class="wl-grid-2"><UI.WlPasswordInput model-value="fixed-reference-only" aria-label="隐藏输入示例" /><UI.WlPasswordInput model-value="" placeholder="请输入" disabled aria-label="禁用隐藏输入示例" /></div>
      <div v-else-if="entry.name === 'WlSelect'" class="wl-grid-3"><UI.WlSelect v-model="selected" :options="options" aria-label="下拉示例" /><UI.WlSelect model-value="pulley64" :options="options" disabled aria-label="禁用下拉示例" /><UI.WlSelect model-value="" :options="[]" aria-label="空下拉示例" /></div>
      <div v-else-if="entry.name === 'WlCheckbox'" class="wl-row"><UI.WlCheckbox v-model="checked" label="固定选择示例" /><UI.WlCheckbox :model-value="false" indeterminate label="部分选中" /><UI.WlCheckbox :model-value="true" disabled label="禁用已选" /></div>
      <div v-else-if="entry.name === 'WlCheckCard'" class="wl-row"><UI.WlCheckCard :checked="checked" label="Pulley 示例" description="可选择目标示例" @toggle="checked = !checked" /><UI.WlCheckCard :checked="false" label="禁用示例" disabled /></div>
      <UI.WlCheckGroup v-else-if="entry.name === 'WlCheckGroup'" v-model="selection" :options="options" aria-label="目标选择示例" />
      <div v-else-if="entry.name === 'WlSwitch'" class="wl-row"><UI.WlSwitch v-model="checked" label="开关示例" description="只改变此处的示例状态" /><UI.WlSwitch :model-value="false" disabled label="禁用开关" /></div>
      <div v-else-if="entry.name === 'WlFileDropzone'" class="wl-grid-2"><UI.WlFileDropzone v-model="file" accept=".wasm" :max-bytes="1024 * 1024" title="选择示例 Wasm" hint="仅保留在浏览器示例中，不上传" @reject="toast.show" /><UI.WlFileDropzone :model-value="sampleFile" accept=".wasm" title="已选择示例" disabled /><UI.WlFileDropzone :model-value="null" error="固定格式错误示例" title="错误状态示例" /></div>
      <div v-else-if="entry.name === 'WlSidebar'" class="wl-reference-sidebar"><UI.WlButton variant="tonal" size="sm" @click="sidebarCollapsed = !sidebarCollapsed">切换展开 / 折叠示例</UI.WlButton><UI.WlSidebar :groups="groups" :collapsed="sidebarCollapsed" :mobile-open="false" @toggle-collapse="sidebarCollapsed = !sidebarCollapsed" /><p class="wl-section-sub">此处为桌面侧栏示例。窄屏使用应用自身的左侧导航抽屉。</p></div>
      <UI.WlVerticalTabs v-else-if="entry.name === 'WlVerticalTabs'" v-model="tabs" :items="tabItems" aria-label="左侧页签示例"><div class="wl-panel">当前固定示例视图：{{ tabs }}。使用上下方向键、Home 和 End 切换。</div></UI.WlVerticalTabs>
      <UI.WlPageHeader v-else-if="entry.name === 'WlPageHeader'" eyebrow="固定示例" title="带有较长标题的组件与页面说明示例" description="用于展示标题、描述、动作在窄屏中的换行，不代表实际业务状态。"><template #actions><UI.WlButton variant="tonal" size="sm" @click="notify">示例动作</UI.WlButton></template></UI.WlPageHeader>
      <div v-else-if="entry.name === 'WlReveal'"><UI.WlButton variant="outlined" size="sm" @click="show = !show">切换展开内容</UI.WlButton><UI.WlReveal :show="show"><div class="wl-info-box">固定展开内容，使用现有动效和 reduced-motion 规则。</div></UI.WlReveal></div>
      <div v-else-if="entry.name === 'WlBadge'" class="wl-row"><UI.WlBadge variant="neutral">默认</UI.WlBadge><UI.WlBadge variant="primary">主色</UI.WlBadge><UI.WlBadge variant="success" dot>成功示例</UI.WlBadge><UI.WlBadge variant="warning" dot>警告示例</UI.WlBadge><UI.WlBadge variant="info" dot>信息示例</UI.WlBadge><UI.WlBadge variant="error" dot>错误示例</UI.WlBadge></div>
      <div v-else-if="entry.name === 'WlKpiCard'" class="wl-kpi-grid"><UI.WlKpiCard label="固定示例数值" :value="42" icon="jobs" sub="非实际任务数" /><UI.WlKpiCard label="长文本示例" value="very-long-reference-module-name.wasm" size="sm" sub="固定示例" /><UI.WlKpiCard label="缺失值示例" /></div>
      <div v-else-if="entry.name === 'WlTable'" class="wl-stack"><UI.WlCheckbox v-model="tableLoading" label="切换刷新状态" /><UI.WlTable :columns="columns" :rows="rows" row-key="id" searchable :page-size="5" :loading="tableLoading" clickable-rows aria-label="固定示例表格" @row-click="notify" /><UI.WlTable :columns="columns" :rows="[]" empty-text="固定空状态示例" aria-label="固定空表格" /></div>
      <UI.WlChart v-else-if="entry.name === 'WlChart'" :option="chart" height="260px" aria-label="固定示例数据图表，非业务数据" />
      <div v-else-if="entry.name === 'WlChartCard'" class="wl-grid-2"><UI.WlChartCard title="固定示例数据" subtitle="非业务数据 · 示例字节数" :option="chart" unit="bytes" height="260px" /><UI.WlChartCard title="固定加载示例" loading height="260px" /><UI.WlChartCard title="固定空图表示例" empty height="220px" /><UI.WlChartCard title="固定单值示例" :option="horizontalBars([{ name: '固定示例', value: 4096 }])" unit="bytes" /></div>
      <div v-else-if="entry.name === 'WlDialog'"><UI.WlButton variant="tonal" @click="dialogOpen = true">打开对话框示例</UI.WlButton><UI.WlDialog :open="dialogOpen" title="固定对话框示例" icon="info" @close="dialogOpen = false"><p>只展示焦点与关闭行为，不调用 API。</p><UI.WlInput v-model="text" aria-label="对话框输入示例" /><template #footer><UI.WlButton variant="outlined" @click="dialogOpen = false">关闭示例</UI.WlButton></template></UI.WlDialog></div>
      <div v-else-if="entry.name === 'WlConfirmDialog'"><UI.WlButton variant="tonal" @click="ask">打开确认示例</UI.WlButton><p class="wl-section-sub">使用应用中的真实 WlConfirmDialog；确认只显示示例通知，不删除数据。</p></div>
      <UI.WlEmptyState v-else-if="entry.name === 'WlEmptyState'" icon="package" title="固定空状态示例" description="没有业务数据，这里展示下一步动作。"><template #action><UI.WlButton variant="tonal" size="sm" @click="notify">示例下一步</UI.WlButton></template></UI.WlEmptyState>
      <UI.WlErrorState v-else-if="entry.name === 'WlErrorState'" title="固定错误示例" message="示例请求未完成。这里的重试只显示通知，不发送请求。" @retry="notify" />
      <div v-else-if="entry.name === 'WlSkeleton'" class="wl-stack"><UI.WlSkeleton variant="line" :count="2" /><UI.WlSkeleton variant="table" :rows="2" :cols="3" /><UI.WlSkeleton variant="kpi" :count="3" /><UI.WlSkeleton variant="chart" height="160px" /><UI.WlSkeleton variant="card" :count="2" /></div>
      <div v-else-if="entry.name === 'WlToast'"><UI.WlButton variant="tonal" @click="notify">显示通知示例</UI.WlButton><p class="wl-section-sub">使用应用中的真实通知组件；可以关闭，5 秒后自动消失。</p></div>
      <div v-else-if="entry.name === 'WlIcon'" class="wl-row"><UI.WlIcon v-for="name in ['overview', 'build', 'wasm', 'manifest', 'terminal', 'github', 'settings', 'check']" :key="name" :name="name" :size="24" /></div>
    </div>
  </section>
  </div>
  </div>
</template>

<style scoped>
.wl-reference-layout { display: grid; grid-template-columns: 188px minmax(0, 1fr); gap: var(--wl-sp-xl); align-items: start; }
.wl-reference-layout.is-collapsed { grid-template-columns: 56px minmax(0, 1fr); }
.wl-reference-content { display: flex; flex-direction: column; gap: var(--wl-sp-xl); min-width: 0; }
.wl-reference-index { position: sticky; top: 88px; display: flex; flex-direction: column; gap: var(--wl-sp-xs); padding: var(--wl-sp-sm); max-height: calc(100vh - 110px); overflow-y: auto; border: 1px solid var(--wl-outline-variant); border-radius: var(--wl-r-md); }
.wl-reference-index a { font-size: var(--wl-text-xs); padding: var(--wl-sp-sm); border-radius: var(--wl-r-sm); background: var(--wl-surface-container-low); }
.wl-reference-link-number { display: none; }
.is-collapsed .wl-reference-link-name { display: none; }
.is-collapsed .wl-reference-link-number { display: inline; }
@media (max-width: 640px) { .wl-reference-layout { gap: var(--wl-sp-sm); } }
.wl-reference-component { scroll-margin-top: 100px; }
.wl-reference-preview { min-width: 0; }
.wl-reference-sidebar { display: flex; flex-direction: column; gap: var(--wl-sp-lg); }
.wl-reference-sidebar :deep(.wl-sidebar) { position: relative; inset: auto; height: 420px; z-index: 1; transform: none; }
.wl-reference-sidebar :deep(.wl-sidebar-backdrop) { display: none; }
</style>
