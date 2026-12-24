/* Component metadata (all 29 shared UI exports) and showcase builders for design-h5. */

import { ICON_NAMES, iconSvg } from './icons.js'

export const COMPONENT_CATALOG = [
  { id: 'WlButton', group: 'actions-forms', source: 'web/src/components/ui/WlButton.vue', variants: 'primary / tonal / outlined / text / danger / icon; sm / md', states: 'default, hover, pressed, focus, disabled, loading (minWidth + minLoadingMs)' },
  { id: 'WlInput', group: 'actions-forms', source: 'web/src/components/ui/WlInput.vue', variants: 'text / search / number; prefix / clearable / copyable; sm / md', states: 'default, focus, readonly, disabled, error' },
  { id: 'WlNumberInput', group: 'actions-forms', source: 'web/src/components/ui/WlNumberInput.vue', variants: 'min / max / step', states: 'default, bounds, disabled, error' },
  { id: 'WlPasswordInput', group: 'actions-forms', source: 'web/src/components/ui/WlPasswordInput.vue', variants: 'hide / show', states: 'default, focus, disabled, error' },
  { id: 'WlSelect', group: 'actions-forms', source: 'web/src/components/ui/WlSelect.vue', variants: 'normal / small; dropup auto-flip', states: 'closed, open, selected, keyboard, disabled, empty' },
  { id: 'WlCheckbox', group: 'actions-forms', source: 'web/src/components/ui/WlCheckbox.vue', variants: 'label / description', states: 'unchecked, checked, indeterminate, focus, disabled' },
  { id: 'WlCheckCard', group: 'actions-forms', source: 'web/src/components/ui/WlCheckCard.vue', variants: 'label / description', states: 'unchecked, checked, hover, focus, disabled' },
  { id: 'WlCheckGroup', group: 'actions-forms', source: 'web/src/components/ui/WlCheckGroup.vue', variants: 'wrap / grid; batch select-all toggle', states: 'all, partial, none, staggered wave, disabled' },
  { id: 'WlSwitch', group: 'actions-forms', source: 'web/src/components/ui/WlSwitch.vue', variants: 'label / description', states: 'off, on, active thumb stretch, focus, disabled' },
  { id: 'WlSlider', group: 'actions-forms', source: 'web/src/components/ui/WlSlider.vue', variants: 'min / max / step', states: 'click-glide, dragging (>4px threshold), focus, disabled' },
  { id: 'WlFileDropzone', group: 'actions-forms', source: 'web/src/components/ui/WlFileDropzone.vue', variants: 'accept / maxBytes', states: 'empty, dragging, has-file, error, disabled' },
  { id: 'WlSidebar', group: 'nav-layout', source: 'web/src/components/ui/WlSidebar.vue', variants: 'desktop glass sidebar / mobile left drawer', states: 'expanded, collapsed (1:1 pill indicator), tooltip, mobile drawer' },
  { id: 'WlVerticalTabs', group: 'nav-layout', source: 'web/src/components/ui/WlVerticalTabs.vue', variants: 'collapsible left rail + right pane', states: 'active indicator, directional slide, height lock, narrow icon rail' },
  { id: 'WlPageHeader', group: 'nav-layout', source: 'web/src/components/ui/WlPageHeader.vue', variants: 'eyebrow / back / title / actions', states: 'default, long title wrap, narrow screen' },
  { id: 'WlReveal', group: 'nav-layout', source: 'web/src/components/ui/WlReveal.vue', variants: '0fr <-> 1fr CSS grid collapse', states: 'open, closed (inert + aria-hidden), reduced-motion' },
  { id: 'WlBadge', group: 'data-display', source: 'web/src/components/ui/WlBadge.vue', variants: 'neutral / primary / success / warning / info / error', states: 'text + optional dot; never color-only' },
  { id: 'WlKpiCard', group: 'data-display', source: 'web/src/components/ui/WlKpiCard.vue', variants: 'md / sm / mono', states: 'numeric, long text, missing value, hover lift' },
  { id: 'WlTable', group: 'data-display', source: 'web/src/components/ui/WlTable.vue', variants: 'searchable / sortable / paginated / clickable-rows', states: 'many rows, sort asc/desc, page jump, empty, no-match' },
  { id: 'WlChart', group: 'data-display', source: 'web/src/components/ui/WlChart.vue', variants: 'unified ChillRound font, 8-slot palette, richText tooltip', states: 'light/dark tone swap, resize, reduced-motion, forced-colors' },
  { id: 'WlChartCard', group: 'data-display', source: 'web/src/components/ui/WlChartCard.vue', variants: 'card / nested; bytes / count', states: 'chart, single-value fallback, reveal data table, loading, empty' },
  { id: 'WlTextTransition', group: 'data-display', source: 'web/src/components/ui/WlTextTransition.vue', variants: 'kind: content / number; 11 text styles', states: 'WAAPI ghost, Canvas dot-matrix, FLIP sync, locale lock' },
  { id: 'WlCommandPalette', group: 'feedback-icons', source: 'web/src/components/ui/WlCommandPalette.vue', variants: 'Ctrl/Cmd+K command palette / shortcut sheet', states: 'fuzzy filter, arrow nav, Enter run, Escape close' },
  { id: 'WlDialog', group: 'feedback-icons', source: 'web/src/components/ui/WlDialog.vue', variants: 'primary / danger; default / wide / large; persistent', states: 'open, close, focus trap, Escape, focus restore, htab height lock' },
  { id: 'WlConfirmDialog', group: 'feedback-icons', source: 'web/src/components/ui/WlConfirmDialog.vue', variants: 'primary / danger', states: 'confirm, cancel, busy loading hold' },
  { id: 'WlEmptyState', group: 'feedback-icons', source: 'web/src/components/ui/WlEmptyState.vue', variants: 'default / compact; action slot', states: 'first empty, no match, next action' },
  { id: 'WlErrorState', group: 'feedback-icons', source: 'web/src/components/ui/WlErrorState.vue', variants: 'retryable / static', states: 'error copy + retry action' },
  { id: 'WlSkeleton', group: 'feedback-icons', source: 'web/src/components/ui/WlSkeleton.vue', variants: 'line / table / kpi / chart / card', states: 'shimmer, reduced-motion' },
  { id: 'WlToast', group: 'feedback-icons', source: 'web/src/components/ui/WlToast.vue', variants: 'single elevated status toast', states: 'enter/leave, rAF scaleX countdown, hover/focus pause & reset' },
  { id: 'WlIcon', group: 'feedback-icons', source: 'web/src/components/ui/WlIcon.vue', variants: 'Lucide SVG mapping; size / strokeWidth', states: 'rounded caps & joins, icon-swap transition' },
]

