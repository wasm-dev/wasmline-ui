# wasmline-ui 页面范围与状态清单

状态：2026-12-20 用户已确认全部页面与状态范围，并要求后续常规实现决定无需再次询问。此清单用于实际页面与 `design-h5/` 参考页；实现和检查结果分别记录在执行清单中。

## 页面范围与下一步动作

| 页面 | 页面工作 | 主要下一步 |
| --- | --- | --- |
| 总览 | 读取服务、catalog、构建、产物信息，保留部分已加载结果 | 新建构建 |
| 构建中心 | 选择 Wasm、执行配置与编译目标，查看任务列表 | 提交构建 |
| 构建详情 | 查看任务、SSE 日志、请求、profiles、产物与签名结果 | 运行时查看日志；失败时重试；成功时下载/签名 |
| 产物仓库 | 查询、筛选、下载、分析与删除内容寻址产物 | 下载或分析选中产物 |
| 兼容矩阵 | 读取 catalog、按版本/profile/backend/target 查询兼容结果 | 查询兼容性 |
| manifest.wlm 检查器 | 检查文件或 GitHub URL，读取签名与兼容报告和已签名包 | 检查 manifest |
| Wasm 分析 | 上传或按摘要读取原始 Wasm 分析，展示结构、体积与 AOT 对比 | 分析 Wasm |
| 编译器管理 | 查看当前 buildHost 的资产与缓存，安装或删除 | 安装所需编译器 |
| GitHub 解析 | 解析允许的 GitHub 地址，读取 Releases、资产与 manifest 报告 | 解析地址 |
| 设置 | 调整外观、保存浏览器 token 与服务端 UI 默认配置，读取服务信息 | 保存需要修改的设置 |

没有新增运行 Wasm guest instance、WebSocket、用户账户/角色、撤销删除、审批流程或发布页面。

## Data

| 状态 | 判定 | 界面处理 |
| --- | --- | --- |
| Default | applies：全部页面 | 使用真实 API 数据与现有表单值，展示主要动作与结果 |
| Empty · first time | applies：任务、产物、包、GitHub/分析结果等 | 共用空状态，提供上传、提交或解析入口；设置保持默认表单 |
| Empty · filtered to nothing | applies：可搜索表格与矩阵查询 | 区分没有数据与没有匹配，提供清除搜索/筛选或修改查询 |
| One item | applies：列表、表格、卡片 | 保持相同列、控件和行布局 |
| Few | applies：列表、表格、卡片 | 不用虚构条目填充空白 |
| Many / overflow | applies：构建、产物、profiles、分析条目、日志等 | 分页或局部滚动，保持表头与页面可读；日志设明确的可见/缓存上限 |
| Very long text | applies：文件名、SHA、Profile、URL、描述与日志 | 换行/局部滚动/省略，并保留完整值的查看、复制或下载方式 |
| Missing optional fields | applies：请求、manifest、GitHub 与分析数据 | 显示 `—` 或明确未提供，不把缺失值显示成错误或虚构的 0 |

## System

| 状态 | 判定 | 界面处理 |
| --- | --- | --- |
| First load | applies：启动时读取数据的页面 | 在结果区域使用已有 skeleton；手动上传/解析页初始显示输入和空状态 |
| Refresh | applies：可刷新的列表与详情 | 保留已有数据，显示正在刷新；失败后不标记数据为刚加载成功 |
| Couldn't load | applies：全部 API 操作 | 显示具体失败与重试动作；表单值不丢失 |
| Offline | applies：网络不可达与服务端 offline 是两种状态 | 网络错误显示重新请求；服务端 offline 说明不能下载编译器/访问 GitHub，不伪造离线排队 |
| Partly failed | applies：总览多个来源、GitHub 多份报告、部分构建结果 | 已加载部分仍显示；失败来源或行有独立错误，不把整个页面都隐藏 |
| Slow | applies：上传、分析、安装、签名和长构建 | 显示 loading/进行中，阻止重复提交，允许适用的取消或离开 |
| Changed while viewing | applies：任务与共享产物/缓存 | 刷新或轮询更新状态；旧请求不得覆盖新路由/新输入的结果 |
| Already done by someone else | applies：全局共享产物、缓存和任务 | 对已删除、已完成或已取消的响应显示实际状态并刷新；不虚构操作者姓名 |
| Expired | doesn't apply：无已定义 TTL 的链接或会话 | Bearer token 无效按未认证处理，不编造过期时间 |

