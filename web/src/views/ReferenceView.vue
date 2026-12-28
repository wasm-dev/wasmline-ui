<script setup lang="ts">
import { computed, ref } from 'vue'
import * as UI from '../components/ui'
import CardStylePanel from '../components/CardStylePanel.vue'
import { createComponentIndex } from '../design/componentIndex'
import { useMediaQuery } from '../composables/useMediaQuery'
import { PRESETS, schemeFor } from '../design/palettes'
import { horizontalBars } from '../features/analysis/charts'
import { useConfirm } from '../stores/confirm'
import { useToastStore } from '../stores/toast'
import { t } from '../i18n'

// The reference deliberately contains fixtures only. It never calls an API.
const toast = useToastStore()
const { confirm } = useConfirm()
const indexCollapsed = ref(false)
const narrow = useMediaQuery('(max-width: 640px)')
const compactIndex = computed(() => narrow.value || indexCollapsed.value)
function scrollComponent(name: string) { document.getElementById(name)?.scrollIntoView({ block: 'start' }) }
const text = ref('very-long-component-example-name-for-wasmline-reference.wasm')
const number = ref(2)
const sliderValue = ref(15)
const transitionSample = ref('Wasmline AOT · 1.0')
const paletteDemoOpen = ref(false)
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
const entries = computed(() => createComponentIndex())
const tabItems = computed(() => [{ id: 'overview', label: t('总览', 'Overview'), icon: 'overview' }, { id: 'sections', label: 'Sections', icon: 'layers', count: 14 }, { id: 'functions', label: 'Functions', icon: 'code', count: 60 }])
const groups = computed(() => [{ id: 'example', label: t('固定示例导航', 'Fixed example navigation'), items: [{ to: '/reference', label: t('总览', 'Overview'), icon: 'overview' }, { to: '/reference?view=builds', label: t('构建记录', 'Build records'), icon: 'build' }, { to: '/reference?view=wasm', label: t('Wasm 分析', 'Wasm analysis'), icon: 'wasm' }] }])
const columns = computed(() => [{ key: 'name', label: t('固定示例文件', 'Fixed example file'), sortable: true }, { key: 'status', label: t('示例状态', 'Example status'), sortable: true }, { key: 'size', label: t('示例字节数', 'Example bytes'), align: 'right' as const, sortable: true }])
const rows = Array.from({ length: 42 }, (_, index) => ({ id: String(index), name: `fixed-reference-${index + 1}-with-a-long-module-name.wasm`, status: ['queued', 'running', 'failed', 'succeeded', 'cancelled'][index % 5], size: 1024 + index * 337 }))
const chart = computed(() => horizontalBars([{ name: t('固定示例 module-a.wasm', 'Fixed example module-a.wasm'), value: 2048 }, { name: t('固定示例 long-module-b.wasm', 'Fixed example long-module-b.wasm'), value: 16384 }, { name: t('固定示例 component-c.wasm', 'Fixed example component-c.wasm'), value: 8192 }]))
const metadata = computed(() => JSON.stringify({ components: entries.value, presets: PRESETS.map((preset) => ({ id: preset.id, zh: preset.zh, en: preset.en, light: schemeFor(preset.id, false), dark: schemeFor(preset.id, true) })) }))
function notify() { toast.show(t('固定组件示例：未执行业务请求', 'Fixed component example: no business request executed')) }
function ask() { void confirm({ title: t('固定确认示例', 'Fixed confirm example'), message: t('此处只展示确认状态，不删除文件、不调用 API。', 'This only demonstrates confirm states; no files are deleted and no API is called.'), detail: 'fixed-reference-example.wasm', variant: 'danger', confirmText: t('确认示例', 'Confirm example'), onConfirm: async () => { await new Promise((resolve) => setTimeout(resolve, 700)); notify() } }) }
</script>

