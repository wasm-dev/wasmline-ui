<p align="center">
  <img src="web/public/brand-icon.png" alt="wasmline-ui" width="76" height="76" />
</p>

<h1 align="center">wasmline-ui</h1>

<p align="center">
  <a href="README.md">English</a> | <b>简体中文</b>
</p>

<p align="center">
  <a href="https://github.com/wasm-dev/wasmline">wasmline</a> 的单文件 Web 工作台，内嵌 Vue 3 前端、Axum HTTP API、SQLite 与构建工作线程，用于 AOT 编译（<code>.cwasm</code> / <code>.pwasm</code>）、兼容矩阵查询、<code>manifest.wlm</code> 签名检查与 Wasm 二进制分析。
</p>

## 界面预览

<p align="center">
  <img src="docs/images/overview-light-zh.png" alt="wasmline-ui 总览（日间模式）" width="100%" />
</p>

<p align="center">
  <img src="docs/images/matrix-dark-zh.png" alt="wasmline-ui 兼容矩阵（夜间模式）" width="100%" />
</p>

## 安装

### Linux / macOS（推荐）

安装到 `~/.local/bin/wasmline-ui`，自动校验 SHA-256，支持网页端与命令行原地自更新：

```bash
curl -fsSL https://raw.githubusercontent.com/wasm-dev/wasmline-ui/main/scripts/install.sh | bash
```

使用 GitHub 镜像前缀：

```bash
WASMLINE_UI_MIRROR=https://ghfast.top/ curl -fsSL https://raw.githubusercontent.com/wasm-dev/wasmline-ui/main/scripts/install.sh | bash
```

### Docker

```bash
docker run -d --name wasmline-ui -p 3475:3475 -v wasmline-data:/data ghcr.io/wasm-dev/wasmline-ui:latest
```

### Windows / 预编译压缩包

从 [GitHub Releases](https://github.com/wasm-dev/wasmline-ui/releases/latest) 下载对应平台归档（如 `wasmline-ui-v1.1.1-x86_64-pc-windows-msvc.zip`），解压运行即可。

### Arch Linux（AUR）

```bash
yay -S wasmline-ui-bin
```

安装至 `/usr/bin/wasmline-ui`，后续通过 `yay -Syu` 统一升级。

## 使用

```bash
# 启动服务并打开浏览器（默认监听 http://127.0.0.1:3475；端口占用时自动回退至可用端口）
wasmline-ui web

# 绑定 0.0.0.0 并自动生成 Bearer Token 保存至 <data-dir>/web.token
wasmline-ui web --lan --no-open

# 用户级后台服务（Linux: systemd --user，macOS: launchd）
wasmline-ui daemon install
wasmline-ui daemon status
wasmline-ui daemon restart

# 原地更新用户目录二进制
wasmline-ui update

# 检查本地服务健康状态
wasmline-ui status
```

常用参数与环境变量：`--host`（`WASMLINE_UI_HOST`）、`--port`（`WASMLINE_UI_PORT`）、`--token`（`WASMLINE_UI_TOKEN`）、`--signing-key`（`WASMLINE_UI_SIGNING_KEY`）、`--github-token`（`WASMLINE_UI_GITHUB_TOKEN`）、`--offline`（`WASMLINE_UI_OFFLINE`）。完整选项运行 `wasmline-ui serve --help`。

## 从源码构建

```bash
cd web && npm ci && npm run build && cd ..
cargo run -p wasmline-ui-server --release -- web --no-open
```

## 文档

- 架构说明：[docs/architecture.md](docs/architecture.md)
- 变更日志：[changelog/1/0/CHANGELOG.md](changelog/1/0/CHANGELOG.md) · [changelog/0/1/CHANGELOG.md](changelog/0/1/CHANGELOG.md)
- 开源协议：[Apache-2.0](Cargo.toml)
