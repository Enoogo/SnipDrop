# SnipDrop 图标

界面使用 [Google Material Symbols Outlined](https://github.com/google/material-design-icons/tree/master/symbols/web) 的 24 px 光学尺寸版本，按 Apache-2.0 授权。参见 [第三方组件声明](../../../THIRD-PARTY.md)。图标以 SVG 路径随程序编译，无需安装图标字体。

文件来自 `symbols/web/<名称>/materialsymbolsoutlined/<名称>_24px.svg`。删除固定宽高及颜色，保留 viewBox，使用 `fill="currentColor"`。荧光笔使用填充变体。渲染器按路径边界居中并应用主题颜色。

| 目录 | 文件名 | Material Symbols |
| --- | --- | --- |
| panel | general / toolbar / keys / storage / theme / drop | settings / dashboard_customize / keyboard / folder_open / palette / drag_indicator |
| panel | capture / exit / info / expand / delete | screenshot_region / power_settings_new / info / expand_more / delete |
| panel | checked / partial / empty | check_box / indeterminate_check_box / check_box_outline_blank |
| status | check / cross | check / close |
| toolbar | move / rect / arrow / text | open_with / crop_free / arrow_outward / text_fields |
| toolbar | blur / highlight / glow / number | blur_on / format_ink_highlighter (fill1) / flashlight_on / counter_1 |
| toolbar | line / ellipse / freehand / watermark | horizontal_rule / circle / draw / branding_watermark |
| toolbar | fill / undo / redo | format_color_fill / undo / redo |
| toolbar | pin / longshot / copy / save / quick_save | push_pin / unfold_more / content_copy / save / download |
| toolbar | bold / italic / minus / plus | format_bold / format_italic / remove / add |

在 `src/render/icon/data.rs` 登记新图标，运行 `cargo test render::icon` 检查解析、墨水覆盖率和留白。在 Windows 运行 `cargo test manual_application_icon -- --ignored` 可以用 assets/icons/logo.svg 中的 SD 字标生成多尺寸 `target/app.ico`，替换 `assets/icons/app.ico` 后重新构建。