<template>
  <UI.WlPageHeader eyebrow="Design Reference" :title="t('共享组件参考', 'Shared Component Reference')" :description="t(`全部 ${entries.length} 个共享组件。以下全部为固定示例，不读取或修改业务数据。`, `All ${entries.length} shared components. Everything below is a fixed example; no business data is read or modified.`)" />
  <div class="wl-info-box">{{ t('设计值来自 web/src/design/，组件来自 web/src/components/ui/。Hover、pressed 与 focus 用实际鼠标/键盘触发；未实现的业务能力不在此模拟。', 'Design values come from web/src/design/ and components from web/src/components/ui/. Hover, pressed, and focus are triggered with real mouse/keyboard input; unimplemented business capabilities are not simulated here.') }}</div>
  <pre id="wl-reference-meta" hidden>{{ metadata }}</pre>
  <div class="wl-reference-layout" :class="{ 'is-collapsed': compactIndex }">
  <nav class="wl-reference-index" :aria-label="t('左侧组件索引', 'Component index')"><UI.WlButton variant="icon" size="sm" :icon="compactIndex ? 'chevron-right' : 'chevron-left'" :aria-label="compactIndex ? t('展开组件索引', 'Expand component index') : t('收起组件索引', 'Collapse component index')" :disabled="narrow" @click="indexCollapsed = !indexCollapsed" /><a v-for="(entry, index) in entries" :key="entry.name" :href="`#${entry.name}`" :aria-label="entry.name" :data-wl-tooltip="entry.name" data-wl-tooltip-placement="right" @click.prevent="scrollComponent(entry.name)"><span class="wl-reference-link-number">{{ index + 1 }}</span><span class="wl-reference-link-name">{{ entry.name }}</span></a></nav>
  <div class="wl-reference-content">
  <CardStylePanel />
  <section v-for="entry in entries" :id="entry.name" :key="entry.name" class="wl-card wl-card-spaced wl-reference-component" :data-component="entry.name">
    <div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ entry.name }}</h2><span class="wl-section-sub">{{ entry.category }} · {{ t('固定示例，非业务数据', 'fixed example, not business data') }}</span></div><UI.WlBadge variant="neutral">{{ t('真实组件', 'Real component') }}</UI.WlBadge></div>
    <p class="wl-section-sub">{{ entry.source }}</p><p class="wl-section-sub">{{ t('变体：', 'Variants: ') }}{{ entry.variants }}<br />{{ t('状态：', 'States: ') }}{{ entry.states }}</p>
    <div class="wl-reference-preview">
      <div v-if="entry.name === 'WlButton'" class="wl-btn-row"><UI.WlButton variant="primary" icon="plus" @click="notify">{{ t('主操作', 'Primary') }}</UI.WlButton><UI.WlButton variant="tonal" @click="notify">{{ t('次操作', 'Secondary') }}</UI.WlButton><UI.WlButton variant="outlined">{{ t('描边', 'Outlined') }}</UI.WlButton><UI.WlButton variant="text">{{ t('文本', 'Text') }}</UI.WlButton><UI.WlButton variant="danger">{{ t('危险示例', 'Danger example') }}</UI.WlButton><UI.WlButton variant="icon" icon="settings" :aria-label="t('图标按钮示例', 'Icon button example')" /><UI.WlButton disabled>{{ t('禁用', 'Disabled') }}</UI.WlButton><UI.WlButton loading icon="build">{{ t('处理中', 'Processing') }}</UI.WlButton><UI.WlButton size="sm">{{ t('小尺寸', 'Small') }}</UI.WlButton><UI.WlCheckbox v-model="buttonLoading" :label="t('切换按钮加载', 'Toggle button loading')" /><UI.WlButton :loading="buttonLoading" icon="build">{{ buttonLoading ? t('正在处理…', 'Processing…') : t('构建示例', 'Build example') }}</UI.WlButton></div>
      <div v-else-if="entry.name === 'WlInput'" class="wl-grid-2"><UI.WlInput v-model="text" clearable copyable prefix-icon="file" :aria-label="t('文本输入示例', 'Text input example')" /><UI.WlInput model-value="固定错误示例" :error="t('需要完整输入', 'Complete input required')" :aria-label="t('错误输入示例', 'Error input example')" /><UI.WlInput model-value="只读示例" readonly copyable :aria-label="t('只读输入示例', 'Readonly input example')" /><UI.WlInput model-value="禁用示例" disabled :aria-label="t('禁用输入示例', 'Disabled input example')" /></div>
      <div v-else-if="entry.name === 'WlNumberInput'" class="wl-grid-2"><UI.WlNumberInput v-model="number" :min="1" :max="5" :aria-label="t('数字示例', 'Number example')" /><UI.WlNumberInput :model-value="1" :min="1" :max="5" disabled :aria-label="t('禁用数字示例', 'Disabled number example')" /></div>
      <div v-else-if="entry.name === 'WlPasswordInput'" class="wl-grid-2"><UI.WlPasswordInput model-value="fixed-reference-only" :aria-label="t('隐藏输入示例', 'Hidden input example')" /><UI.WlPasswordInput model-value="" :placeholder="t('请输入', 'Enter value')" disabled :aria-label="t('禁用隐藏输入示例', 'Disabled hidden input example')" /></div>
      <div v-else-if="entry.name === 'WlSelect'" class="wl-grid-3"><UI.WlSelect v-model="selected" :options="options" :aria-label="t('下拉示例', 'Select example')" /><UI.WlSelect model-value="pulley64" :options="options" disabled :aria-label="t('禁用下拉示例', 'Disabled select example')" /><UI.WlSelect model-value="" :options="[]" :aria-label="t('空下拉示例', 'Empty select example')" /></div>
      <div v-else-if="entry.name === 'WlCheckbox'" class="wl-row"><UI.WlCheckbox v-model="checked" :label="t('固定选择示例', 'Fixed checkbox example')" /><UI.WlCheckbox :model-value="false" indeterminate :label="t('部分选中', 'Indeterminate')" /><UI.WlCheckbox :model-value="true" disabled :label="t('禁用已选', 'Disabled checked')" /></div>
      <div v-else-if="entry.name === 'WlCheckCard'" class="wl-row"><UI.WlCheckCard :checked="checked" :label="t('Pulley 示例', 'Pulley example')" :description="t('可选择目标示例', 'Selectable target example')" @toggle="checked = !checked" /><UI.WlCheckCard :checked="false" :label="t('禁用示例', 'Disabled example')" disabled /></div>
      <UI.WlCheckGroup v-else-if="entry.name === 'WlCheckGroup'" v-model="selection" :options="options" :aria-label="t('目标选择示例', 'Target selection example')" />
      <div v-else-if="entry.name === 'WlSwitch'" class="wl-row"><UI.WlSwitch v-model="checked" :label="t('开关示例', 'Switch example')" :description="t('只改变此处的示例状态', 'Only changes the example state here')" /><UI.WlSwitch :model-value="false" disabled :label="t('禁用开关', 'Disabled switch')" /></div>
      <div v-else-if="entry.name === 'WlSlider'" class="wl-stack"><UI.WlSlider v-model="sliderValue" :min="13" :max="18" :step="1" :aria-label="t('滑块示例', 'Slider example')" /></div>
      <div v-else-if="entry.name === 'WlTextTransition'" class="wl-row"><UI.WlButton variant="tonal" size="sm" @click="transitionSample = transitionSample.endsWith('1.0') ? 'Wasmline AOT · 2.0' : 'Wasmline AOT · 1.0'">{{ t('切换文字', 'Toggle text') }}</UI.WlButton><UI.WlTextTransition :text="transitionSample" /></div>
      <div v-else-if="entry.name === 'WlCommandPalette'" class="wl-row"><UI.WlButton variant="tonal" icon="search" @click="paletteDemoOpen = true">{{ t('打开命令面板 (Ctrl+K)', 'Open command palette (Ctrl+K)') }}</UI.WlButton><UI.WlCommandPalette v-model="paletteDemoOpen" /></div>
      <div v-else-if="entry.name === 'WlFileDropzone'" class="wl-grid-2"><UI.WlFileDropzone v-model="file" accept=".wasm" :max-bytes="1024 * 1024" :title="t('选择示例 Wasm', 'Select example Wasm')" :hint="t('仅保留在浏览器示例中，不上传', 'Kept only in the browser example; not uploaded')" @reject="toast.show" /><UI.WlFileDropzone :model-value="sampleFile" accept=".wasm" :title="t('已选择示例', 'Example selected')" disabled /><UI.WlFileDropzone :model-value="null" :error="t('固定格式错误示例', 'Fixed format error example')" :title="t('错误状态示例', 'Error state example')" /></div>
      <div v-else-if="entry.name === 'WlSidebar'" class="wl-reference-sidebar"><UI.WlButton variant="tonal" size="sm" @click="sidebarCollapsed = !sidebarCollapsed">{{ t('切换展开 / 折叠示例', 'Toggle expanded / collapsed example') }}</UI.WlButton><UI.WlSidebar :groups="groups" :collapsed="sidebarCollapsed" :mobile-open="false" @toggle-collapse="sidebarCollapsed = !sidebarCollapsed" /><p class="wl-section-sub">{{ t('此处为桌面侧栏示例。窄屏使用应用自身的左侧导航抽屉。', 'This is a desktop sidebar example. Narrow screens use the application’s own left navigation drawer.') }}</p></div>
      <UI.WlVerticalTabs v-else-if="entry.name === 'WlVerticalTabs'" v-model="tabs" :items="tabItems" :aria-label="t('左侧页签示例', 'Left tabs example')"><div class="wl-panel">{{ t('当前固定示例视图：', 'Current fixed example view: ') }}{{ tabs }}{{ t('。使用上下方向键、Home 和 End 切换。', '. Use the up/down arrow keys, Home, and End to switch.') }}</div></UI.WlVerticalTabs>
      <UI.WlPageHeader v-else-if="entry.name === 'WlPageHeader'" :eyebrow="t('固定示例', 'Fixed example')" :title="t('带有较长标题的组件与页面说明示例', 'Component and page description example with a longer title')" :description="t('用于展示标题、描述、动作在窄屏中的换行，不代表实际业务状态。', 'Demonstrates wrapping of title, description, and actions on narrow screens; does not represent real business state.')"><template #actions><UI.WlButton variant="tonal" size="sm" @click="notify">{{ t('示例动作', 'Example action') }}</UI.WlButton></template></UI.WlPageHeader>
      <div v-else-if="entry.name === 'WlReveal'"><UI.WlButton variant="outlined" size="sm" @click="show = !show">{{ t('切换展开内容', 'Toggle revealed content') }}</UI.WlButton><UI.WlReveal :show="show"><div class="wl-info-box">{{ t('固定展开内容，使用现有动效和 reduced-motion 规则。', 'Fixed revealed content using existing motion and reduced-motion rules.') }}</div></UI.WlReveal></div>
      <div v-else-if="entry.name === 'WlBadge'" class="wl-row"><UI.WlBadge variant="neutral">{{ t('默认', 'Neutral') }}</UI.WlBadge><UI.WlBadge variant="primary">{{ t('主色', 'Primary') }}</UI.WlBadge><UI.WlBadge variant="success" dot>{{ t('成功示例', 'Success example') }}</UI.WlBadge><UI.WlBadge variant="warning" dot>{{ t('警告示例', 'Warning example') }}</UI.WlBadge><UI.WlBadge variant="info" dot>{{ t('信息示例', 'Info example') }}</UI.WlBadge><UI.WlBadge variant="error" dot>{{ t('错误示例', 'Error example') }}</UI.WlBadge></div>
      <div v-else-if="entry.name === 'WlKpiCard'" class="wl-kpi-grid"><UI.WlKpiCard :label="t('固定示例数值', 'Fixed example value')" :value="42" icon="jobs" :sub="t('非实际任务数', 'Not a real job count')" /><UI.WlKpiCard :label="t('长文本示例', 'Long text example')" value="very-long-reference-module-name.wasm" size="sm" :sub="t('固定示例', 'Fixed example')" /><UI.WlKpiCard :label="t('缺失值示例', 'Missing value example')" /></div>
      <div v-else-if="entry.name === 'WlTable'" class="wl-stack"><UI.WlCheckbox v-model="tableLoading" :label="t('切换刷新状态', 'Toggle refresh state')" /><UI.WlTable :columns="columns" :rows="rows" row-key="id" searchable :page-size="5" :loading="tableLoading" clickable-rows :aria-label="t('固定示例表格', 'Fixed example table')" @row-click="notify" /><UI.WlTable :columns="columns" :rows="[]" :empty-text="t('固定空状态示例', 'Fixed empty state example')" :aria-label="t('固定空表格', 'Fixed empty table')" /></div>
      <UI.WlChart v-else-if="entry.name === 'WlChart'" :option="chart" height="260px" :aria-label="t('固定示例数据图表，非业务数据', 'Fixed example data chart, not business data')" />
      <div v-else-if="entry.name === 'WlChartCard'" class="wl-grid-2"><UI.WlChartCard :title="t('固定示例数据', 'Fixed example data')" :subtitle="t('非业务数据 · 示例字节数', 'Not business data · example bytes')" :option="chart" unit="bytes" height="260px" /><UI.WlChartCard :title="t('固定加载示例', 'Fixed loading example')" loading height="260px" /><UI.WlChartCard :title="t('固定空图表示例', 'Fixed empty chart example')" empty height="220px" /><UI.WlChartCard :title="t('固定单值示例', 'Fixed single value example')" :option="horizontalBars([{ name: t('固定示例', 'Fixed example'), value: 4096 }])" unit="bytes" /></div>
      <div v-else-if="entry.name === 'WlDialog'"><UI.WlButton variant="tonal" @click="dialogOpen = true">{{ t('打开对话框示例', 'Open dialog example') }}</UI.WlButton><UI.WlDialog :open="dialogOpen" :title="t('固定对话框示例', 'Fixed dialog example')" icon="info" @close="dialogOpen = false"><p>{{ t('只展示焦点与关闭行为，不调用 API。', 'Only demonstrates focus and closing behavior; no API is called.') }}</p><UI.WlInput v-model="text" :aria-label="t('对话框输入示例', 'Dialog input example')" /><template #footer><UI.WlButton variant="outlined" @click="dialogOpen = false">{{ t('关闭示例', 'Close example') }}</UI.WlButton></template></UI.WlDialog></div>
      <div v-else-if="entry.name === 'WlConfirmDialog'"><UI.WlButton variant="tonal" @click="ask">{{ t('打开确认示例', 'Open confirm example') }}</UI.WlButton><p class="wl-section-sub">{{ t('使用应用中的真实 WlConfirmDialog；确认只显示示例通知，不删除数据。', 'Uses the real WlConfirmDialog from the app; confirming only shows an example toast and deletes no data.') }}</p></div>
      <UI.WlEmptyState v-else-if="entry.name === 'WlEmptyState'" icon="package" :title="t('固定空状态示例', 'Fixed empty state example')" :description="t('没有业务数据，这里展示下一步动作。', 'No business data; this shows the next action.')"><template #action><UI.WlButton variant="tonal" size="sm" @click="notify">{{ t('示例下一步', 'Example next step') }}</UI.WlButton></template></UI.WlEmptyState>
      <UI.WlErrorState v-else-if="entry.name === 'WlErrorState'" :title="t('固定错误示例', 'Fixed error example')" :message="t('示例请求未完成。这里的重试只显示通知，不发送请求。', 'Example request did not complete. Retry here only shows a toast and sends no request.')" @retry="notify" />
      <div v-else-if="entry.name === 'WlSkeleton'" class="wl-stack"><UI.WlSkeleton variant="line" :count="2" /><UI.WlSkeleton variant="table" :rows="2" :cols="3" /><UI.WlSkeleton variant="kpi" :count="3" /><UI.WlSkeleton variant="chart" height="160px" /><UI.WlSkeleton variant="card" :count="2" /></div>
      <div v-else-if="entry.name === 'WlToast'"><UI.WlButton variant="tonal" @click="notify">{{ t('显示通知示例', 'Show toast example') }}</UI.WlButton><p class="wl-section-sub">{{ t('使用应用中的真实通知组件；可以关闭，5 秒后自动消失。', 'Uses the real toast component from the app; it can be closed and auto-dismisses after 5 seconds.') }}</p></div>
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
.wl-reference-index { position: sticky; top: 88px; display: flex; flex-direction: column; gap: var(--wl-sp-xs); padding: var(--wl-sp-sm); max-height: calc(100vh - 110px); overflow-y: auto; background: var(--wl-card-bg); backdrop-filter: blur(24px) saturate(155%); -webkit-backdrop-filter: blur(24px) saturate(155%); border: 1px solid var(--wl-card-border); border-radius: var(--wl-r-md); box-shadow: var(--wl-card-inset), var(--wl-shadow-card); transition: background var(--wl-dur-component) var(--wl-ease-product), border-color var(--wl-dur-exit) var(--wl-ease-product), box-shadow var(--wl-dur-component) var(--wl-ease-product), backdrop-filter var(--wl-dur-component) var(--wl-ease-product); }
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
