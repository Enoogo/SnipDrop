# SnipDrop 开发指南

Windows 原生截图、标注与文件拖放工具。变更说明见 docs/adr，打包运行 scripts/package.ps1。默认快捷键为 Ctrl+Alt+S。

## 技术栈

- 语言：Rust 1.98（edition 2024）
- 系统 API：`windows` crate（windows-rs 0.62.2）
- 渲染：`tiny-skia` 0.12（纯 CPU 矢量绘制）+ DirectWrite 文本栅格化
- 配置/编码：`serde` + `toml`、`png`
- 链接：**静态链接 MSVC 运行时**（`.cargo/config.toml` 的 `+crt-static`，ADR 0021）——发布 exe 不依赖 VC++ Redistributable

## 常用命令

- 编译检查：`cargo check`
- 运行：`cargo run`（GUI 桌面程序，需 Windows 桌面会话；启动后托盘常驻，F1 截图 / F3 贴图）
- 构建发布版：`cargo build --release`（已配 `lto="fat"`、`opt-level="z"`、`panic="abort"`、`strip=true`）
- 格式化检查：`cargo fmt --check`（提交前必须通过）
- 性能采集：`scripts/perf-capture.ps1`（热键延迟 + 帧耗时，需管理员）与 `scripts/perf.ps1`（待机 CPU/内存）；报告见 `docs/perf-m5.md`
- 许可证与依赖检查：`cargo deny check`（配置在 `deny.toml`；依赖变更后重跑 `scripts/gen-third-party.ps1` 更新 `THIRD-PARTY.md`）
- 界面文案扫描：`powershell -NoProfile -File scripts/check-i18n.ps1`（已迁移范围内必须为 0；未迁完的批次只统计，见 ADR 0047）

## 开发流程（AI 驱动约定）

1. 按里程碑推进（PRD §7：M0 → M5，二期另行），每次只实现当前里程碑需求，不做投机性代码。
2. 实现功能前先同步文档：不可逆/高杠杆决策记入 `docs/adr/NNNN-*.md`；需求变更落在 PRD 对应编号。
3. 每个源文件保留头部 `SPDX-License-Identifier: GPL-3.0-only`。
4. 引入新依赖前确认许可证与 GPL-3.0-only 兼容，并说明用途。
5. `windows` crate 按需开启 features，不一次性全量开启。
6. **合并用 squash，且提交标题自带 PR 号**（与历史一致：`…（ADR 0044） (#199)`）：
   ```powershell
   gh pr merge <n> --squash --delete-branch --subject "<同 PR 标题> (#<n>)" --body ""
   ```
   本仓库 squash 消息模板是 `COMMIT_OR_PR_TITLE` + `COMMIT_MESSAGES`，**但传 `--subject` 会整体覆盖模板、`(#N)` 不再自动追加**；`main` 分支保护不开 force push（`allow_force_pushes=false`、`enforce_admins=true`），漏了就改不回来，只能将错就错。反之若不传 `--subject`（让模板生效），标题取“分支上唯一 commit 的标题”，而 commit 标题在建 PR 前就固定了、写不进 PR 号，所以推荐前者。

## 代码约定

- 目录结构固定为 PRD §6.2 模块划分：`app/`、`capture/`、`overlay/`、`pin/`、`editor/`、`render/`、`longshot/`、`output/`、`settings/`、`theme/`。
- **单文件源码 ≤300 行**（硬性；`#[cfg(test)]` 测试块不计入）。超出时按职责拆出子模块（如 `overlay/` 下的 `wndproc/geometry/surface/cursor/selection/interaction/annotate/toolbar/`），子模块内 `pub(super)` 共享父模块实现。
- 模块 doc 注释中标注对应需求编号（SYS-1、CAP-2、EDT-1…），便于追溯。
- 标注采用矢量对象模型（底图不变，对象列表叠加），渲染用脏矩形局部重绘。
- 所有坐标统一为物理像素（Per-Monitor V2 manifest）。
- **界面字号不得偏小**（维护者反复反馈，已踩至少两次：issue #255 的取色浮层 15/12/11、
  更早的尺寸提示 11px）。默认起步值：
  - 用户要读的**主数据**（色值、尺寸、坐标）≥ **16**，重要数据（取色色值）**18～20**；
  - **次级正文**（说明、坐标、按键提示）≥ **15**，不得用 11～12 那一档；
  - **禁用态**色（`icon_dim`）只能用于真正禁用 / 占位的元素，**不得拿来画正文**——它的 alpha
    在两种主题下都只有 65～70，看起来就是「字太小太淡水」。
  - 新增弹窗 / 浮层 / 面板时先写「最小字号」断言测试（参考 `picker::draw::tests::fonts_are_not_tiny`），
    再调布局，而不是先摆得紧凑再被人投诉。
- **一次只动一个需求的改动面**：新增功能发现既有的无关问题（如某处配色 / 字号不对），
  在当前分支一并修可以，但必须在汇报里单独列出来，不能静默夹带。

## 性能红线（必须守住）

- 待机 CPU 0%（无轮询、无定时器，长截图期间除外）
- 待机内存（Private Working Set）≤ 15 MB
- 热键到覆盖层显示 ≤ 150 ms（1080p）/ ≤ 250 ms（4K）
- 交互 ≥ 60 FPS，不依赖 GPU 合成

## 注意事项

- **权限按账户能力取最高**（manifest `highestAvailable`，见 ADR 0048 / ADR 0003 修订注记）：管理员账户照旧自动提权（可覆盖/操作管理员窗口），标准用户以普通权限直接启动（否则公司电脑上拿不到 UAC 凭据的用户根本跑不起来，issue #198）。**不要改回 `requireAdministrator`**，**也不要改成 `asInvoker`**（后者会让管理员账户默认不提权，截管理员窗口前要先手动重开）。未提权时启动弹一次托盘气泡说明「高权限窗口截不到」，自启任务的 `/RL` 跟随权限（`HIGHEST` / `LIMITED`）；开机自启必须用任务计划（`schtasks`）而非 HKCU Run 键。
- 无 GPU 可用：模糊、缩放、重采样等重操作需盒式近似 + 局部缓存 + 低质量预览，禁止全帧逐像素重算。
- 长截图（M4）是最大风险点：采用纯手动滚动（自动滚动易误判到底，已移除），拼接要处理固定区域（页眉/页脚），失败提供撤销最后一段入口。
- 贴图窗口用 `WS_EX_TOPMOST | WS_EX_TOOLWINDOW` 分层窗口，窗口静止时禁止任何重绘。
- **不把截图内容发往任何外部服务**（OCR / 翻译已撤销，ADR 0035）：新增功能若涉及出站请求，必须在 PRD 与 ADR 里先写明并默认关闭。
- **禁止移除 `.cargo/config.toml` 的 `+crt-static`**（ADR 0021）：MSVC 默认动态链接 CRT（`/MD`），去掉后 exe 会导入 `VCRUNTIME140.dll` 与 `api-ms-win-crt-*.dll`，用户机器没装 VC++ 运行库就双击报「找不到 VCRUNTIME140.dll」（已有真实用户反馈）。`scripts/package.ps1` 会解析 PE 导入表拦下这类回归，但**不要靠它兜底**。
- 发布前跑 `cargo deny check`（配置 `deny.toml`）；依赖变更后用 `scripts/gen-third-party.ps1` 重新生成 `THIRD-PARTY.md`。
- 中文和英文界面文案放在 src/i18n 下。发布前检查 cargo fmt、cargo test、scripts/check-i18n.ps1 和打包产物。
