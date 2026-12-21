# wasmline-ui

wasmline-ui 是 wasmline 的 AOT 构建、兼容矩阵、`manifest.wlm` 检查与 Wasm 分析平台。

- 单个 Rust 可执行文件同时提供 Web 前端、HTTP API、任务队列与构建 worker。
- 前端使用 Vue 3 + TypeScript + Vite + Pinia + Vue Router + ECharts，构建后嵌入二进制。
- 通过 wasmline 定制的 Wasmtime 编译器生成 `.cwasm` / `.pwasm`，按 profile ID 精确校验兼容性。
- 支持解析和签名 `manifest.wlm`，支持 Wasm/Component 结构分析、大小分析与 GitHub Release 解析。
- 视觉规范位于 [design-h5/index.html](design-h5/index.html)，全部文本使用寒蝉半圆体。

## 安装单文件可执行程序（推荐）

从 GitHub Release 下载对应平台的单文件二进制，不需要安装 Docker、Node 或 Rust：

```bash
# Linux x86_64
curl -fL -o wasmline-ui.tar.gz \
  https://github.com/wasm-dev/wasmline-ui/releases/latest/download/wasmline-ui-v0.1.11-x86_64-unknown-linux-gnu.tar.gz
tar -xzf wasmline-ui.tar.gz wasmline-ui
chmod +x wasmline-ui
./wasmline-ui web --addr 127.0.0.1:3475 --no-open
```

macOS 使用 `wasmline-ui-v0.1.11-aarch64-apple-darwin.tar.gz` / `wasmline-ui-v0.1.11-x86_64-apple-darwin.tar.gz`，Windows 使用 `wasmline-ui-v0.1.11-x86_64-pc-windows-msvc.zip`。也可以先 `mv wasmline-ui ~/.local/bin/` 安装到 PATH。仓库为 private 时需要先登录有权限的 GitHub 账号或用 `gh release download`。

二进制内嵌前端和 API，默认监听 `http://127.0.0.1:3475/`（若 3475 已被占用会自动回退到 `3476–3480`、`8787` 或系统空闲端口）；`wasmline-ui web` 默认自动打开浏览器。

## 自更新（无需 yay / 包管理器）

Web 端实时自动更新检查默认开启（默认 1 分钟检测一次，服务端基于 GitHub `If-None-Match` ETag `304` 缓存避免 API 限流），可在「设置 → 服务与端口 → 软件更新」中调整检测频率或关闭。检测到新版本后，右上角会显示更新提示胶囊，点击弹出变更日志对话框查看更新内容并一键在线更新与重启（即使当前运行于 `/usr/bin/wasmline-ui`，也可直接在线安装至 `~/.local/bin/wasmline-ui` 并自动重启切换）。版本变更日志按 `changelog/<major>/<minor>/CHANGELOG.md` 维护，发布工作流会自动同步到 GitHub Release。

```bash
# 仅检查是否有新版本
wasmline-ui update check

# 下载最新 Release、校验 SHA-256、原子替换当前可执行文件并重启运行中的 daemon
wasmline-ui update

# 通过 GitHub 镜像加速下载（仍按 Release SHA-256 校验）
wasmline-ui update --mirror https://ghfast.top/

# 如果当前是从 AUR/pacman 安装在 /usr/bin/wasmline-ui，可一键迁移到 ~/.local/bin/wasmline-ui
wasmline-ui update --user
```

## 从 AUR 安装（Arch Linux）

Arch Linux 可使用 AUR 上的两个包：`wasmline-ui-bin` 直接使用 GitHub Release 中的预编译二进制，`wasmline-ui` 从发布标签源码构建。

```bash
# 预编译二进制（推荐）
paru -S wasmline-ui-bin

# 或从源码构建
paru -S wasmline-ui
```

## 从源码构建

### 1. 构建前端

```bash
cd web
npm install
npm run build
```

### 2. 运行服务端

单二进制直接包含 Web 页面、HTTP API 和构建 worker，不需要额外启动前端服务。

本地调试可不加 `--release`（编译更快、运行稍慢）；发行或部署时加 `--release`（二进制更小、运行更快）。以下命令按需取舍 `--release`：

