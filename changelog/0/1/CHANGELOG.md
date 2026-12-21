# Changelog · v0.1.x

所有 `0.1.x` 版本的变更记录均维护在本文件中；GitHub Release 说明与 Web 端自更新弹窗直接同步对应小版本段落。

## v0.1.11

<!-- lang:zh -->
### 新功能
- **前台服务无感移交至后台守护进程（零端口冲突）**：在前台运行 `wasmline-ui` 时，直接点击「安装后台服务」或「启动后台服务」会自动优雅释放当前端口并移交给 `systemd --user` / `launchd` 后台服务接管，界面自动重连，不再报端口占用冲突错误。
- **编译器资产下载实时进度与速度**：新增 `GET /api/compilers/downloads` 流式下载进度接口，下载管理弹窗现已对齐展示图标、文件名、状态胶囊、实时进度条、已下载字节与下载速度（MB/s）。
- **动效自定义精确时长输入**：在「动效配置」全局节奏与每一项动效旁均新增精确毫秒输入框，可直接输入指定时长一键全局或单项应用。

### 修复与体验优化
- **修复所有滑条点击跳变无过渡**：`WlSlider` 仅在真实拖动（位移 > 4px）时关闭过渡，点击任意刻度（包括动效时长与基础字号）均平滑滑移至目标位置。
- **优化下拉框滚动记忆、选中项居中留白与预览时机**：`WlSelect` 记忆上次滚动位置并在打开时为选中项保留上下留白（不再紧贴底部边缘）；动效下拉选择后等待弹框完全关闭（220ms）再播放预览动画。
- **彻底消除按钮绘制时的竖线伪影**：移除 `.wl-btn::after` 离屏扫光层与按钮文字动画中的 `filter: blur()`，并将按钮宽度动画取整为整数像素，消除 Chromium 高分屏合成层竖线伪影。
- **优化右上角工具栏排序**：按「下载管理 → 切换语言 → 昼夜切换 → 主题配色」从左到右排列。

<!-- lang:en -->
### Features
- **Seamless Foreground-to-Daemon Port Handoff**: Clicking Install or Start daemon while running a standalone foreground server on the same port now gracefully releases the listener and hands off to `systemd --user` / `launchd` automatically with browser reconnection—no port conflict error.
- **Live Streaming Progress & Speed for Compiler Downloads**: Added `GET /api/compilers/downloads` with streaming bytes/speed tracking and redesigned `DownloadsPopover` with aligned icon, filename, badge, progress bar, and live speed.
- **Direct Custom Millisecond Duration Inputs**: Added numeric `ms` inputs for both the global base duration and every individual motion setting.

### Fixes & Polish
- **Smooth Click-to-Glide on All Sliders**: `WlSlider` now distinguishes click vs drag (>4px), so clicking anywhere on motion or font-size sliders glides smoothly.
- **Select Scroll Memory, Centered Breathing Room & Post-Close Preview**: `WlSelect` remembers scroll position and keeps vertical padding around the selected option instead of pinning it to the bottom edge; Motion Studio waits for the popover to close before running previews.
- **Eliminated Button Compositor Hairline Artifacts**: Removed `.wl-btn::after` off-screen sweep and text `filter: blur()`, and snapped animated button widths to integer CSS pixels.
- **Reordered Top-Right Controls**: Arranged from left to right as Downloads → Language → Day/Night → Palette.

## v0.1.10

