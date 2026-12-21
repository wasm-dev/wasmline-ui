export interface ComponentReference {
  name: string
  category: string
  source: string
  variants: string
  states: string
}
const entries: [string, string, string, string][] = [
  ['WlButton', '操作', 'primary / tonal / outlined / text / danger / icon；sm / md', '默认、hover、pressed、focus、disabled、loading'],
  ['WlInput', '表单', 'text / search / number；清空、复制、前缀', '默认、focus、readonly、disabled、error'],
  ['WlNumberInput', '表单', 'min / max / step', '默认、边界、disabled、error'],
  ['WlPasswordInput', '表单', '隐藏 / 显示', '默认、focus、disabled、error'],
  ['WlSelect', '表单', 'normal / small', '关闭、展开、选中、键盘选择、disabled、空选项'],
  ['WlCheckbox', '表单', '标签 / 描述', '未选、已选、indeterminate、focus、disabled'],
  ['WlCheckCard', '表单', '标签 / 描述', '未选、已选、focus、disabled'],
  ['WlCheckGroup', '表单', 'wrap / grid', '单选项、多选项、空选择、disabled'],
  ['WlSwitch', '表单', '标签 / 描述', '关闭、开启、focus、disabled'],
  ['WlFileDropzone', '表单', '文件类型 / 可选大小上限', '空、dragging、已选文件、长文件名、error、disabled'],
  ['WlSidebar', '导航与布局', '桌面侧栏 / 移动端左侧抽屉', '展开、折叠、当前页面、focus、抽屉关闭/打开'],
  ['WlVerticalTabs', '导航与布局', '左侧页签与右侧内容', '选中、折叠、键盘移动、窄屏图标栏'],
  ['WlPageHeader', '导航与布局', 'eyebrow / 返回 / actions', '常规、长标题、窄屏换行'],
  ['WlReveal', '导航与布局', '内容展开', '展开、收起、reduced-motion'],
  ['WlBadge', '数据展示', 'neutral / primary / success / warning / info / error', '文本、状态点；颜色始终配文字'],
  ['WlKpiCard', '数据展示', 'md / sm / mono', '数值、长文本、缺失值、插槽'],
  ['WlTable', '数据展示', '搜索 / 排序 / 分页 / 点击行', '多条、空、无匹配、初次加载、刷新、键盘操作'],
  ['WlChart', '数据展示', '共用字体、配色、轴、提示框', '绘制、resize、明暗、reduced-motion、forced-colors'],
  ['WlChartCard', '数据展示', 'card / nested；bytes / count', '图表、单值、数据表、空、加载、刷新'],
  ['WlDialog', '反馈与弹窗', 'primary / danger；persistent', '打开、关闭、focus trap、Escape、焦点恢复'],
  ['WlConfirmDialog', '反馈与弹窗', 'primary / danger', '确认、取消、busy、执行错误'],
  ['WlEmptyState', '反馈与弹窗', '常规 / compact；action', '首次空、无搜索结果、下一步动作'],
  ['WlErrorState', '反馈与弹窗', '重试 / 不重试', '错误说明、重试动作、长错误文本'],
  ['WlSkeleton', '反馈与弹窗', 'line / kpi / table / chart / card', '加载、reduced-motion'],
  ['WlToast', '反馈与弹窗', '单条状态通知', '显示、关闭、自动消失、live announcement'],
  ['WlIcon', '图标', 'Lucide 图标映射；size / strokeWidth', '尺寸、颜色、装饰图标'],
]
export const componentIndex: ComponentReference[] = entries.map(([name, category, variants, states]) => ({
  name, category, variants, states, source: `web/src/components/ui/${name}.vue`,
}))