```bash
# 本地调试：不自动打开浏览器
cargo run -p wasmline-ui-server -- web --no-open --addr 127.0.0.1:8787

# 打开浏览器并启动（release 发行版）
cargo run -p wasmline-ui-server --release -- web

# 仅前台运行，不自动打开浏览器
cargo run -p wasmline-ui-server --release -- web --no-open --addr 127.0.0.1:8787

# 或使用 serve 子命令
cargo run -p wasmline-ui-server --release -- serve --host 127.0.0.1 --port 8787

# 兼容无子命令写法
cargo run -p wasmline-ui-server --release -- --host 127.0.0.1 --port 8787 --open
```

`web --lan` 绑定 `0.0.0.0` 并自动生成/复用 `<data-dir>/web.token` 的 Bearer token，适合局域网访问；`wasmline-ui status --addr 127.0.0.1:8787` 可探测运行状态。

### 3. 用户级后台服务

Linux 使用 systemd --user，macOS 使用 launchd：

```bash
wasmline-ui daemon install --host 127.0.0.1 --port 8787
wasmline-ui daemon status
wasmline-ui daemon restart
wasmline-ui daemon stop
wasmline-ui daemon uninstall
```

### 4. 常用参数

```text
--host <HOST>             监听地址，默认 127.0.0.1（环境变量 WASMLINE_UI_HOST）
--port <PORT>             监听端口，默认 8787（WASMLINE_UI_PORT）
--wasmline-home <DIR>     默认 ~/.wasmline（WASMLINE_HOME）
--data-dir <DIR>          UI 数据目录，默认 <wasmline-home>/ui
--cache-dir <DIR>         编译器缓存目录，默认 <wasmline-home>/toolchains/wasmtime/compiler-assets
--token <TOKEN>           启用 Bearer token 认证（WASMLINE_UI_TOKEN）
--signing-key <HEX>       Ed25519 私钥（32 字节 seed hex 或 64 字节 key hex），用于签名 manifest.wlm（WASMLINE_UI_SIGNING_KEY）
--trusted-keys <LIST>     逗号分隔的 Ed25519 公钥 hex，用于验证 manifest.wlm 签名（WASMLINE_UI_TRUSTED_KEYS）
--offline                 离线模式，禁止下载编译器与 GitHub 访问（WASMLINE_UI_OFFLINE）
--build-host <HOST>       指定编译器资产 buildHost，默认自动检测（WASMLINE_UI_BUILD_HOST）
--github-token <TOKEN>    访问私有 GitHub 仓库或提升速率限制（WASMLINE_UI_GITHUB_TOKEN）
--open                    启动后打开浏览器
--max-upload-bytes <N>    上传大小上限，默认 256 MiB
--max-concurrent-jobs <N> 并发构建任务数，默认 2
```

本地开发时可分别运行：

```bash
# 终端 1：Rust API（开发时前端由 vite 代理）
cargo run -p wasmline-ui-server

# 终端 2：Vite 开发服务器，代理 /api 到 127.0.0.1:8787
cd web && npm run dev
```

## Docker 与部署

本地构建并运行：

```bash
docker build -t wasmline-ui .
docker run --rm -p 8787:8787 -v wasmline-data:/data wasmline-ui
```

容器内 `WASMLINE_HOME=/data`，建议将 `/data` 挂载为持久卷，保存 SQLite、产物、包与编译器缓存。

推送到 `main` 或 `v*` tag 时，`.github/workflows/container.yml` 会构建并推送镜像到 GitHub Container Registry：

```bash
docker pull ghcr.io/wasm-dev/wasmline-ui:latest
docker run --rm -p 8787:8787 -v wasmline-data:/data ghcr.io/wasm-dev/wasmline-ui:latest
```

部署到服务器时建议通过环境变量配置 `WASMLINE_UI_TOKEN`、`WASMLINE_UI_SIGNING_KEY` 和反向代理 HTTPS。

## 目录

```text
design-h5/                    独立视觉参考页（零外部依赖）
crates/wasmline-ui-proto/     manifest.wlm Protobuf 结构
crates/wasmline-ui-core/      profile、catalog、编译参数、manifest 签名、wasmparser 分析
crates/wasmline-ui-server/    Axum API、任务队列、worker、编译器缓存、GitHub 解析
web/                          Vue 3 前端
```

## 核心行为

### AOT 构建