<!-- lang:zh -->
### 新功能
- **流式后台自更新 + 右上角「下载管理」中心**：新增 `/api/update/start`、`/api/update/progress`、`/api/update/cancel` 流式下载接口，支持实时显示下载百分比、已下载/总字节数与下载速度（MB/s）、随时取消下载或点击「放到后台更新」关闭弹窗；右上角新增「下载管理」入口，统一查看后台更新进度以及编译器、产物、签名包下载记录。
- **自定义字体与字号配置**：在「设置 → 外观与字体」支持切换寒蝉半圆体（默认首选）、系统无衬线、圆体、等宽字体或输入自定义本机字体，并提供安全限幅的基础字号调节（13px–18px）与实时预览。
- **首次打开自动检测系统语言**：清空本地数据或初次打开时，自动根据浏览器/系统语言（`navigator.languages`）判断默认中文或英文界面。
- **重构设置页导航结构**：将原先过长的「服务与端口」拆分为独立的「服务与端口」「软件更新」「内存与缓存（含目录路径）」，每个设置页职责单一、无需长距离滚动。

### 修复与体验优化
- **修复「启动后台用户服务」一直 loading 卡住**：后端改用 `systemctl --user start --no-block` + `spawn_blocking` 状态轮询，并在前台进程已占用同一端口时直接返回清晰提示，避免启动请求永久阻塞。
- **重构 Toast 提示条与倒计时进度条**：修复 Toast 对比度低及「关闭」按钮竖排折行问题；新增嵌入式圆角倒计时进度条，未悬停时自动倒计时关闭，鼠标移入立即重置为满进度并暂停，移出后重新开始计时；构建预设全空保存时明确提示已自动应用本机推荐配置。
- **动效滑条居中平滑过渡与即时预览**：新增 `WlSlider` 组件，解决滑条与左侧下拉框未垂直居中以及切换节奏时滑条瞬间跳动的问题；优化动效节奏命名为「瞬捷 / 轻快 / 标准流畅 / 舒缓优雅 / 细腻缓慢」，切换任一节奏或动效样式即刻自动触发预览。
- **下拉菜单安全边距与自动向上翻转**：`WlSelect` 自动检测底部剩余视口空间，靠近浏览器底部时自动向上展开并保留 16px 安全边距。
- **修复渲染伪影、明暗切换水波纹卡住及微交互细节**：主题切换前自动清理残留水波纹并移除易引发 Chromium 渲染条纹的 `isolation: isolate` / `will-change`；加长按钮最小加载驻留时长至 720ms 保证刷新旋转完整平滑；修复二级垂直页签「收起栏」文字居中导致的图标间距过大；统一所有图标为圆角端点与饱满适中的 2.1px 线宽。

<!-- lang:en -->
### Features
- **Streaming Background Self-Updates & Top-Right Downloads Manager**: Added `/api/update/start`, `/api/update/progress`, and `/api/update/cancel` with real-time percentage, bytes transferred, download speed, cancellation, and "Run in background". Added a top-right Downloads popover tracking live updates alongside compiler, artifact, and manifest downloads.
- **Font Family & Safe Font Size Controls**: Added font presets (ChillRound default, System UI, Rounded, Monospace, or custom installed font name) plus a safely clamped `13px–18px` base font-size slider in Settings → Appearance & font.
- **Automatic First-Launch System Language Detection**: Automatically selects Chinese or English from `navigator.languages` / `Intl` on first launch or after clearing browser storage.
- **Streamlined Settings Categories**: Split the crowded Service tab into focused **Service & port**, **Updates**, and **Memory & cache** tabs.

### Fixes & Polish
- **Fixed Background Daemon Start Hanging Forever**: Uses non-blocking `systemctl --user start --no-block` with status polling and upfront foreground port-conflict checks.
- **High-Contrast Toast with Hover-Reset Countdown Bar**: Fixed low contrast and vertically wrapped Close text; added an integrated rounded countdown bar that resets and pauses on hover and resumes on mouseleave, plus clear toast wording when empty build presets fall back to host recommendations.
- **Aligned Animated Sliders & Instant Motion Previews**: Built `WlSlider` vertically aligned with `WlSelect` with smooth glide transitions; refined pace names (`Instant / Crisp / Standard / Graceful / Deliberate`) and wired auto-previews on every pace or style change.
- **Viewport-Safe Select Popovers**: `WlSelect` automatically flips upward when near the bottom of the window with a 16px safe margin.
- **Fixed Compositor Seams, Half-Frozen Theme Ripples & Icon/Sidebar Polish**: Clears active ripples before View Transitions and removes compositor seam triggers; increases button minimum loading dwell to 720ms for a full spin; fixes `WlVerticalTabs` collapse label alignment; sets rounded caps/joins and balanced `2.1` stroke width across all icons.

