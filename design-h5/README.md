# wasmline-ui design-h5

wasmline-ui 的独立视觉规范与组件参考页。零外部依赖，页面只引用本目录的寒蝉半圆体字体文件。

## 运行

直接打开 `design-h5/index.html`，或：

```bash
node design-h5/server.mjs
```

默认监听 `http://127.0.0.1:8081/`，可以用 `HOST` 和 `PORT` 环境变量覆盖。

## 内容

- 13 套预设配色 + 自定义 RGB，日间/夜间模式，450ms 软边圆形主题过渡与 720ms disc 回退
- 左侧悬浮导航栏、指示条滑动与页面切换过渡
- 色值角色、间距、圆角、玻璃/平面/Sheet/AppBar 材质层级
- 寒蝉半圆体字阶与排版规则
- 圆角线框图标系统
- 按钮、搜索、胶囊、分段控件、筛选、开关、滑块、设置行、徽章、空状态、进度、Dialog、Sheet、Toast、胶囊导航
- KPI 卡片、表格、兼容矩阵、柱状/环形/热力/树形图展示样式
- 动效时长、缓动曲线与 reduced-motion 规则

所有 CSS 变量使用 `--wl-*`，组件类名使用 `wl-*`，与 `web/src/design/app.css` 共用同一套 tokens。
