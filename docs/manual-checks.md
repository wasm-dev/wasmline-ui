# 手动验收清单

本地自动检查结果见 `refactor-plan.md`。以下区分已经运行的隔离检查与需要真实编译器/密钥/网络的后续环境检查。不要使用生产数据测试删除。

## 启动与基础检查

```bash
npm --prefix web run typecheck
npm --prefix web test
npm --prefix web run build
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release -p wasmline-ui-server
./target/release/wasmline-ui web --no-open --addr 127.0.0.1:3475
```

需要隔离数据时，给启动命令设置新的 `--wasmline-home`、`--data-dir` 和 `--cache-dir`。认证、离线、签名和 GitHub 访问只从服务端参数或环境变量配置；不把私钥或真实 token 写进仓库。

## 本次检查范围与验收条件

浏览器实际触发的步骤和自动用例结果分别见 `refactor-plan.md`；下表列出这些范围的操作和正确结果，不表示每一个组合状态都在浏览器重做。

| 检查 | 操作与正确结果 |
| --- | --- |
| 健康 | `/api/health` 返回 200；其他 API 在启用认证但没有 token 时返回 401 |
| 设置认证 | 在左侧“设置 → API 认证”保存正确 token，错误消失；清除或错误 token 不误报认证成功 |
| 构建预设 | 设置 targets / autoDownload 后保存，GET settings 和新打开的构建表单一致；刷新不覆盖未保存输入 |
| 页面导航 | 总览、构建、产物、矩阵、manifest、Wasm、编译器、GitHub、设置可进入；构建详情通过实际提交任务进入 |
| Core module | 上传有效的 36 B 固定 Wasm，显示有效、1 函数、1 export，函数体 4 B；图表数据表与 API 数值一致 |
| Component | 上传 8 B 空 component，显示 component / version 13 / 有效，不把它误识别成 core module |
| 分析来源 | 上传后 URL 指向当前摘要；摘要变化不允许旧请求覆盖；刷新读取同一输入的报告 |
| Matrix | 无条件查询返回当前 2 个 Profile；完整 ID 筛选，不按截断摘要放宽匹配 |
| 离线构建 | 无缓存且 offline 时提交进入任务，随后明确失败；保存日志指出缺失编译器，不误报成功 |
| 错误 manifest | 上传不可解析内容，显示结构无效、未验证签名；未解析的 Profile/产物指标为 `—` |
| 离线 GitHub | 合法 GitHub URL 在服务端 offline 时明确拒绝，不发起远程访问 |
| 表格 | 搜索、排序、分页、刷新保留页码；无匹配有清除动作；键盘可进入可点击行 |
| 抽屉与弹窗 | 窄屏从左侧打开导航，main inert，焦点留在抽屉；Escape 关闭并返回按钮；弹窗滚动锁和恢复可用 |
| 进行中控件 | 按钮 busy / disabled，重复点击不发重复操作；加载前后宽度不变 |
| 明暗与窄屏 | 指定页面在 1440 / 390 px 检查；9 个默认页面在 1152 / 390 px 无页面横向溢出；长值局部滚动或换行 |
| 真实组件页 | `/reference` 包含 26 个真实组件，固定数据明确标注，不调用业务 API |
| 独立指南 | `node design-h5/server.mjs`；26 组件、13 配色、RGB、明暗图像、折叠索引与字体加载，无页面横向溢出 |

测试中的存储、上传、取消、SSE、签名和 ABI/编译参数用例不等于实际生产环境运行。

## 未执行：需要真实环境

1. **成功 AOT 编译**：在线环境使用 lock 中的真实资产，检查 archive/executable SHA、版本和 `compile --help`，提交不同 backend/target/generation，下载 `.cwasm` / `.pwasm` 并核对摘要。
2. **签名与消费**：只在服务端配置测试签名密钥与可信公钥；从成功真实构建签名、下载 manifest，用 wasmline 加载器按完整 Profile ID 检查。私钥不得进入前端或文档。
3. **真实 GitHub**：使用公开测试仓库，再按需要配置服务端 GitHub token 测试私有仓库；检查没有 Release、没有 manifest、部分失败和下载限制。
4. **下载/删除共享产物**：仅在隔离数据中构建相同输入、确认去重与来源；下载保持认证；删除前提示多个构建可能引用，同步验证其他引用不能再下载该文件。
5. **编译器缓存操作**：只使用隔离 cache-dir 测试安装/删除/失败/重试；不对真实用户缓存运行删除。
6. **重启和取消边界**：当前没有数据库任务恢复或编译子进程终止句柄；取消不证明进程已退出。不要把旧 queued 行当作已经恢复执行。
7. **平台与发行**：Linux/macOS daemon、Windows/macOS/Linux release、Docker、AUR 需要另外明确执行；本次本地检查没有安装或打包，跨平台构建与 AUR 发布以 `v0.1.2` 标签工作流结果为准。

`file:` 打开被本次浏览器工具限制，HTTP 参考页已验证。不要把工具限制写成页面不支持，也不要声称直接打开已检查。
