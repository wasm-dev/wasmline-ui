import { t } from '../i18n'

export interface ComponentReference {
  name: string
  category: string
  source: string
  variants: string
  states: string
}

type Entry = [string, () => string, () => string, () => string]

const entries: Entry[] = [
  ['WlButton', () => t('操作', 'Actions'), () => t('primary / tonal / outlined / text / danger / icon；sm / md', 'primary / tonal / outlined / text / danger / icon; sm / md'), () => t('默认、hover、pressed、focus、disabled、loading', 'default, hover, pressed, focus, disabled, loading')],
  ['WlInput', () => t('表单', 'Forms'), () => t('text / search / number；清空、复制、前缀', 'text / search / number; clear, copy, prefix'), () => t('默认、focus、readonly、disabled、error', 'default, focus, readonly, disabled, error')],
  ['WlNumberInput', () => t('表单', 'Forms'), () => 'min / max / step', () => t('默认、边界、disabled、error', 'default, bounds, disabled, error')],
  ['WlPasswordInput', () => t('表单', 'Forms'), () => t('隐藏 / 显示', 'hide / show'), () => t('默认、focus、disabled、error', 'default, focus, disabled, error')],
  ['WlSelect', () => t('表单', 'Forms'), () => 'normal / small', () => t('关闭、展开、选中、键盘选择、disabled、空选项', 'closed, open, selected, keyboard selection, disabled, empty options')],
  ['WlCheckbox', () => t('表单', 'Forms'), () => t('标签 / 描述', 'label / description'), () => t('未选、已选、indeterminate、focus、disabled', 'unchecked, checked, indeterminate, focus, disabled')],
  ['WlCheckCard', () => t('表单', 'Forms'), () => t('标签 / 描述', 'label / description'), () => t('未选、已选、focus、disabled', 'unchecked, checked, focus, disabled')],
  ['WlCheckGroup', () => t('表单', 'Forms'), () => 'wrap / grid', () => t('单选项、多选项、空选择、disabled', 'single option, multiple options, empty selection, disabled')],
  ['WlSwitch', () => t('表单', 'Forms'), () => t('标签 / 描述', 'label / description'), () => t('关闭、开启、focus、disabled', 'off, on, focus, disabled')],
  ['WlFileDropzone', () => t('表单', 'Forms'), () => t('文件类型 / 可选大小上限', 'file types / optional size limit'), () => t('空、dragging、已选文件、长文件名、error、disabled', 'empty, dragging, selected file, long filename, error, disabled')],
  ['WlSidebar', () => t('导航与布局', 'Navigation & layout'), () => t('桌面侧栏 / 移动端左侧抽屉', 'desktop sidebar / mobile left drawer'), () => t('展开、折叠、当前页面、focus、抽屉关闭/打开', 'expanded, collapsed, current page, focus, drawer closed/open')],
  ['WlVerticalTabs', () => t('导航与布局', 'Navigation & layout'), () => t('左侧页签与右侧内容', 'left tabs with right content'), () => t('选中、折叠、键盘移动、窄屏图标栏', 'selected, collapsed, keyboard navigation, narrow icon rail')],
  ['WlPageHeader', () => t('导航与布局', 'Navigation & layout'), () => t('eyebrow / 返回 / actions', 'eyebrow / back / actions'), () => t('常规、长标题、窄屏换行', 'default, long title, narrow-screen wrapping')],
  ['WlReveal', () => t('导航与布局', 'Navigation & layout'), () => t('内容展开', 'content reveal'), () => t('展开、收起、reduced-motion', 'expanded, collapsed, reduced-motion')],
  ['WlBadge', () => t('数据展示', 'Data display'), () => 'neutral / primary / success / warning / info / error', () => t('文本、状态点；颜色始终配文字', 'text, status dot; color always paired with text')],
  ['WlKpiCard', () => t('数据展示', 'Data display'), () => 'md / sm / mono', () => t('数值、长文本、缺失值、插槽', 'value, long text, missing value, slots')],
  ['WlTable', () => t('数据展示', 'Data display'), () => t('搜索 / 排序 / 分页 / 点击行', 'search / sort / pagination / clickable rows'), () => t('多条、空、无匹配、初次加载、刷新、键盘操作', 'many rows, empty, no match, initial loading, refresh, keyboard operation')],
  ['WlChart', () => t('数据展示', 'Data display'), () => t('共用字体、配色、轴、提示框', 'shared font, palette, axes, tooltip'), () => t('绘制、resize、明暗、reduced-motion、forced-colors', 'draw, resize, light/dark, reduced-motion, forced-colors')],
  ['WlChartCard', () => t('数据展示', 'Data display'), () => t('card / nested；bytes / count', 'card / nested; bytes / count'), () => t('图表、单值、数据表、空、加载、刷新', 'chart, single value, data table, empty, loading, refresh')],
  ['WlDialog', () => t('反馈与弹窗', 'Feedback & dialogs'), () => 'primary / danger; persistent', () => t('打开、关闭、focus trap、Escape、焦点恢复', 'open, close, focus trap, Escape, focus restore')],
  ['WlConfirmDialog', () => t('反馈与弹窗', 'Feedback & dialogs'), () => 'primary / danger', () => t('确认、取消、busy、执行错误', 'confirm, cancel, busy, execution error')],
  ['WlEmptyState', () => t('反馈与弹窗', 'Feedback & dialogs'), () => 'default / compact; action', () => t('首次空、无搜索结果、下一步动作', 'first empty, no search results, next action')],
  ['WlErrorState', () => t('反馈与弹窗', 'Feedback & dialogs'), () => t('重试 / 不重试', 'retry / no retry'), () => t('错误说明、重试动作、长错误文本', 'error message, retry action, long error text')],
  ['WlSkeleton', () => t('反馈与弹窗', 'Feedback & dialogs'), () => 'line / kpi / table / chart / card', () => t('加载、reduced-motion', 'loading, reduced-motion')],
  ['WlToast', () => t('反馈与弹窗', 'Feedback & dialogs'), () => t('单条状态通知', 'single status toast'), () => t('显示、关闭、自动消失、live announcement', 'show, close, auto-dismiss, live announcement')],
  ['WlIcon', () => t('图标', 'Icons'), () => t('Lucide 图标映射；size / strokeWidth', 'Lucide icon map; size / strokeWidth'), () => t('尺寸、颜色、装饰图标', 'size, color, decorative icons')],
]
export function createComponentIndex(): ComponentReference[] {
  return entries.map(([name, category, variants, states]) => ({
    name, category: category(), variants: variants(), states: states(), source: `web/src/components/ui/${name}.vue`,
  }))
}