## v0.1.9

<!-- lang:zh -->
### 新功能
- **默认端口升级为 `3475` 并支持冲突自动回退**：默认监听端口改为 `3475`；若 `3475` 已被占用，服务端自动依次尝试备用端口 `3476–3480`、`8787` 或系统分配空闲端口，并在界面「服务与端口」清晰提示实际回退端口。
- **动效配置中心全面升级**：
  - 新增「全局动效时长节奏」一键预设（极速克制 / 干脆利落 / 平滑流畅 / 舒展优雅 / 电影慢镜），设置后全局同步所有动效时长。
  - 将文本动效拆分为「语言切换」「动态文案」「数值变化」三项独立配置，新增 `flip-3d`、`elastic-pop`、`glitch-shift` 共 10 种文本动效；设置「全局文本动效」时自动统一接管并置灰锁定子项。
  - 新增「图标过渡动效」（6 种样式，覆盖按钮图标、加载圈、面包屑与状态图标）、「配色与昼夜切换动效」（6 种全屏视图过渡）、「布局 FLIP 曲线」（4 种）、「结果卡片与组件浮现动效」（4 种）以及 7 种页面路由切页动效。
- **全站结果面板、表格与数值平滑过渡**：为兼容矩阵查询结果、GitHub/Manifest 解析结果、表格行入场与 KPI 数值变化统一接入平滑过渡动画，消除结果硬闪出现。

### 修复与体验优化
- **修复按钮图标偏移与保存按钮加载态卡顿**：修复图标按钮因空标签占位导致的 `×` 关闭图标偏左问题；修复 `<Transition>` 等待无限旋转动画导致的「保存构建预设」点击后图标消失 1–2 秒才出现勾的问题，并为保存按钮补充「保存 → 保存中 → 已保存」清晰过渡反馈。
- **调整「关于」入口至左侧导航并更换地球语言图标**：将「关于 wasmline-ui」移动到左侧可折叠导航底部，顶栏语言切换更换为地球图标，修复关于弹窗反馈按钮图标。
- **更新弹窗严格按当前语言展示**：根据界面语言仅展示对应中文或英文更新日志，不再同时混排双语；同时修复 AOT Generations「按版本区间筛选（高级）」折叠不生效问题，并将晦涩的 `G1` 改为清晰易懂的「第 1 代 AOT 兼容格式」说明；补全动效面板中英文翻译。

<!-- lang:en -->
### Features
- **New Default Port `3475` with Automatic Occupied-Port Fallback**: Changed default listen port to `3475`. If `3475` is occupied, the server automatically falls back through `3476–3480`, `8787`, or an OS-assigned free port and displays a clear notice in Settings → Service & Port.
- **Comprehensive Motion Studio Upgrade**:
  - Added one-click **Global Motion Pace** presets (`Minimal`, `Crisp`, `Smooth`, `Graceful`, `Cinematic`) that apply harmonized durations globally.
  - Split text motion into independent **Locale**, **Dynamic Copy**, and **Numeric Counter** controls with 10 effects (adding `flip-3d`, `elastic-pop`, and `glitch-shift`) plus a **Global Text Override** that cleanly locks/dims sub-selectors when set.
  - Added configurable **Icon Swap Transitions** (6 styles), **Theme Palette & Day/Night Transitions** (6 viewport reveals), **Layout FLIP Curves** (4 styles), **UI / Result Panel Reveals** (4 styles), and 7 **Page Route Transitions**.