## Activity

| 状态 | 判定 | 界面处理 |
| --- | --- | --- |
| In progress | applies：排队、构建、安装、分析、签名、下载和保存 | 任务状态与操作按钮状态分别显示，保留日志和已完成结果 |
| Waiting on someone else | doesn't apply：没有审批/协作任务协议 | 构建 queued 是等待执行资源，不写成等待某人批准 |
| Finished just now | applies：提交、下载、保存、签名和安装等 | 用 toast/结果说明实际完成的动作，不把提交成功当构建成功 |
| Undo window | doesn't apply：删除和取消没有恢复 API | 先确认，不显示无法执行的撤销按钮 |
| Paused vs failed | applies：取消与失败需区分；paused doesn't apply | 使用 queued/running/succeeded/failed/cancelled 的实际状态；不增加暂停功能 |

## People

| 状态 | 判定 | 界面处理 |
| --- | --- | --- |
| Role / permission | applies：全局 Bearer token；多角色 doesn't apply | 401/403 指向设置或说明权限要求，不添加未实现的角色系统 |
| First time vs returning | applies：空列表、持久化主题/导航/token/defaults | 首次提供具体入口，返回时读取既有设置和结果 |
| Pending approval | applies：删除/取消等本地确认；业务审批 doesn't apply | 使用已有确认弹窗，明确目标与不可撤销的后果 |

## Interaction

共用组件覆盖 normal、hover、pressed、keyboard focus、disabled、loading、selected。保留可访问名称、焦点样式、键盘选择、Escape 关闭和适用的焦点恢复。参考页中的状态若实际组件未定义，标记 `proposed`，不得当作已实现。

## 每页的重点状态

- 总览：首次加载、刷新、部分来源失败、空任务/产物、长版本与路径、认证失败。
- 构建中心：未选文件、格式/大小错误、空目标/backend、协议与模型不匹配、提交中/失败、空任务、活跃任务、并发状态更新。
- 构建详情：queued/running/succeeded/failed/cancelled；日志连接、断开、空日志、重连；取消/重试中；下载失败；签名配置不可用、表单不完整、签名中/失败/成功；路由任务 ID 改变。
- 产物仓库：空数据/无筛选结果、长摘要、多条共享产物、分析/下载/删除中与失败、他人已删除。
- 兼容矩阵：初次加载/刷新失败、查询中、无兼容结果、未知 profile、无产物覆盖、长 profile ID。
- manifest.wlm 检查器：文件或 URL 缺失/无效、检查中/失败、无签名/有效/无效签名、未知 profile、没有已签名包、下载失败。
- Wasm 分析：空输入、文件无效、分析中、有效与无效模块报告、无 imports/exports/functions/custom、没有 AOT 产物、缓存结果、摘要查询变化和错误。
- 编译器管理：未安装/已安装、当前 host 不可用、离线下载受限、安装/删除中与失败、缓存状态变化。
- GitHub 解析：空/无效 URL、服务端离线、解析中/失败、没有 release/资产/manifest、部分 manifest 检查失败、长 URL/名称。
- 设置：首次读取/失败、明暗/配色选择、token 保存/清除、UI 默认配置保存中/失败/成功、浏览器存储不可用、当前运行配置与保存的 UI 默认值不同。

## 完成后记录

每页在 `docs/refactor-plan.md` 记录实际覆盖和检查结果。真实运行数据检查与测试 fixture 的状态检查分开报告；没有实际触发的状态不能写成浏览器已验证。
