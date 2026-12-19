# SnipDrop 1.3.0

Windows 10 / 11 x64，直接运行 **SnipDrop.exe** 即可，无需安装 Rust。ZIP 附中英文手册和配图。下载后可用 `Get-FileHash .\SnipDrop.exe` 与 SHA256SUMS.txt 核对。

## 这次更新

- 默认浅绿色主题和新的 SD 取景框图标。外观提供八种主题色与工具栏预览，界面缩放、贴图位置改用下拉菜单。
- 工具栏设置按功能分组，配有对应的 Material Symbols 图标和色块。编辑器重新设计了颜色面板，工具提示显示在放大镜上层。
- 新配置默认开启 Drop 和小图放大。滚轮可缩放缩略图，左键菜单支持按时间整理与编辑图片，两项可分别隐藏。编辑确认会保留原件并生成编辑副本。
- 在 **快捷键 → Drop** 绑定 **按住复制并保留缩略图**，可以把同一张图片投放多次。批量清空会遵循收起动画开关。
- 清理旧品牌资源和技术标识。维护脚本请改用 `SNIPDROP_DEBUG`、`SNIPDROP_TIMING` 和 `SNIPDROP_PANEL_DUMP`。窗口类名前缀统一为 `snipdrop.`。

## 升级须知

请先退出旧版。沿用 1.2.0 的配置，已关闭的选项保持原样。**默认右键收起、点 × 或按清空快捷键会删除对应快存文件。** 要保留文件，请先在 Drop 页开启保留选项。需要先标注或截长图，请开启「截图后显示编辑界面」。

[中文图文手册](https://github.com/Enoogo/SnipDrop/blob/v1.3.0/README.md) · [English manual](https://github.com/Enoogo/SnipDrop/blob/v1.3.0/README.en.md)
