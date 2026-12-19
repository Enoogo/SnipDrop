# SnipDrop 1.0.0

[下载 Windows x64 单文件 EXE](https://github.com/Enoogo/SnipDrop/releases/download/v1.0.0/SnipDrop.exe) · [便携包和校验值](https://github.com/Enoogo/SnipDrop/releases/tag/v1.0.0) · [English](README.en.md)

按 **F1** 框选，松开鼠标，截图就会变成屏幕左上角的置顶缩略图。可以连续截几张，再逐张拖进文件夹、聊天窗口或上传区域。

## 第一次使用

1. 在 Windows 10 / 11 x64 上直接运行 `SnipDrop.exe`，无需安装 Rust。程序会常驻系统托盘。此版本未签名，管理员账户可能会看到 UAC 提示。
2. 右键托盘图标，打开 **设置 → 保存**。选择快速保存目录和 PNG、JPEG 或 WebP 格式。默认目录为 `%USERPROFILE%\Pictures\snipdrop`。
3. 打开 **设置 → Drop**，启用 **开启 Drop**。总开关默认关闭，关闭时沿用原有截图和标注流程。
4. 按 **F1**，拖出选区，或单击吸附的窗口。选区确定前还可以用 **F** 选择当前显示器，**R** 复用上次区域。

## Drop 设置

| 设置 | 默认值 | 效果 |
| --- | --- | --- |
| 开启 Drop | 关闭 | 打开后自动快存，关闭时收起所有缩略图并保留文件。 |
| 截图后显示编辑界面 | 关闭 | 打开后可先标注，再点保存或按 Ctrl+S。保存和快速保存都会生成缩略图。 |
| 缩略图比例 | 20% | 点击输入框，输入大于 0 且不超过 100 的百分数，如 12.5、25%、50% 或 100%，回车确认。Esc 放弃修改。 |

比例只影响新缩略图，磁盘文件按选区原始尺寸保存。缩略图在主屏工作区从左到右紧排，行满自动换行。整屏排不下时会临时缩小，移走一张后重新排列。为防止连续截图覆盖前一张，Drop 模式为同名文件加序号，并以缩略图代替快存通知。

## 拖放与收起

- **文件夹**。拖到资源管理器，默认请求移动原文件。最终操作由接收目标和系统处理。
- **其他应用**。拖到支持文件拖放的输入框、聊天窗口或上传区域。只接收复制的应用会保留快存原件。普通纯文本框可能不接收文件。
- **取消**。按 Esc 或拖到拒收文件的位置，缩略图会保留。右键单击缩略图可单独收起，原件保留。
- **普通贴图**。F3 仍是原有贴图功能。如需长截图，请开启编辑界面后使用工具栏或按 S。

程序配置位于 `%APPDATA%\snipdrop\config.toml`。若 F1 或 F3 已被占用，请在「快捷键」页调整。新版从 [SnipDrop Releases](https://github.com/Enoogo/SnipDrop/releases) 手动获取。

## 构建

使用 Windows x64 的 Rust stable。MSVC 目标需 C++ Build Tools 与 Windows SDK。GNU 目标使用 Rust 随附的链接器和 MinGW 库，另将 LLVM-MinGW 的 windres 加到 PATH。打包使用 PowerShell 7。

```powershell
cargo build --locked --release
cargo fmt --check
cargo test --locked -- --skip clipboard_write_returns_ok_and_leaves_dib --skip text_clipboard_write_then_read
cargo test --locked drop -- --ignored --test-threads=1
pwsh -NoProfile -File scripts/package.ps1 -SkipBuild
```

上面的常规测试命令跳过会覆盖当前剪贴板的两项测试。Drop 集成测试在交互桌面使用合成截图、临时文件和 Windows Shell 文件夹。打包产物位于 `dist`。

## 来源与许可

SnipDrop 是基于 [bd-dxg/airsnip](https://github.com/bd-dxg/airsnip) 1.2.1 的独立改编版。2026-12-19 的改编加入 Drop 工作流，替换关于页，使用独立配置和开机启动任务，移除上游自动更新通道。沿用 AirSnip 图标与原有开源许可。历史设计文档保留上游版本说明，本版变更见 [ADR 0062](docs/adr/0062-snipdrop.md)。

按 **GPL-3.0-only** 发布。见 [LICENSE](LICENSE)、[第三方组件声明](THIRD-PARTY.md) 和 [对应版本源码](https://github.com/Enoogo/SnipDrop/tree/v1.0.0)。