- **Smooth Transitions Across Query Results, Tables & KPIs**: Added panel reveal animations and staggered row/counter transitions to Compatibility Matrix lookups, GitHub/Manifest inspection results, `WlTable`, and `WlKpiCard`.

### Fixes & Polish
- **Fixed Off-Center Icon Buttons & Save Button Spinner Delay**: Removed empty label spans from icon-only buttons (centering dialog `×` close buttons), fixed Vue `<Transition>` waiting on infinite spinner keyframes for 1–2s after saving presets, and added clear `Save → Saving… → Saved` transitions.
- **Moved About Entry to Left Sidebar & Updated Language Icon**: Relocated the About button to the collapsible left navigation footer, replaced the topbar language switcher glyph with a globe icon, and updated the About Issues icon.
- **Strict Single-Language Release Notes & Clearer AOT Generation Copy**: Update Dialog now shows only the active UI language section; fixed the `WlReveal` toggle for advanced AOT version ranges, clarified `G1` as `AOT Gen 1 (Wasmline ...)`, and completed missing translations in Motion Studio previews.

## v0.1.8

<!-- lang:zh -->
### 修复
- **修复 `wasmline-ui update --user` 未同步后台服务路径**：使用 `wasmline-ui update --user` 或 `--to` 安装新二进制后，自动将已安装的 `systemd --user` / `launchd` 服务单元可执行文件路径同步到新二进制（完整保留原有 `--host`、`--port` 与 `WASMLINE_HOME` 配置）再执行重启。
- **隔离单元测试与宿主机后台服务**：单元测试模式下禁用对宿主机真实 `systemd --user` / `launchd` 服务单元文件与 `systemctl`/`launchctl` 的写操作，防止运行 `cargo test` 时意外覆盖本机已安装的后台服务配置。

<!-- lang:en -->
### Fixes
- **Sync daemon executable path during CLI `--user` / `--to` self-updates**: After `wasmline-ui update --user` or `--to` installs a new binary, automatically update `ExecStart` / `ProgramArguments` in any installed `systemd --user` or `launchd` service unit (preserving existing `--host`, `--port`, and `WASMLINE_HOME`) before restarting the service.
- **Isolate unit tests from host daemon units**: Prevent `cargo test` from touching or overwriting real host `systemd --user` / `launchd` service unit files or invoking `systemctl` / `launchctl`.

## v0.1.7

<!-- lang:zh -->
### 新功能
- **端口、后台服务与优雅重启控制（参考 Magpie）**：新增 `/api/service`、`/api/service/config`、`/api/service/restart`、`/api/service/daemon` 接口与「设置 → 服务与端口」面板；支持可视化切换本机/局域网监听与端口、持久化写入 `server.json`、管理本机 `systemd --user` / `launchd` 后台服务与自启动、一键优雅重启并在更换端口后自动跳转至新地址。
- **网页端全场景一键在线更新与重启**：即使当前程序安装于只读系统目录（如 `/usr/bin/wasmline-ui`），更新弹窗也直接提供「迁移并更新」主按钮，在线下载校验 SHA-256、安装至 `~/.local/bin/wasmline-ui`、同步后台服务单元并自动重启切换到新版本；同时放大更新弹窗尺寸与日志可视高度，并支持多语言 Changelog（`<!-- lang:zh -->` / `<!-- lang:en -->`）自动匹配与切换。
- **实时自动检测更新与频率配置**：自动更新检查改为默认开启，支持配置检测频率（30 秒 / 1 分钟默认 / 5 分钟 / 15 分钟 / 30 分钟 / 1 小时）；服务端新增 GitHub Releases `If-None-Match`（ETag `304`）条件缓存，近实时感知新版本且不额外消耗 GitHub API 限流配额。

### 体验优化
- **按钮状态切换平滑过渡与防闪烁**：为 `WlButton` 的图标/加载圈切换、文案变化（如「保存 → 保存中…」）和按钮宽度变化增加平滑过渡动画，并加入最小加载驻留时长（360ms）防止极快响应时图标与文字连续闪跳。