export const TABLE_FIXTURE_ROWS = Array.from({ length: 18 }, (_, i) => ({
  id: `row-${i + 1}`,
  name: `fixed-sample-${String(i + 1).padStart(2, '0')}-plugin-module-long-name.wasm`,
  status: ['succeeded', 'running', 'queued', 'warning', 'failed'][i % 5],
  size: 2048 + i * 1792,
}))

export const CHART_DATA_ROWS = [
  { series: 'Fixed sample', label: 'module-a.wasm', value: '2.0 KB (2,048)' },
  { series: 'Fixed sample', label: 'long-module-b.wasm', value: '16.0 KB (16,384)' },
  { series: 'Fixed sample', label: 'component-c.wasm', value: '8.0 KB (8,192)' },
]

function bi(zh, en) {
  return `<span data-zh="${escapeAttr(zh)}" data-en="${escapeAttr(en)}">${escapeHtml(zh)}</span>`
}

export function escapeHtml(str) {
  return String(str)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
}

function escapeAttr(str) {
  return escapeHtml(str).replace(/'/g, '&#39;')
}

function cardWrap(entry, bodyHtml) {
  return `
  <section id="comp-${entry.id}" class="wl-card wl-card-spaced wl-dh-section" data-component="${entry.id}">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">${entry.id}</h2>
        <div class="wl-dh-comp-source"><code>${entry.source}</code></div>
      </div>
      <span class="wl-badge wl-badge-primary">${bi('交互组件', 'Interactive')}</span>
    </div>
    <div class="wl-section-sub">
      ${bi('变体：', 'Variants: ')}${escapeHtml(entry.variants)}<br>
      ${bi('状态：', 'States: ')}${escapeHtml(entry.states)}
    </div>
    ${bodyHtml}
  </section>`
}

function buildComponentBody(id) {
  switch (id) {
    case 'WlButton':
      return `
      <div class="wl-btn-row">
        <button type="button" class="wl-btn wl-btn-primary" data-demo-toast="primary">${iconSvg('plus', 16)}<span class="wl-btn-label">${bi('主操作', 'Primary')}</span></button>
        <button type="button" class="wl-btn wl-btn-tonal" data-demo-toast="tonal"><span class="wl-btn-label">${bi('次操作', 'Tonal')}</span></button>
        <button type="button" class="wl-btn wl-btn-outlined" data-demo-toast="outlined"><span class="wl-btn-label">${bi('描边', 'Outlined')}</span></button>
        <button type="button" class="wl-btn wl-btn-text" data-demo-toast="text"><span class="wl-btn-label">${bi('文本', 'Text')}</span></button>
        <button type="button" class="wl-btn wl-btn-danger" data-demo-toast="danger">${iconSvg('trash', 15)}<span class="wl-btn-label">${bi('危险示例', 'Danger')}</span></button>
        <button type="button" class="wl-btn wl-btn-icon" aria-label="Settings" data-wl-tooltip="Icon button">${iconSvg('settings', 16)}</button>
        <button type="button" class="wl-btn wl-btn-outlined wl-btn-sm"><span class="wl-btn-label">${bi('小尺寸', 'Small')}</span></button>
        <button type="button" class="wl-btn wl-btn-outlined" disabled><span class="wl-btn-label">${bi('禁用', 'Disabled')}</span></button>
      </div>
      <div class="wl-panel">
        <div class="wl-row">
          <button type="button" id="demo-btn-loading-trigger" class="wl-btn wl-btn-primary" data-min-loading="720">
            <span class="wl-btn-icon-slot" style="width:16px;height:16px">${iconSvg('build', 16)}</span>
            <span class="wl-btn-label">${bi('触发最小加载保持 (720ms)', 'Trigger loading hold (720ms)')}</span>
          </button>
          <span class="wl-section-sub">${bi('点击锁定 minWidth 并保持最短加载时长，避免闪烁与布局跳动。', 'Locks minWidth and holds spinner for minLoadingMs to avoid thrashing and layout shift.')}</span>
        </div>
      </div>`

    case 'WlInput':
      return `
      <div class="wl-grid-2">
        <div class="wl-input-root" data-wl-input>
          <div class="wl-input-wrap">
            <span class="wl-input-prefix">${iconSvg('file', 16)}</span>
            <div class="wl-input-field">
              <input class="wl-input-native" type="text" value="very-long-component-example-name-for-wasmline.wasm" aria-label="Text input example">
              <span class="wl-input-fx-layer" aria-hidden="true"></span>
            </div>
            <button type="button" class="wl-input-action" data-input-clear aria-label="Clear">${iconSvg('close', 14)}</button>
            <button type="button" class="wl-input-action" data-input-copy aria-label="Copy">${iconSvg('copy', 15)}</button>
          </div>
        </div>
        <div class="wl-input-root" data-wl-input>
          <div class="wl-input-wrap is-error">
            <div class="wl-input-field">
              <input class="wl-input-native" type="text" value="invalid-target-id" aria-invalid="true" aria-label="Error input example">
              <span class="wl-input-fx-layer" aria-hidden="true"></span>
            </div>
          </div>
          <span class="wl-field-error" role="alert">${bi('需要完整输入格式', 'Complete input format required')}</span>
        </div>
        <div class="wl-input-root" data-wl-input>
          <div class="wl-input-wrap">
            <div class="wl-input-field">
              <input class="wl-input-native" type="text" value="sha256:9f86d081884c7d659a2feaa0c55ad015" readonly aria-label="Readonly input">
              <span class="wl-input-fx-layer" aria-hidden="true"></span>
            </div>
            <button type="button" class="wl-input-action" data-input-copy aria-label="Copy">${iconSvg('copy', 15)}</button>
          </div>
        </div>
        <div class="wl-input-root">
          <div class="wl-input-wrap is-disabled">
            <div class="wl-input-field">
              <input class="wl-input-native" type="text" value="Disabled value" disabled aria-label="Disabled input">
            </div>
          </div>
        </div>
      </div>`

    case 'WlNumberInput':
      return `
      <div class="wl-grid-2">
        <div class="wl-input-root" data-wl-number data-min="1" data-max="10" data-step="1">
          <div class="wl-input-wrap">
            <div class="wl-input-field">
              <input class="wl-input-native" type="number" value="4" min="1" max="10" step="1" aria-label="Number stepper example">
              <span class="wl-input-fx-layer" aria-hidden="true"></span>
            </div>
            <div class="wl-stepper">
              <button type="button" class="wl-input-action" data-step-delta="-1" aria-label="Decrease">${iconSvg('minus', 14)}</button>
              <button type="button" class="wl-input-action" data-step-delta="1" aria-label="Increase">${iconSvg('plus', 14)}</button>
            </div>
          </div>
        </div>
        <div class="wl-input-root">
          <div class="wl-input-wrap is-disabled">
            <div class="wl-input-field">
              <input class="wl-input-native" type="number" value="1" disabled aria-label="Disabled number input">
            </div>
            <div class="wl-stepper">
              <button type="button" class="wl-input-action" disabled aria-label="Decrease">${iconSvg('minus', 14)}</button>
              <button type="button" class="wl-input-action" disabled aria-label="Increase">${iconSvg('plus', 14)}</button>
            </div>
          </div>
        </div>
      </div>`

    case 'WlPasswordInput':
      return `
      <div class="wl-grid-2">
        <div class="wl-input-root" data-wl-password>
          <div class="wl-input-wrap">
            <span class="wl-input-prefix">${iconSvg('key', 16)}</span>
            <div class="wl-input-field">
              <input class="wl-input-native" type="password" value="fixed-reference-secret-token" autocomplete="off" aria-label="Password input example">
              <span class="wl-input-fx-layer" aria-hidden="true"></span>
            </div>
            <button type="button" class="wl-input-action" data-password-toggle aria-pressed="false" aria-label="Toggle visibility">${iconSvg('eye', 16)}</button>
          </div>
        </div>
        <div class="wl-input-root">
          <div class="wl-input-wrap is-disabled">
            <span class="wl-input-prefix">${iconSvg('key', 16)}</span>
            <div class="wl-input-field">
              <input class="wl-input-native" type="password" value="" placeholder="Disabled password" disabled aria-label="Disabled password input">
            </div>
          </div>
        </div>
      </div>`

    case 'WlSelect':
      return `
      <div class="wl-grid-3">
        <div class="wl-select" data-wl-select data-value="pulley64">
          <button type="button" class="wl-select-trigger" role="combobox" aria-expanded="false" aria-haspopup="listbox">
            <span class="wl-select-value">pulley64</span>
            <span class="wl-select-chevron">${iconSvg('chevron', 15)}</span>
          </button>
          <div class="wl-select-popover wl-glass-strong" role="listbox" hidden>
            <button type="button" class="wl-select-option is-selected" role="option" data-option-value="pulley64"><span>pulley64</span>${iconSvg('check', 15, 2.6)}</button>
            <button type="button" class="wl-select-option" role="option" data-option-value="x86_64-linux"><span>x86_64-linux</span></button>
            <button type="button" class="wl-select-option" role="option" data-option-value="aarch64-macos"><span>aarch64-macos</span></button>
            <button type="button" class="wl-select-option" role="option" data-option-value="aarch64-linux"><span>aarch64-linux</span></button>
          </div>
        </div>
        <div class="wl-select">
          <button type="button" class="wl-select-trigger" disabled>
            <span class="wl-select-value">pulley64 (disabled)</span>
            <span class="wl-select-chevron">${iconSvg('chevron', 15)}</span>
          </button>
        </div>
        <div class="wl-select" data-wl-select data-value="">
          <button type="button" class="wl-select-trigger" role="combobox" aria-expanded="false" aria-haspopup="listbox">
            <span class="wl-select-value wl-select-placeholder">${bi('暂无可选项', 'No options')}</span>
            <span class="wl-select-chevron">${iconSvg('chevron', 15)}</span>
          </button>
          <div class="wl-select-popover wl-glass-strong" role="listbox" hidden>
            <div class="wl-select-empty">${bi('暂无可选项', 'No options')}</div>
          </div>
        </div>
      </div>`

    case 'WlCheckbox':
      return `
      <div class="wl-row">
        <span class="wl-checkbox is-checked" role="checkbox" tabindex="0" aria-checked="true" data-wl-checkbox>
          <span class="wl-checkbox-box"><span class="wl-checkbox-icon wl-checkbox-icon-check">${iconSvg('check', 13, 3)}</span><span class="wl-checkbox-icon wl-checkbox-icon-dash">${iconSvg('minus', 13, 3)}</span></span>
          <span class="wl-checkbox-text"><span>${bi('交互复选框', 'Interactive checkbox')}</span><span class="wl-checkbox-desc">${bi('点击或按空格切换', 'Click or press Space')}</span></span>
        </span>
        <span class="wl-checkbox is-indeterminate" role="checkbox" tabindex="0" aria-checked="mixed" data-wl-checkbox="indeterminate">
          <span class="wl-checkbox-box"><span class="wl-checkbox-icon wl-checkbox-icon-check">${iconSvg('check', 13, 3)}</span><span class="wl-checkbox-icon wl-checkbox-icon-dash">${iconSvg('minus', 13, 3)}</span></span>
          <span class="wl-checkbox-text"><span>${bi('部分选中', 'Indeterminate')}</span></span>
        </span>
        <span class="wl-checkbox is-checked is-disabled" role="checkbox" tabindex="-1" aria-checked="true" aria-disabled="true">
          <span class="wl-checkbox-box"><span class="wl-checkbox-icon wl-checkbox-icon-check">${iconSvg('check', 13, 3)}</span></span>
          <span class="wl-checkbox-text"><span>${bi('禁用已选', 'Disabled checked')}</span></span>
        </span>
      </div>`

    case 'WlCheckCard':
      return `
      <div class="wl-row">
        <button type="button" class="wl-check-card is-checked" aria-pressed="true" data-wl-check-card>
          <span class="wl-check-card-box"><span class="wl-check-card-icon">${iconSvg('check', 11, 3)}</span></span>
          <span class="wl-check-card-body"><span>pulley64</span><span class="wl-check-card-desc">${bi('便携字节码目标', 'Portable bytecode target')}</span></span>
        </button>
        <button type="button" class="wl-check-card" aria-pressed="false" data-wl-check-card>
          <span class="wl-check-card-box"><span class="wl-check-card-icon">${iconSvg('check', 11, 3)}</span></span>
          <span class="wl-check-card-body"><span>aarch64-linux</span><span class="wl-check-card-desc">${bi('ARM64 原生目标', 'ARM64 native target')}</span></span>
        </button>
        <button type="button" class="wl-check-card" disabled>
          <span class="wl-check-card-box"><span class="wl-check-card-icon">${iconSvg('check', 11, 3)}</span></span>
          <span class="wl-check-card-body"><span>${bi('禁用目标', 'Disabled target')}</span></span>
        </button>
      </div>`

    case 'WlCheckGroup':
      return `
      <div class="wl-check-group-wrap" data-wl-check-group>
        <div class="wl-check-group-actions">
          <div class="wl-batch-toggle is-partial" role="group" aria-label="Batch selection">
            <span class="wl-batch-toggle-thumb" aria-hidden="true"></span>
            <button type="button" class="wl-batch-toggle-btn" data-batch-action="all" aria-pressed="false">${iconSvg('check-all', 13)}<span>${bi('全选', 'Select all')}</span></button>
            <button type="button" class="wl-batch-toggle-btn" data-batch-action="none" aria-pressed="false">${iconSvg('eraser', 13)}<span>${bi('取消全选', 'Clear all')}</span></button>
          </div>
          <span class="wl-batch-count wl-mono" data-batch-count>2 / 5</span>
        </div>
        <div class="wl-check-group is-grid">
          ${['pulley64', 'x86_64-linux', 'aarch64-linux', 'x86_64-macos', 'aarch64-macos'].map((opt, idx) => `
            <button type="button" class="wl-check-card ${idx < 2 ? 'is-checked' : ''}" aria-pressed="${idx < 2}" data-group-item="${opt}">
              <span class="wl-check-card-box"><span class="wl-check-card-icon">${iconSvg('check', 11, 3)}</span></span>
              <span class="wl-check-card-body"><span>${opt}</span></span>
            </button>`).join('')}
        </div>
      </div>`

    case 'WlSwitch':
      return `
      <div class="wl-row">
        <div class="wl-switch-field" data-wl-switch>
          <button type="button" class="wl-switch is-on" role="switch" aria-checked="true" aria-label="Interactive switch">
            <span class="wl-switch-thumb" aria-hidden="true"></span>
          </button>
          <span class="wl-switch-text"><span>${bi('平滑布局动画', 'Smooth layout motion')}</span><span class="wl-switch-desc">${bi('点击切换开关状态', 'Click to toggle state')}</span></span>
        </div>
        <div class="wl-switch-field is-disabled">
          <button type="button" class="wl-switch" role="switch" aria-checked="false" disabled aria-label="Disabled switch">
            <span class="wl-switch-thumb" aria-hidden="true"></span>
          </button>
          <span class="wl-switch-text"><span>${bi('禁用开关', 'Disabled switch')}</span></span>
        </div>
      </div>`

    case 'WlSlider':
      return `
      <div class="wl-grid-2">
        <div class="wl-field">
          <div class="wl-spread">
            <span class="wl-field-label">${bi('交互滑块（点击平滑滑行 / 拖拽 >4px 即时跟手）', 'Interactive slider (click glides / drag >4px instant)')}</span>
            <span class="wl-motion-value wl-mono" id="demo-slider-val">64%</span>
          </div>
          <div class="wl-slider-control" data-wl-slider data-output="demo-slider-val" data-unit="%">
            <div class="wl-slider-track" aria-hidden="true">
              <div class="wl-slider-fill" style="width:64%"></div>
              <div class="wl-slider-thumb" style="left:64%"></div>
            </div>
            <input class="wl-slider-native" type="range" min="0" max="100" step="1" value="64" aria-label="Interactive slider">
          </div>
        </div>
        <div class="wl-field">
          <span class="wl-field-label">${bi('禁用状态', 'Disabled state')}</span>
          <div class="wl-slider-control is-disabled">
            <div class="wl-slider-track" aria-hidden="true">
              <div class="wl-slider-fill" style="width:35%"></div>
              <div class="wl-slider-thumb" style="left:35%"></div>
            </div>
            <input class="wl-slider-native" type="range" min="0" max="100" value="35" disabled aria-label="Disabled slider">
          </div>
        </div>
      </div>`

    case 'WlFileDropzone':
      return `
      <div class="wl-grid-2">
        <div class="wl-dropzone-wrap" id="demo-dropzone-wrap">
          <div class="wl-dropzone" id="demo-dropzone" tabindex="0" role="button" aria-label="Select file example">
            <input class="wl-dropzone-input" type="file" accept=".wasm" id="demo-dropzone-input">
            <div class="wl-dropzone-empty" id="demo-dropzone-stage">
              <span class="wl-dropzone-icon">${iconSvg('upload', 20)}</span>
              <span class="wl-dropzone-title">${bi('点击选择或拖拽示例 .wasm 文件', 'Click or drop a sample .wasm file')}</span>
              <span class="wl-dropzone-hint">${bi('仅浏览器本地演示，不上传至任何服务器', 'Local browser preview only; never uploaded')}</span>
            </div>
          </div>
          <button type="button" class="wl-btn wl-btn-icon wl-btn-sm wl-dropzone-clear" id="demo-dropzone-clear" hidden aria-label="Clear file">${iconSvg('close', 14)}</button>
        </div>
        <div class="wl-dropzone-wrap">
          <div class="wl-dropzone is-error">
            <div class="wl-dropzone-empty">
              <span class="wl-dropzone-icon">${iconSvg('warning', 20)}</span>
              <span class="wl-dropzone-title">${bi('格式校验失败示例', 'Validation error state')}</span>
              <span class="wl-dropzone-hint">${bi('仅支持 .wasm 文件（最大 1 MB）', 'Only .wasm files up to 1 MB')}</span>
            </div>
          </div>
          <span class="wl-field-error" role="alert">${bi('文件扩展名不受支持', 'Unsupported file extension')}</span>
        </div>
      </div>`

    case 'WlSidebar':
      return `
      <div class="wl-dh-sidebar-frame">
        <div class="wl-row">
          <button type="button" class="wl-btn wl-btn-tonal wl-btn-sm" id="demo-sidebar-toggle">${iconSvg('chevron-left', 14)}<span class="wl-btn-label">${bi('切换示例侧栏折叠', 'Toggle preview sidebar')}</span></button>
          <span class="wl-section-sub">${bi('本页面左侧即采用真实玻璃态 WlSidebar，下方提供独立折叠与指示条演示。', 'The page shell uses the real glassmorphic WlSidebar; below is an embedded collapsible demo.')}</span>
        </div>
        <aside class="wl-sidebar" id="demo-embedded-sidebar" aria-label="Embedded sidebar preview">
          <div class="wl-sidebar-header">
            <div class="wl-brand">
              <span class="wl-brand-mark"><img src="assets/brand-icon.png" alt="" class="wl-brand-mark-img" width="38" height="38"></span>
              <span class="wl-brand-text">
                <span class="wl-brand-title-row"><span class="wl-brand-title">wasmline-ui</span><span class="wl-brand-version">v1.0.5</span></span>
                <span class="wl-brand-sub">Design Preview</span>
              </span>
            </div>
          </div>
          <nav class="wl-sidebar-nav" data-embedded-nav>
            <div class="wl-sidebar-indicator" data-embedded-indicator aria-hidden="true"></div>
            <div class="wl-sidebar-group">
              <div class="wl-sidebar-group-header"><span class="wl-sidebar-group-label">${bi('示例导航', 'Example Nav')}</span><span class="wl-sidebar-group-divider"></span></div>
              <a href="#comp-WlSidebar" class="wl-sidebar-item is-active" data-embedded-item><span class="wl-sidebar-item-icon">${iconSvg('overview', 18)}</span><span class="wl-sidebar-item-label">${bi('总览', 'Overview')}</span></a>
              <a href="#comp-WlSidebar" class="wl-sidebar-item" data-embedded-item><span class="wl-sidebar-item-icon">${iconSvg('build', 18)}</span><span class="wl-sidebar-item-label">${bi('构建记录', 'Builds')}</span></a>
            </div>
            <div class="wl-sidebar-group">
              <div class="wl-sidebar-group-header"><span class="wl-sidebar-group-label">${bi('分析', 'Analysis')}</span><span class="wl-sidebar-group-divider"></span></div>
              <a href="#comp-WlSidebar" class="wl-sidebar-item" data-embedded-item><span class="wl-sidebar-item-icon">${iconSvg('wasm', 18)}</span><span class="wl-sidebar-item-label">${bi('Wasm 分析', 'Wasm Analysis')}</span></a>
            </div>
          </nav>
        </aside>
      </div>`

    case 'WlVerticalTabs':
      return `
      <div class="wl-vtabs" id="demo-vtabs">
        <div class="wl-vtabs-rail">
          <div class="wl-vtabs-list" role="tablist" aria-orientation="vertical" data-vtabs-list>
            <div class="wl-vtabs-indicator is-visible" data-vtabs-indicator style="transform:translateY(0px);height:42px"></div>
            <button type="button" role="tab" class="wl-vtabs-tab is-active" aria-selected="true" data-vtab="overview">
              <span class="wl-vtabs-icon">${iconSvg('overview', 16)}</span><span class="wl-vtabs-label">${bi('总览', 'Overview')}</span>
            </button>
            <button type="button" role="tab" class="wl-vtabs-tab" aria-selected="false" data-vtab="sections">
              <span class="wl-vtabs-icon">${iconSvg('layers', 16)}</span><span class="wl-vtabs-label">Sections</span><span class="wl-vtabs-count">14</span>
            </button>
            <button type="button" role="tab" class="wl-vtabs-tab" aria-selected="false" data-vtab="functions">
              <span class="wl-vtabs-icon">${iconSvg('code', 16)}</span><span class="wl-vtabs-label">Functions</span><span class="wl-vtabs-count">60</span>
            </button>
          </div>
          <div class="wl-vtabs-toggle">
            <button type="button" class="wl-vtabs-toggle-btn" data-vtabs-collapse aria-expanded="true">
              <span class="wl-vtabs-toggle-icon">${iconSvg('chevron-left', 15)}</span><span class="wl-vtabs-label">${bi('收起栏', 'Collapse')}</span>
            </button>
          </div>
        </div>
        <div class="wl-vtabs-content" data-vtabs-content>
          <div class="wl-vtabs-pane" data-vtab-pane>
            <div class="wl-panel">
              <div class="wl-section-title">${bi('总览视图（支持方向性滑动 + 高度锁）', 'Overview pane (directional slide + height lock)')}</div>
              <p class="wl-section-sub">${bi('点击上方或使用上下方向键、Home / End 切换页签，观察左侧指示条滑动与右侧方向过渡。', 'Click or use ArrowUp/ArrowDown/Home/End to observe the sliding rail indicator and directional content transition.')}</p>
            </div>
          </div>
        </div>
      </div>`

    case 'WlPageHeader':
      return `
      <div class="wl-panel">
        <div class="wl-page-header">
          <div class="wl-page-header-main">
            <div class="wl-page-eyebrow">Design Reference</div>
            <div class="wl-page-title-row"><h3 class="wl-page-title" style="font-size:22px;line-height:30px">${bi('带有较长标题的组件与页面说明示例', 'Page Header Example with Longer Wrapping Title')}</h3></div>
            <p class="wl-page-desc">${bi('展示 eyebrow 胶囊、主标题、说明与右侧操作区在桌面与窄屏下的排布。', 'Demonstrates eyebrow pill, title, description, and action slot across desktop and narrow viewports.')}</p>
          </div>
          <div class="wl-page-actions">
            <button type="button" class="wl-btn wl-btn-tonal wl-btn-sm" data-demo-toast="header">${iconSvg('sparkles', 14)}<span class="wl-btn-label">${bi('示例动作', 'Sample action')}</span></button>
          </div>
        </div>
      </div>`

    case 'WlReveal':
      return `
      <div class="wl-stack">
        <div>
          <button type="button" class="wl-btn wl-btn-outlined wl-btn-sm" id="demo-reveal-btn" aria-expanded="true">
            ${iconSvg('chevron-down', 14)}<span class="wl-btn-label">${bi('切换 0fr ↔ 1fr 网格展开', 'Toggle 0fr ↔ 1fr Grid Reveal')}</span>
          </button>
        </div>
        <div class="wl-reveal is-open" id="demo-reveal-box">
          <div class="wl-reveal-inner">
            <div class="wl-info-box">${bi('通过 display: grid 与 grid-template-rows: 0fr -> 1fr 实现无 JS 高度测量的展开/收起，收起时同步挂载 inert 与 aria-hidden。', 'Uses display: grid with grid-template-rows: 0fr -> 1fr without JS height measurement, applying inert and aria-hidden when collapsed.')}</div>
          </div>
        </div>
      </div>`

    case 'WlBadge':
      return `
      <div class="wl-row">
        <span class="wl-badge wl-badge-neutral">${bi('默认', 'Neutral')}</span>
        <span class="wl-badge wl-badge-primary">${bi('主色', 'Primary')}</span>
        <span class="wl-badge wl-badge-success"><span class="wl-badge-dot"></span>${bi('成功', 'Success')}</span>
        <span class="wl-badge wl-badge-warning"><span class="wl-badge-dot"></span>${bi('警告', 'Warning')}</span>
        <span class="wl-badge wl-badge-info"><span class="wl-badge-dot"></span>${bi('信息', 'Info')}</span>
        <span class="wl-badge wl-badge-error"><span class="wl-badge-dot"></span>${bi('错误', 'Error')}</span>
      </div>`

    case 'WlKpiCard':
      return `
      <div class="wl-kpi-grid wl-kpi-grid-3">
        <div class="wl-kpi-card">
          <div class="wl-kpi-head"><span class="wl-kpi-icon">${iconSvg('jobs', 18)}</span><span class="wl-kpi-label">${bi('固定示例数值', 'Sample metric')}</span></div>
          <div class="wl-kpi-value wl-mono">42</div>
          <div class="wl-kpi-sub">${bi('桌面端悬停上浮 -2px + 图标放大', 'Hover lifts -2px & scales icon')}</div>
        </div>
        <div class="wl-kpi-card">
          <div class="wl-kpi-head"><span class="wl-kpi-icon">${iconSvg('wasm', 18)}</span><span class="wl-kpi-label">${bi('长文本示例', 'Long text')}</span></div>
          <div class="wl-kpi-value is-sm">very-long-reference-module-name.wasm</div>
          <div class="wl-kpi-sub">${bi('自动换行不撑破卡片', 'Wraps cleanly without overflow')}</div>
        </div>
        <div class="wl-kpi-card">
          <div class="wl-kpi-head"><span class="wl-kpi-icon">${iconSvg('info', 18)}</span><span class="wl-kpi-label">${bi('缺失值示例', 'Missing value')}</span></div>
          <div class="wl-kpi-value">—</div>
          <div class="wl-kpi-sub">${bi('缺失数据不显示为 0', 'Missing values never render as 0')}</div>
        </div>
      </div>`

    case 'WlTable':
      return `
      <div class="wl-table-shell" id="demo-table-shell">
        <div class="wl-table-toolbar">
          <div class="wl-table-search">
            <div class="wl-input-root" data-wl-input>
              <div class="wl-input-wrap is-sm">
                <span class="wl-input-prefix">${iconSvg('search', 15)}</span>
                <div class="wl-input-field">
                  <input id="demo-table-search" class="wl-input-native" type="search" placeholder="Search module or status...">
                  <span class="wl-input-fx-layer" aria-hidden="true"></span>
                </div>
                <button type="button" class="wl-input-action" data-input-clear hidden aria-label="Clear">${iconSvg('close', 14)}</button>
              </div>
            </div>
          </div>
          <span class="wl-section-sub wl-mono" id="demo-table-summary"></span>
        </div>
        <div class="wl-table-wrap">
          <table class="wl-table" aria-label="Interactive component table">
            <thead>
              <tr>
                <th class="is-sortable" data-sort-key="name"><span class="wl-th-inner">${bi('示例模块', 'Sample module')}<span class="wl-sort-icon" data-sort-icon="name">${iconSvg('chevron-down', 13)}</span></span></th>
                <th class="is-sortable is-compact" data-sort-key="status"><span class="wl-th-inner">${bi('状态', 'Status')}<span class="wl-sort-icon" data-sort-icon="status">${iconSvg('chevron-down', 13)}</span></span></th>
                <th class="is-sortable is-right is-compact" data-sort-key="size"><span class="wl-th-inner">${bi('字节数', 'Bytes')}<span class="wl-sort-icon" data-sort-icon="size">${iconSvg('chevron-down', 13)}</span></span></th>
              </tr>
            </thead>
            <tbody id="demo-table-body"></tbody>
          </table>
        </div>
        <div class="wl-table-footer">
          <span class="wl-section-sub">${bi('点击表头排序、点击行触发 Toast、输入页码跳转。', 'Click headers to sort, rows for toast, or jump to page.')}</span>
          <div class="wl-table-pagination" id="demo-table-pagination"></div>
        </div>
      </div>`

    case 'WlChart':
      return `
      <div class="wl-panel">
        <img class="wl-dh-chart-img" src="snapshots/WlChart-0-light.png" data-ref-image="chart" data-ref-light="snapshots/WlChart-0-light.png" data-ref-dark="snapshots/WlChart-0-dark.png" alt="WlChart light/dark snapshot">
        <p class="wl-section-sub">${bi('明暗切换时自动替换对应的真实 ECharts 渲染快照；无轴线/无刻度、圆角柱状渐变、richText 提示框。', 'Automatically swaps real ECharts light/dark snapshots on tone change; axisless grid, rounded bars, richText tooltips.')}</p>
      </div>`

    case 'WlChartCard':
      return `
      <div class="wl-grid-2">
        <div class="wl-panel">
          <div class="wl-section-head">
            <div class="wl-section-head-main"><h3 class="wl-section-title">${bi('固定示例数据', 'Sample chart data')}</h3><div class="wl-section-sub">${bi('附同源数据表 · WlReveal 展开', 'Paired data table via WlReveal')}</div></div>
          </div>
          <img class="wl-dh-chart-img" src="snapshots/WlChartCard-0-light.png" data-ref-image="chartcard" data-ref-light="snapshots/WlChartCard-0-light.png" data-ref-dark="snapshots/WlChartCard-0-dark.png" alt="WlChartCard snapshot">
          <div class="wl-chart-data" data-chart-disclosure>
            <button type="button" class="wl-chart-data-toggle" aria-expanded="false">
              <span class="wl-chart-data-chevron">${iconSvg('chevron-right', 14)}</span>
              <span>${bi('查看图表数据 · 3 条', 'View chart data · 3 items')}</span>
            </button>
            <div class="wl-reveal" aria-hidden="true">
              <div class="wl-reveal-inner wl-chart-data-body" inert>
                <div class="wl-table-wrap">
                  <table class="wl-table"><thead><tr><th>Series</th><th>Item</th><th class="is-right">Size</th></tr></thead>
                  <tbody>${CHART_DATA_ROWS.map((r) => `<tr><td>${r.series}</td><td>${r.label}</td><td class="is-right wl-mono">${r.value}</td></tr>`).join('')}</tbody></table>
                </div>
              </div>
            </div>
          </div>
        </div>
        <div class="wl-stack">
          <div class="wl-panel">
            <div class="wl-section-title">${bi('单值降级面板', 'Single-value degradation')}</div>
            <span class="wl-section-sub">module-single.wasm</span>
            <span class="wl-kpi-value wl-mono">4.0 KB</span>
          </div>
          <div class="wl-panel">
            <div class="wl-section-title">${bi('加载骨架状态', 'Loading skeleton')}</div>
            <div class="wl-skeleton-bar wl-skeleton-chart" style="height:110px"></div>
          </div>
        </div>
      </div>`

    case 'WlTextTransition':
      return `
      <div class="wl-motion-stage" id="demo-text-trans-stage">
        <div class="wl-motion-stage-row">
          <div class="wl-motion-stage-copy">
            <div class="wl-motion-stage-title"><span id="demo-text-trans-content" class="wl-text-transition">Compatibility Matrix matched 4 AOT Profiles</span></div>
            <div class="wl-motion-stage-sub">${bi('数值通道：', 'Number channel: ')}<strong id="demo-text-trans-number" class="wl-text-transition wl-mono">184</strong> ms</div>
          </div>
          <div class="wl-btn-row-tight">
            <button type="button" class="wl-btn wl-btn-tonal wl-btn-sm" id="demo-text-trans-btn">${iconSvg('wand', 14)}<span class="wl-btn-label">${bi('切换文案与数值', 'Swap text & number')}</span></button>
          </div>
        </div>
      </div>`

    case 'WlCommandPalette':
      return `
      <div class="wl-row">
        <button type="button" class="wl-btn wl-btn-tonal" id="demo-open-cmd">${iconSvg('search', 16)}<span class="wl-btn-label">${bi('打开命令面板 (Ctrl/⌘+K)', 'Open Command Palette (Ctrl/⌘+K)')}</span></button>
        <span class="wl-section-sub">${bi('支持模糊检索设计系统视图、29 个共享组件及主题/语言快捷操作。', 'Fuzzy-searches design-system views, all 29 shared components, and theme/locale quick actions.')}</span>
      </div>`

    case 'WlDialog':
      return `
      <div class="wl-row">
        <button type="button" class="wl-btn wl-btn-tonal" id="demo-open-dialog">${iconSvg('info', 16)}<span class="wl-btn-label">${bi('打开交互对话框（含焦点陷阱与水平页签高度锁）', 'Open interactive dialog (focus trap + htab height lock)')}</span></button>
      </div>`

    case 'WlConfirmDialog':
      return `
      <div class="wl-row">
        <button type="button" class="wl-btn wl-btn-danger" id="demo-open-confirm">${iconSvg('warning', 16)}<span class="wl-btn-label">${bi('打开危险确认弹窗（含确认 busy 态）', 'Open danger confirm dialog (with busy state)')}</span></button>
      </div>`

    case 'WlEmptyState':
      return `
      <div class="wl-empty-state is-compact">
        <span class="wl-empty-icon">${iconSvg('package', 22)}</span>
        <div class="wl-empty-title">${bi('固定空状态示例', 'Empty state example')}</div>
        <div class="wl-empty-desc">${bi('当列表为空或搜索无匹配时，明确说明原因并给出唯一清晰下一步。', 'Explains why no items exist and provides one clear next action.')}</div>
        <div class="wl-empty-action"><button type="button" class="wl-btn wl-btn-tonal wl-btn-sm" data-demo-toast="empty">${bi('执行下一步动作', 'Run next action')}</button></div>
      </div>`

    case 'WlErrorState':
      return `
      <div class="wl-error-state" role="alert">
        <div class="wl-error-state-main">
          ${iconSvg('error', 18)}
          <div class="wl-error-state-body">
            <div class="wl-error-state-title">${bi('请求未完成示例', 'Request failed example')}</div>
            <div class="wl-error-state-msg">${bi('展示错误说明与明确重试按钮；点击重试仅触发示例 Toast，不发送网络请求。', 'Shows concrete error details and retry action; triggers sample toast without network calls.')}</div>
          </div>
        </div>
        <button type="button" class="wl-btn wl-btn-outlined wl-btn-sm" data-demo-toast="retry">${iconSvg('refresh', 14)}<span class="wl-btn-label">${bi('重试', 'Retry')}</span></button>
      </div>`

    case 'WlSkeleton':
      return `
      <div class="wl-stack">
        <div class="wl-skeleton-lines"><div class="wl-skeleton-bar wl-skeleton-line"></div><div class="wl-skeleton-bar wl-skeleton-line"></div></div>
        <div class="wl-kpi-grid wl-kpi-grid-3">
          ${[0, 1, 2].map(() => '<div class="wl-skeleton-kpi-card"><div class="wl-skeleton-bar wl-skeleton-kpi-label"></div><div class="wl-skeleton-bar wl-skeleton-kpi-val"></div><div class="wl-skeleton-bar wl-skeleton-kpi-sub"></div></div>').join('')}
        </div>
      </div>`

    case 'WlToast':
      return `
      <div class="wl-row">
        <button type="button" class="wl-btn wl-btn-tonal" id="demo-open-toast">${iconSvg('bell', 16)}<span class="wl-btn-label">${bi('显示 Toast（5s 倒计时 + 悬停暂停重置）', 'Show Toast (5s countdown + hover pause/reset)')}</span></button>
      </div>`

    case 'WlIcon':
      return `
      <div class="wl-dh-icon-grid">
        ${ICON_NAMES.map((name) => `<div class="wl-dh-icon-tile" data-wl-tooltip="name: ${name}">${iconSvg(name, 22)}<span>${name}</span></div>`).join('')}
      </div>`

    default:
      return ''
  }
}

export function renderComponentGroup(groupId) {
  const items = COMPONENT_CATALOG.filter((item) => item.group === groupId)
  const anchors = `<div class="wl-dh-comp-anchors">${items.map((item) => `<a class="wl-dh-anchor-pill" href="#comp-${item.id}">${item.id}</a>`).join('')}</div>`
  return anchors + `<div class="wl-dh-comp-grid">${items.map((entry) => cardWrap(entry, buildComponentBody(entry.id))).join('')}</div>`
}
