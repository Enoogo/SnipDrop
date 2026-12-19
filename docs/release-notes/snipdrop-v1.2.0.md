**Windows 10 / 11 x64** · 直接下载 `SnipDrop.exe` 即可使用，无需安装 Rust。ZIP 另含图文手册和许可证。此版本未签名。

### 从框选到投放

- 按 **Ctrl+Alt+S** 截图，框选后按 **L** 开始长截图。使用即时 Drop 时，请先打开「截图后显示编辑界面」。
- 在「设置 → Drop」开启缩略图。直接拖动可挪位置，在目标处保持鼠标移动距离小于 **3 像素**、停留超过 **300 毫秒**再松手即可尝试投放。
- 最小长边默认 **120 px**，原图更小时保持原大小。可单独开启「放大过小的截图」，默认放大目标为 **160 px**。快存文件保留原始尺寸。
- 鼠标移到缩略图上，点左上角的 **×** 或右键即可收起。收起时缩小并淡出，可关闭动画。

**请注意文件保留设置。** 默认收起或清空会删除关联的快存文件。想保留原件，请先打开「收起或清空时保留快存文件」。关闭 Drop 或退出程序会保留文件。

### 界面与升级

采用 Material 3 浅色和深色主题及 Material Symbols 图标。仅提供简体中文和英语。新版使用独立的 `%APPDATA%\snipdrop\config-v2.toml`，不会读取或覆盖旧设置。请重新设置个人快捷键、保存路径及 Drop 偏好。

[图文手册](https://github.com/Enoogo/SnipDrop/blob/v1.2.0/README.md) · [English](https://github.com/Enoogo/SnipDrop/blob/v1.2.0/README.en.md) · [对应源码](https://github.com/Enoogo/SnipDrop/tree/v1.2.0)