<!-- lang:en -->
### Features
- **Port, Background Daemon & Graceful Restart Controls (Magpie-inspired)**: Added `/api/service`, `/api/service/config`, `/api/service/restart`, and `/api/service/daemon` endpoints plus a visual **Service & Port** panel in Settings to configure localhost/LAN binding and port (`server.json`), manage `systemd --user` / `launchd` background services, restart gracefully, and auto-redirect after port changes.
- **Universal One-Click Online Self-Update & Larger Bilingual Changelog Dialog**: Even when running from a read-only system directory (such as `/usr/bin/wasmline-ui`), the update dialog now offers a primary **Migrate & update** button that downloads, verifies SHA-256, installs to `~/.local/bin/wasmline-ui`, syncs any installed daemon unit, and restarts seamlessly into the new binary. Expanded the update dialog size and added automatic bilingual (`<!-- lang:en -->` / `<!-- lang:zh -->`) changelog parsing and switching.
- **Live Automatic Update Checks with Configurable Interval**: Enabled automatic update checking by default with selectable intervals (`30s` / `1m` default / `5m` / `15m` / `30m` / `1h`), backed by server-side GitHub `If-None-Match` (ETag `304`) caching to stay responsive without exhausting GitHub API rate limits.

### Polish
- **Smooth Button Icon/Label Transitions & Anti-Flicker Loading Hold**: Added animated icon/spinner swaps, smooth label and button-width transitions, and a `360ms` minimum loading dwell time in `WlButton` so fast actions transition smoothly without rapid visual thrashing.

## v0.1.6

### 新功能
- **重构笔画级点阵粒子拆散动画与 7 种文本过渡效果**：粒子过渡升级为离屏栅格化采样真实字符笔画路径，旧文字按笔画拆散为柔焦粒子向外扩散模糊，再汇聚重组为新文字；同时新增柔焦溶变（`blur-morph`）、滚动翻页（`slide-roll`）、字符解码（`type-decode`）、逐字波浪（`wave-split`）等共 7 种过渡效果。
- **通用文本动效引擎（`WlTextTransition`）与平滑布局过渡**：文本过渡不再局限于语言切换，支持独立开关作用于动态文本变化（面包屑标题、摘要计数、状态标签等）与语言切换，并提供文本/中英双预览；强化 FLIP 布局过渡，对语言或文本变化引起的位置、胶囊宽度与卡片高度变化同步平滑插值。
- **构建预设全选/取消全选与本机推荐**：默认 AOT generations 和默认编译目标（Targets）新增带滑动指示条过渡的「全选 / 取消全选」分段控制，并新增「根据本机推荐」一键匹配当前宿主平台目标与下载策略。
- **「关于 wasmline-ui」弹窗**：在顶栏与设置服务信息页新增关于入口，展示项目简介、版本号、作者、开源协议、技术栈及 GitHub 仓库与 Wasmline 文档链接，并支持直接检查更新。

### 修复与体验优化
- **修复主按钮悬停白闪并完善按钮多态动效**：修复 `.wl-btn-primary` 在悬停瞬间背景渐变切换导致的 1 帧白闪问题，为所有 `WlButton` 变体补充点击/键盘 Ripple 水波纹、状态层光照、聚焦/失焦光环及按下微缩放反馈。
- **修复垂直页签切换底部卡片闪隐**：`WlVerticalTabs` 切换过渡改为 `min-height` 过渡且不再使用 `overflow: hidden` 裁切，彻底消除从「构建预设」切换到「内存与缓存」动画末尾底部卡片短暂隐藏再弹出的问题。

## v0.1.5

