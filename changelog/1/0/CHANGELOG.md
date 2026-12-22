# Changelog · v1.0.x

所有 `1.0.x` 版本的变更记录均维护在本文件中；GitHub Release 说明与 Web 端版本历史均直接同步对应版本段落。

## v1.0.4

<!-- lang:zh -->
### 分析视图与折叠动效优化
- **统一圆角折叠箭头与平滑展开过渡**：将图表卡片数据展开（`WlChartCard`，覆盖 Wasm 分析、WLM 分析、兼容矩阵与总览）及构建详情冻结编译参数中的原生 `<details>` 尖角三角替换为圆角路径 Lucide `chevron-right` 图标与 `WlReveal` 高度/透明过渡，同时为 `AotGenerationSelector` 高级切换按钮补齐图标切换过渡，并同步重新导出 `design-h5/index.html` 与 `design-sync.json`。
- **精简分析页冗余 SHA-256 展示**：将 WLM「引用产物大小」与总览「最大产物」图表类目从原始截断哈希改为可读的 `format · target` 标签（仅同名冲突时附短摘要）；将 Wasm 分析、WLM 报告及构建详情顶部 KPI 卡片的截断 SHA-256 替换为实际统计副标题，并把完整 SHA-256 统一收纳至元数据/详情区与产物校验表中提供一键复制；移除 Wasm AOT 对比表中冗余的 SHA-256 列。

<!-- lang:en -->
### Analysis Views & Disclosure Motion Polish
- **Rounded Disclosure Chevrons & Smooth Reveal Transitions**: Replaced native `<details>` sharp triangles in chart data panels (`WlChartCard` across Wasm analysis, WLM analysis, Matrix, and Overview) and build detail frozen compile options with rounded-path Lucide `chevron-right` icons, 90° rotation transitions, and `WlReveal` height/opacity transitions; added icon swap transition to `AotGenerationSelector` and re-synced `design-h5/index.html` and `design-sync.json`.
- **Streamlined SHA-256 Display on Analysis Pages**: Replaced raw hex hash labels in WLM referenced-artifact size charts and Overview largest-artifact charts with readable `format · target` labels (appending short digests only on name collisions); replaced truncated SHA-256 subtext in Wasm/WLM/Build Detail KPI cards with meaningful size metrics, moved full SHA-256 digests to copyable metadata/detail rows and verification tables, and removed the redundant SHA-256 column from Wasm AOT comparison tables.

## v1.0.3

<!-- lang:zh -->
### 视觉与文档更新
- **圆角品牌图标与浏览器 Favicon**：为 `web/public/brand-icon.png`（128×128）与 `web/public/favicon.png`（64×64）写入 4×4 超采样抗锯齿透明圆角遮罩（圆角半径 24%），使浏览器标签页图标与 README 图标均显示为圆角。
- **双语精简 README 与实机界面截图**：将 `README.md` 改为默认英文并新增 `README.zh-CN.md`，嵌入日间总览与夜间兼容矩阵实机界面截图（`docs/images/*.png`）。

<!-- lang:en -->
### Assets & Documentation
- **Rounded Brand Icon & Browser Favicon**: Applied a 4×4 supersampled anti-aliased rounded-corner alpha mask (24% corner radius) to `web/public/brand-icon.png` (128×128) and `web/public/favicon.png` (64×64) so both browser tabs and README headers render rounded icons.
- **Bilingual README with Live UI Screenshots**: Switched `README.md` to English by default, added `README.zh-CN.md`, and embedded light Overview and dark Compatibility Matrix screenshots under `docs/images/`.

## v1.0.2

<!-- lang:zh -->
### 修复与体验优化
- **修复更新弹窗「本次更新 ↔ 全部版本历史」切换无过渡跳变**：为弹窗切换舞台增加平滑高度插值过渡（`.wl-dialog-tab-stage`）与左右方向滑移过渡（`wl-htab-next` / `wl-htab-prev`），并同步为弹窗标题图标、标题文字与底部操作按钮接入平滑切换动画。

<!-- lang:en -->
### Fixes & Polish
- **Smooth Update Dialog Tab Transitions**: Added animated container height interpolation (`.wl-dialog-tab-stage`), directional horizontal slide transitions (`wl-htab-next` / `wl-htab-prev`), and smooth header icon/title & footer button transitions when switching between **Latest update** and **Version history**.

## v1.0.1

<!-- lang:zh -->
### 新功能与改进
- **新增一键安装脚本（`scripts/install.sh`）并精简重构 README**：支持 `curl -fsSL https://raw.githubusercontent.com/wasm-dev/wasmline-ui/main/scripts/install.sh | bash` 一键安装到 `~/.local/bin/wasmline-ui`（自动校验 SHA-256、支持镜像前缀与后台服务同步重启）；全新精简版 README 增加界面概览与明暗预览。
- **优化包管理器安装冲突提示与二次确认强制更新**：检测到当前由系统包管理器（如 AUR / `yay`）安装于 `/usr/bin/wasmline-ui` 时，明确提示推荐使用 `yay -Syu wasmline-ui-bin` 升级以避免双份并存冲突，同时仍允许用户经确认后点击「强制在线更新」写入 `~/.local/bin/wasmline-ui` 并重启切换。

