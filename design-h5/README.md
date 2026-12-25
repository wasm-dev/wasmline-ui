# wasmline-ui design-h5

独立可交互设计系统与组件参考页，基于已实现的 `web/src/design/`、`web/src/stores/theme.ts`、`web/src/stores/motion.ts`、`web/src/utils/motionEffects.ts` 与全部 29 个共享 UI 组件重构。不依赖 Vue/Vite/ECharts 运行时，无第三方网络请求，不读取或修改业务数据。

## 启动查看

```bash
node design-h5/server.mjs
```

默认监听 `http://127.0.0.1:8081/`（可通过 `HOST` / `PORT` 环境变量覆盖）。因为使用原生 ES Modules，请通过 HTTP 访问，勿用 `file://` 直接打开。

## 目录结构

- `index.html`：采用与主应用一致的 `.wl-app-shell`（玻璃态折叠侧栏 + 胶囊吸顶顶栏 + 视口边缘滚动渐隐 + Toast/Dialog/Tooltip 浮层）。
- `styles/design-system.css`：由 `design-h5/sync.py` 按 `web/src/design/app.css` 顺序合并全部 12 份 CSS 模块生成。
- `styles/showcase.css`：参考页专用展示网格与舞台样式，所有颜色/圆角/时长均引用 `--wl-*` Token。
- `scripts/palettes.js`：移植自 `web/src/design/palettes.ts`（13 套预设、自定义 3 种子色、3.5% 中性微染、20 步 WCAG ≥ 4.5:1 对比度迭代、字体栈构建）。
- `scripts/motion.js`：移植自 `web/src/stores/motion.ts`、`web/src/utils/motionEffects.ts` 与 `web/src/i18n.ts`（5 档节奏预设、6 通道动效分发、View Transition API 主题切换 + 圆盘降级、11 种文本过渡含 Canvas 2D 点阵粒子、祖先抵消 FLIP、全文语言切换过渡）。
- `scripts/icons.js`：圆角 Lucide 内联 SVG 映射，与 `WlIcon.vue` 保持一致。
- `scripts/components.js`：29 个共享组件元数据与交互演示模板。
- `scripts/app.js`：外壳导航、主题/排版控制、6 通道动效工作室、29 组件交互、模态焦点栈（`useModalFocus`）、滑动选中指示条（`useSelectionIndicator`）、全局截断提示层（`WlTooltipLayer`）与倒计时 Toast。
- `fonts/`、`assets/brand-icon.png`、`snapshots/`：本地寒蝉半圆体、品牌图标与图表明暗 PNG 快照。

## 覆盖范围

- **主题与排版**：14 套动态配色 + 自定义 3 种子色 RGB + 明暗切换（与主应用统一默认钴蓝雾灰 `cobalt` 配色与统一磨砂玻璃壳层，使用 `wl_ref_*` 独立存储键）+ 9 种光学玻璃卡片材质预览切换 + 4 套字体栈 + 13px–18px 字号比例缩放 + 4 层表面/6 档圆角/8 槽图表色 + 实时计算 Token 表。
- **6 通道动效工作室**：全局节奏预设与基准时长滑块、11 种文本过渡、7 种主题 View Transition、5 种 FLIP 布局缓动、8 种页面过渡、7 种图标切换、5 种面板过渡与 `prefers-reduced-motion` 降级。
- **全部 29 个共享 UI 组件**：含 `WlCommandPalette`、`WlSlider` 与 `WlTextTransition`，所有控件均可真实交互。

## 从 `web/src/design/` 同步样式与索引

当 `web/src/design/*.css` 或 `web/src/components/ui/index.ts` 有更新时，执行：

```bash
python3 -I design-h5/sync.py
```

该脚本会重新合并 `design-h5/styles/design-system.css`、同步 `assets/brand-icon.png` 与 `lucide-LICENSE.txt`，并更新根目录 `design-sync.json` 中的全部组件列表、CSS Token 与源码 SHA-256 摘要。
