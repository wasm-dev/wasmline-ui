<p align="center">
  <img src="web/public/brand-icon.png" alt="wasmline-ui" width="76" height="76" />
</p>

<h1 align="center">wasmline-ui</h1>

<p align="center">
  wasmline 的单文件 AOT 构建、兼容矩阵、<code>manifest.wlm</code> 签名检查与 Wasm 分析工作台
</p>

<p align="center">
  <b>单 Rust 可执行文件</b>（内嵌 Vue 3 前端 + Axum API + SQLite + Worker） · 默认监听 <code>http://127.0.0.1:3475</code>
</p>

---

## 核心功能

- **AOT 构建中心**：上传 `.wasm` / Component，按 catalog 冻结编译参数生成 `.cwasm` / `.pwasm` 与内容寻址产物。
- **兼容矩阵与编译器管理**：按完整 Profile ID（`sha256:...`）精确校验兼容关系，在线管理各平台 Wasmtime 编译器缓存并支持流式下载进度与取消。
- **`manifest.wlm` 检查与签名**：解析 Protobuf 信封、校验 Ed25519 签名、使用服务端私钥生成签名包，并支持解析 GitHub Release 资产。
- **Wasm 结构与体积分析**：基于 `wasmparser` 提供 Section / Function / Import / Export 表格，以及 Donut、Treemap、Sunburst 与 AOT 体积对比图表。
- **在线自更新与服务管理**：支持流式后台更新、版本历史查看、自定义监听端口与 `systemd --user` / `launchd` 后台自启动管理。

---

## 界面概览

> 视觉体系采用左侧可折叠导航栏、4 层圆角表面、13 套预设配色 + 自定义 HSV 调色盘、明暗双主题、可配置动效中心以及寒蝉半圆体（支持自定义字体与字号）。

| 模块 | 界面说明 |
| --- | --- |
| **总览 & 构建中心** | 实时展示任务队列、编译日志 SSE 流、AOT generations / 目标平台可视化多选与本机推荐预设 |
| **兼容矩阵 & 编译器** | 条件查询矩阵、Profile × Target 产物覆盖热力图、编译器流式安装/取消与右上角下载管理 |
| **Wasm 分析 & 清单检查** | 左侧可折叠子页签切换总览 / Sections / Functions / Size & AOT 图表及 `manifest.wlm` 签名报告 |
| **设置工作室** | 外观与字体、动效配置（全局节奏 / 笔画粒子文字 / 图标 / 主题 / FLIP）、端口与后台自启、软件更新、内存与缓存清理 |

<table>
  <tr>
    <td align="center">
      <b>日间模式（Light）</b><br />
      <img src="design-h5/snapshots/WlChartCard-0-light.png" alt="Light UI Preview" width="420" />
    </td>
    <td align="center">
      <b>夜间模式（Dark）</b><br />
      <img src="design-h5/snapshots/WlChartCard-0-dark.png" alt="Dark UI Preview" width="420" />
    </td>
  </tr>
</table>

> 完整交互组件与明暗规范可在应用内访问 `/reference`，或运行 `node design-h5/server.mjs` 查看独立视觉参考页 [design-h5/index.html](design-h5/index.html)。

---

## 安装与更新

### 1. 一键安装脚本（Linux / macOS，推荐）

安装到 `~/.local/bin/wasmline-ui`，自动校验 SHA-256；安装后可直接在 Web 界面或命令行一键自更新：

```bash
curl -fsSL https://raw.githubusercontent.com/wasm-dev/wasmline-ui/main/scripts/install.sh | bash
```

国内网络可附带 GitHub 镜像前缀（仍按 Release SHA-256 校验）：

```bash
WASMLINE_UI_MIRROR=https://ghfast.top/ curl -fsSL https://raw.githubusercontent.com/wasm-dev/wasmline-ui/main/scripts/install.sh | bash
```

后续更新只需在网页点击右上角更新提示，或执行：

```bash
wasmline-ui update
```

### 2. Docker

```bash
docker run -d --name wasmline-ui -p 3475:3475 -v wasmline-data:/data ghcr.io/wasm-dev/wasmline-ui:latest
```

### 3. Windows / 手动下载

从 [GitHub Releases](https://github.com/wasm-dev/wasmline-ui/releases/latest) 下载对应平台的单文件归档（如 `wasmline-ui-v1.0.2-x86_64-pc-windows-msvc.zip`），解压即可运行。

### 4. Arch Linux（AUR，可选）

```bash
yay -S wasmline-ui-bin   # 预编译二进制（由 yay -Syu 统一升级，无需再使用内置自更新）
```

---

## 快速开始

```bash
# 启动并自动打开浏览器（默认 http://127.0.0.1:3475，端口被占用时自动回退可用端口）
wasmline-ui web

# 仅后台监听（局域网共享并自动生成 Bearer Token）
wasmline-ui web --lan --no-open

# 注册为用户级后台服务并开机自启（Linux: systemd --user / macOS: launchd）
wasmline-ui daemon install
wasmline-ui daemon status
wasmline-ui daemon restart

# 查看运行状态
wasmline-ui status
```

常用环境变量 / 参数：`--port`（`WASMLINE_UI_PORT`）、`--host`（`WASMLINE_UI_HOST`）、`--token`（`WASMLINE_UI_TOKEN`）、`--signing-key`（`WASMLINE_UI_SIGNING_KEY`）、`--github-token`（`WASMLINE_UI_GITHUB_TOKEN`）、`--offline`；完整参数请执行 `wasmline-ui serve --help`。

---

## 从源码构建

```bash
# 1. 构建嵌入前端
cd web && npm ci && npm run build && cd ..

# 2. 编译并启动单文件服务端
cargo run -p wasmline-ui-server --release -- web --no-open
```

- 架构与开发说明见 [docs/architecture.md](docs/architecture.md)
- 版本变更历史见 [changelog/1/0/CHANGELOG.md](changelog/1/0/CHANGELOG.md) 与 [changelog/0/1/CHANGELOG.md](changelog/0/1/CHANGELOG.md)
- 开源协议：[Apache-2.0](Cargo.toml)