### 修复
- **修复 `daemon install` 在服务已运行时不重载新路径**：Linux 下将 `systemctl --user enable --now` 改为 `enable` + `restart`，确保重复安装立即切换到新写入的可执行文件路径与端口。
- **修复 Docker 容器构建缺少 `changelog/` 目录**：在 `Dockerfile` 中补齐 `COPY changelog ./changelog` 并将容器默认端口同步为 `3475`。

<!-- lang:en -->
### Features & Improvements
- **Added One-Line Installer (`scripts/install.sh`) & Streamlined README**: Install directly into `~/.local/bin/wasmline-ui` via `curl -fsSL https://raw.githubusercontent.com/wasm-dev/wasmline-ui/main/scripts/install.sh | bash` with SHA-256 verification, mirror support, and daemon restart; refreshed `README.md` with a concise UI overview and light/dark previews.
- **Clear Package-Manager Conflict Guidance with Opt-In Force Online Update**: When running from `/usr/bin/wasmline-ui`, recommends upgrading via `yay -Syu wasmline-ui-bin` to avoid duplicate binaries while still allowing an explicit confirmed **Force online update** into `~/.local/bin/wasmline-ui`.

### Fixes
- **Reload Running Daemon on `daemon install`**: Uses `systemctl --user enable` + `restart` instead of `enable --now` so reinstalling immediately switches an active service to the new executable and port.
- **Fixed Docker Build Missing `changelog/`**: Added `COPY changelog ./changelog` to `Dockerfile` and aligned the container default port to `3475`.

## v1.0.0

<!-- lang:zh -->
### 里程碑发布（v1.0.0）
- **版本更新历史中心（全版本可查）**：新增 `/api/changelog` 接口与内嵌全版本变更历史视图；在「设置 → 软件更新」和「关于」中均可直接浏览 `v1.0.0` 及全部历史版本说明，并按当前界面语言自动展示对应语种内容。
- **跨平台编译器资产缓存修复与可取消/可重试下载**：修复在 `x86_64-linux` 宿主机缓存安装 `aarch64-linux` / `x86_64-windows` 等跨架构编译器时尝试执行异构二进制导致的 `Exec format error`（跨架构资产通过归档大小、归档 SHA-256 与可执行文件 SHA-256 严格校验）；新增 `POST /api/compilers/{profile_id}/cancel` 支持中途取消下载并自动清理临时残留，下载管理中可直接查看目标路径、重试失败任务或一键清理临时残留。
- **后台自启动（Autostart）开关与无损卸载服务**：在「设置 → 服务与端口」新增独立的「开机 / 登录自启动」开关；卸载后台服务单元时不再强杀当前正在使用的 `wasmline-ui` 进程（仅移除自启与服务配置，保持当前页面在线可用），如需停止服务可显式点击「停止服务」。

### 修复与体验优化
- **修复结果卡片动效预览错乱与高度跳动**：在「动效配置」中将结果面板预览升级为固定高度双态切换卡片，彻底消除切换样式时卡片先隐藏再突然弹出的闪烁与高度突变问题。
- **修复编译器管理页错误重试按钮**：点击错误横幅上的「重试」现会真实重新触发失败的编译器安装任务并清除旧错误状态。

<!-- lang:en -->
### Milestone Release (v1.0.0)
- **Full Release History Center**: Added `/api/changelog` with bundled multi-version changelog history accessible from **Settings → Updates** and **About**, automatically displaying release notes in the active UI language.
- **Cross-Architecture Compiler Caching Fix, Cancel & Retry**: Fixed `Exec format error` when caching cross-host compiler archives (such as `aarch64-linux` or `x86_64-windows` on `x86_64-linux`) by verifying archive size, archive SHA-256, and executable SHA-256 without executing foreign-arch binaries; added `POST /api/compilers/{profile_id}/cancel` with automatic temp-file cleanup, plus destination paths, retry actions, and temp cleanup directly inside Downloads.
- **Dedicated Autostart Toggle & Non-Destructive Daemon Uninstall**: Added a dedicated **Autostart at login** switch in **Settings → Service & Port**; uninstalling the daemon unit from the Web UI now removes autostart and the unit file without killing the currently running `wasmline-ui` session.

### Fixes & Polish
- **Fixed Result Panel Motion Preview Flicker & Height Jumps**: Replaced hide/show toggling in Motion Studio with a steady-height card swap transition so previewing UI panel styles is smooth and predictable.
- **Fixed Compiler Error Retry Action**: Clicking Retry on a compiler error banner now retries the failed installation instead of only refreshing the list.