### 新功能
- **Magpie 风格自更新体验与变更日志弹窗**：自更新检查默认关闭，可在「设置 → 服务信息」中自主开启；开启并检测到新版本时仅在右上角显示更新胶囊按钮，点击后弹出变更日志对话框查看更新内容，由用户决定是否执行更新。
- **按主/次版本分目录维护 Changelog**：新增 `changelog/<major>/<minor>/CHANGELOG.md` 规范，发布工作流自动提取对应版本段落写入 GitHub Release 说明。
- **动效配置中心与点阵粒子模糊动效**：在「设置 → 动效配置」中支持分别配置文本过渡、布局过渡、页面过渡的样式与时长，并提供实时交互预览；新增「点阵粒子模糊淡入」语言切换动效，并补充语言切换时的 FLIP 布局位置平滑过渡。
- **内存与缓存管理**：新增后端 `/api/maintenance/storage` 与 `/api/maintenance/cleanup` 接口及「设置 → 内存与缓存」页面，支持查看服务端 RSS 内存、SQLite 体积、分析缓存、已完成构建输入缓存、编译器缓存与浏览器端缓存，并按项安全清理与执行数据库 VACUUM。
- **可视化自定义配色调配弹窗**：将自定义配色的手动色值输入升级为符合 `design-h5` 风格的调色盘弹窗（含 HSV 选色板、色相滑条、一键和谐配色与实时组件预览）。
- **构建预设与 AOT Generations 可视化选择**：设置页默认 generations / targets 与构建中心 AOT generations 改为基于 Catalog 与 wasmline 固定策略的可视化选择器，无需手填字符串。
- **自绘 `design-h5` 悬浮提示**：替换系统原生 `title` 悬浮窗，对显式提示和省略号（`...`）截断文本统一使用毛玻璃圆角自绘悬浮提示。

### 视觉与体验优化
- **左侧导航栏版本号与青绿默认配色调优**：在左上角导航品牌标题旁加入版本号胶囊，默认使用青绿配色并柔化青绿选中项图标与高亮容器色彩。
- **选中项左侧指示条圆角**：优化主导航与二级垂直页签的选中指示条尺寸与内边距，呈现清晰的胶囊圆角。
- **二级导航卡片配色统一**：统一 `WlVerticalTabs` 卡片表面层次与圆角尺度，使其与主内容卡片和侧边栏和谐衔接。
- **侧边栏/页签栏收起零跳动动画**：移除收起瞬间触发的 `justify-content` 跳变，图标按几何中心平滑过渡到目标位置。
- **页面顶部与底部渐隐渐显遮罩**：滚动内容经过顶部 AppBar 下方及浏览器底部时柔和渐隐，避免内容穿出顶部 AppBar 上方。
- **滚动条稳定布局与高度过渡**：启用 `scrollbar-gutter: stable` 与垂直页签内容区高度平滑过渡，切换内容长度差异较大的页签时不再出现整页横向抖动。

## v0.1.4

- 新增 `wasmline-ui update [check]` CLI 与 `/api/update/check`、`/api/update/apply` 接口，支持 SHA-256 校验、原子替换二进制与平滑重启。
- 新增按文本节点擦除/渐显的语言切换过渡动效。
- 修复侧边栏收起状态下出现的水平滚动条问题。
- Release 工作流为每个归档资产生成并发布 `.sha256` 校验文件。

## v0.1.3

- 新增中英文双语切换器。
- 优化顶栏布局、品牌图标以及环形图标签展示。

## v0.1.2

- 重构前端全部 10 个业务页面、26 个共享 UI 组件及独立视觉参考页 `design-h5`。
- 统一图表样式、焦点管理、表单校验与请求取消机制。

## v0.1.1

- 新增 Arch Linux AUR 打包（`wasmline-ui`、`wasmline-ui-bin`）与自动发布脚本。
- 完善圆角视觉层次、Lucide 图标体系与图表默认样式。

## v0.1.0

- 初始化 `wasmline-ui` 平台：AOT 构建中心、兼容矩阵、编译器缓存管理、`manifest.wlm` 检查与 Ed25519 签名、Wasm 结构与体积分析、GitHub Release 解析及守护进程管理。
