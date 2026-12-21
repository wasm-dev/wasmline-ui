# wasmline-ui design-h5

独立设计与组件参考页，展示全部 26 个共享 UI 导出的真实渲染快照。快照中的数据明确标为固定示例，不读取或修改业务数据。

## 查看

```bash
node design-h5/server.mjs
```

默认访问 `http://127.0.0.1:8081/`，可通过 `HOST` / `PORT` 覆盖。页面只引用本目录的字体与 PNG，没有第三方网络依赖。通过 HTTP 已验证；本次浏览器工具禁止 `file:` 协议，未验证直接打开文件。

真实交互、键盘、焦点与动态状态位于业务应用的 `/reference` 路径：启动 wasmline-ui 后访问 `http://127.0.0.1:8787/reference`。此路径使用真实 Vue 组件，但只包含固定示例，不调用业务 API。

## 内容

- 全部 26 个共享组件的源码路径、变体、适用状态与实际 DOM。
- 现有 13 套预设、明暗主题和自定义 RGB；参考页默认单色，与业务应用使用不同存储键。
- 左侧可折叠索引、窄屏编号索引、寒蝉半圆体、圆角与实际 CSS 角色。
- 图表的明暗 PNG 与相同数据的表格；图片是青绿主题快照，不在静态页重新计算。
- 实际对话框、确认执行中与通知的只读快照。
- 字体 OFL 与 Lucide / Feather 授权文本。

静态快照的按钮不执行业务操作。页面顶部的配色、明暗、RGB、索引和数据表展开控件可以操作。

## 同步方式

`web/src/design/` 与 `web/src/components/ui/` 是实现来源；根目录 `design-sync.json` 记录最后同步的 CSS 值、组件状态和源码摘要。

生成步骤：

1. 构建并启动实际应用，打开 `/reference`。
2. 在浏览器的 `evaluate_script` 中加载 `design-h5/capture.js` 的函数，分别保存明暗 JSON；捕获需要字体已加载、页面无横向溢出。
3. 对话框和通知被 Teleport 到页面外，需要另存其实际 DOM。`sync.py` 会读取 JSON 同目录中的 `dialog-light.json`、`confirm-light.json`、`confirm-busy-light.json`、`toast-light.json`（存在时）。
4. 编译已有的配色模块并导出 HTML：

```bash
# 使用项目已有 TypeScript，输出仅供参考页生成
./web/node_modules/.bin/tsc web/src/design/palettes.ts \
  --target ES2022 --module ES2022 --skipLibCheck \
  --outDir .refactor-output/guide-js

# LIGHT.json / DARK.json 替换为浏览器保存的文件
python -I design-h5/sync.py LIGHT.json DARK.json \
  .refactor-output/guide-js/palettes.js
```

Python 仅用于可选的开发者导出，不是构建或运行 wasmline-ui 的依赖。`sync.py` 保留源码命名，使用实际渲染的 DOM 和 Canvas 图像，不手工画相似组件。发布后的页面不依赖 Python、Vue 或 ECharts。

## 本次验证

2026-12-21：26 组件齐全；字体和两种图表图片加载；13 预设、明暗切换、RGB 与折叠索引可操作；1440 px / 390 px 页面无横向溢出。真实组件页检查了按钮加载宽度、对话框焦点、确认执行中与移动导航焦点恢复。
