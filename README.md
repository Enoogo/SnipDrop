# SnipDrop 1.1.0

[下载 Windows x64 单文件 EXE](https://github.com/Enoogo/SnipDrop/releases/download/v1.1.0/SnipDrop.exe) · [便携包和校验值](https://github.com/Enoogo/SnipDrop/releases/tag/v1.1.0) · [English](README.en.md)

按 **Ctrl+Alt+S** 开始截图。开启 Drop 后，框选完成就会生成置顶缩略图。可以先把几张图排在一起，再拖进文件夹、聊天窗口或上传区域。

## 第一次使用

1. 在 Windows 10 或 11 x64 上，将 `SnipDrop.exe` 放到可写文件夹后运行。无需安装 Rust。程序常驻系统托盘，此版本未签名，管理员账户可能会看到 UAC 提示。
2. 右键托盘图标，打开 **设置 → 保存**。默认快存目录是 EXE 旁的 `Temp`，首次保存时创建。点击路径可更换目录。支持 PNG、JPEG 和 WebP。
3. 在 **设置 → Drop** 中打开 **开启 Drop**。默认关闭，关闭时仍可使用普通截图和标注。需要标注时可打开 **截图后显示编辑界面**，编辑完点击保存。
4. 按 **Ctrl+Alt+S**，拖出选区或点击识别到的窗口。点界面上的信息图标查看操作说明。

## 移动、投放与清理

- **挪动缩略图**。拖动后直接松手，缩略图会留在当前位置。当前拖动的那张在最上层，邻近缩略图默认会让开。Esc 可取消拖动。
- **投放文件**。拖到目标上方，让鼠标在半径 **12 像素**内停留超过 **500 毫秒**再松手。到达或超出半径时重新计时。两项都能在 Drop 页调整。桌面遵循相同的规则，停留后松手可能会把文件移到桌面。
- **接收结果**。资源管理器默认请求移动，接收方决定实际操作。只接受复制的应用会保留快存原件。若目标拒收，缩略图留在松手处。
- **收起与清空**。右键收起一张，或在 **设置 → 快捷键 → Drop** 绑定 **清空缩略图**。**默认会删除对应的快存文件**。如需保留，先打开 **收起或清空时保留文件**。清空只处理屏幕上的 Drop 缩略图，不清理整个目录。关闭 Drop 或退出程序会保留文件。

## 缩略图外观和排列

新缩略图默认按原图的 **30%** 显示，可输入大于 0 且不超过 100 的百分数，按 Enter 确认。阴影和圆角默认开启，圆角半径初始为 8 像素。外观不会改变原文件。Drop 为同名文件自动加序号。

**允许缩略图重叠** 默认关闭。下方的 **斥力范围** 控制图片边缘的最小间距，默认 8 像素。设为 0 时可以贴边。打开重叠选项后可自由叠放，斥力范围停用。

默认从主屏工作区左上角横向排满再换行，也可以从其他三个角开始，或选择先纵向排列。自动排列会优先保留手动放置的位置。屏幕放不下时，会先缩小间距，必要时重新排列并缩小预览。

## 从 1.0.0 升级

配置位于 `%APPDATA%\snipdrop\config.toml`。升级会沿用已保存的设置。要采用新版快捷键，可在快捷键页使用 **全部恢复默认**，这会重置自定义按键。新配置中截图为 Ctrl+Alt+S，其他截图键、五项输出键和清空缩略图键均未设置，工具键不变。界面仅提供 English 和简体中文。语言默认跟随系统，中文系统显示简体中文，其他系统显示英文。旧版已移除的语言偏好会回退到跟随系统。

从 [GitHub Releases](https://github.com/Enoogo/SnipDrop/releases) 手动获取更新。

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

SnipDrop 是基于 [bd-dxg/airsnip](https://github.com/bd-dxg/airsnip) 1.2.1 的独立改编版。2026-12-19 的改编加入 Drop 工作流，替换关于页，使用独立配置和开机启动任务，移除上游自动更新通道。沿用 AirSnip 图标与原有开源许可。历史设计文档保留上游版本说明，Drop 的设计见 [ADR 0062](docs/adr/0062-snipdrop.md) 和 [ADR 0063](docs/adr/0063-drop.md)。

按 **GPL-3.0-only** 发布。见 [LICENSE](LICENSE)、[第三方组件声明](THIRD-PARTY.md) 和 [对应版本源码](https://github.com/Enoogo/SnipDrop/tree/v1.1.0)。
