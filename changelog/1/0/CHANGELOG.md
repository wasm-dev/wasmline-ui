# Changelog · v1.0.x

所有 `1.0.x` 版本的变更记录均维护在本文件中；GitHub Release 说明与 Web 端版本历史均直接同步对应版本段落。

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