1. 上传 `.wasm` / component wasm，选择执行模型、调用协议、generation、backend、target。
2. 服务端根据 catalog 解析 profile，按 `aot-compatibility-lock.json` 下载或复用对应 buildHost 的 wasmline 定制 Wasmtime 编译器。
3. 校验 archive 与 executable 的 SHA-256、`wasmtime --version` 和 `compile` 子命令，然后以与 wasmline 构建工具一致的冻结参数运行 `wasmtime compile`。
4. 产物按 SHA-256 写入内容寻址存储；同一输入的多次构建结果可复用于分析页的大小对比。
5. 通过 `/api/wlm/sign` 使用服务端配置的 Ed25519 私钥生成 `manifest.wlm`。

### 兼容策略

- profile ID 使用与 wasmline 完全相同的字段、排序和 domain 前缀计算：`sha256:...`。
- 运行时/加载器只按完整 profile ID 精确匹配，不放宽 AOT 兼容性。
- catalog 历史保持 append-only，不通过 UI 修改已发布 generation/profile。

### Wasm 分析

- 支持 core module 与 component model 二进制解析（wasmparser 0.264）。
- 输出 section 大小与偏移、import/export、函数体大小与指令数、自定义段、名称段、特性推断、校验错误。
- 前端提供表格排序/筛选/分页、treemap、sunburst、环形图、柱状图和 AOT 产物大小对比。

## 安全配置

- 配置 `--token` / `WASMLINE_UI_TOKEN` 后，除 `/api/health` 外的全部 API（包括读接口、下载和 SSE）要求 `Authorization: Bearer <token>`。
- 签名私钥只从服务端参数或环境变量读取，不通过公开 API 接收。
- 编译器下载仅接受 lock 中固定 URL、大小和 SHA-256；解压时阻止路径穿越。
- GitHub 解析仅允许 `https://github.com`、`https://raw.githubusercontent.com`，限制响应大小、重定向次数与超时。
- 构建子进程由任务 worker 调度；部署公开服务时建议将服务端放入容器并限制资源。

## 发布

版本号由根目录 `Cargo.toml` 的 `workspace.package.version` 与 `web/package.json` 共同声明，发布标签使用对应的 `v<版本>`。`main` 的 CI 通过后推送标签，`.github/workflows/release.yml` 构建 Linux、macOS 和 Windows 单文件二进制并创建 GitHub Release。

两个 AUR 包由同一工作流在构建成功后发布：`wasmline-ui` 从标签源码构建，`wasmline-ui-bin` 使用 Release 中的 Linux x86_64 压缩包。仓库 Actions Secret `AUR_SSH_KEY` 必须保存已在 AUR 账户登记公钥所对应的无口令私钥；缺少或无效时 AUR 发布会停止，不影响 GitHub Release。不要提交私钥。

发布脚本 `packaging/aur/publish.sh` 按标签更新版本和 SHA-256，并生成 `.SRCINFO` 后推送 AUR。需要单独重发 AUR 时，可手动运行 Release 工作流并填写已有标签；这不会重新构建 GitHub 资产。也可在本机使用 `packaging/aur/publish.sh <标签> 1 wasmline-ui wasmline-ui-bin`，默认读取 `~/.ssh/aur` 或显式的 `AUR_KEY_FILE`。

## 开发检查与组件参考

```bash
# 前端：类型、回归用例和嵌入资源
npm --prefix web run typecheck
npm --prefix web test
npm --prefix web run build

# 前端资源准备完成后检查 Rust
cargo test --workspace
cargo build --workspace
```

前端测试覆盖请求、SSE 分块、旧请求结果、轮询清理、构建参数、真实大小字段、表格与弹窗行为。Rust 测试覆盖 profile ID、冻结编译参数、canonical Protobuf / 签名、API 认证、上传、存储和任务状态。

应用中的 `/reference` 使用全部 26 个真实共享组件和明确标注的固定数据，不调用业务 API。独立参考页保留字体、13 套配色、左侧索引和明暗组件快照：

```bash
node design-h5/server.mjs
# 默认 http://127.0.0.1:8081/
```

架构说明见 [docs/architecture.md](docs/architecture.md)，本次重构的完整长任务提示词、阶段与实际验证分别见 [docs/refactor-prompt.md](docs/refactor-prompt.md)、[docs/refactor-plan.md](docs/refactor-plan.md)、[docs/refactor-states.md](docs/refactor-states.md)。参考页导出方法见 [design-h5/README.md](design-h5/README.md)，手动验收条件与未执行的真实环境检查见 [docs/manual-checks.md](docs/manual-checks.md)。
