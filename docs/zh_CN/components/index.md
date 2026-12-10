# 组件总览

`nsh-miuix` 通过单一纯安全 Rust `nshm` 原生模块（`#[native_module("nsh-miuix")]`）导出 **50+ 个 HyperOS / Miuix 原生组件**。每个组件在 **TSX**（`import { ... } from "nsh-miuix"`）与 **纯 Rust**（`use nsh_miuix::*`）中均共享完全一致的交互语义、物理弹簧动效与三层设计令牌。

## 基础组件

| 分组 | 包含组件 | 文档链接 |
| :--- | :--- | :--- |
| **应用外壳与响应式导航** | `Scaffold`、`TopAppBar`、`NavigationBar`、`NavigationBarItem`、`NavigationRail`、`NavigationRailItem`、`TopNavigationCapsule`、`NavStack`、`TabDeck`、`TabPane`、`TabRow`、`Tab`、`BreadcrumbBar` | [应用外壳与响应式导航](/zh_CN/components/basic/shell) |
| **按钮与悬浮操作** | `Button`、`TextButton`、`IconButton`、`FloatingActionButton`、`FloatingToolbar` | [按钮与悬浮操作](/zh_CN/components/basic/actions) |
| **输入与选择控件** | `Switch`、`Checkbox`、`RadioGroup`、`Radio`、`Slider`、`VerticalSlider`、`RangeSlider`、`NumberPicker`、`TextField`、`SearchBar`、`ColorPicker`、`ColorPalette` | [输入与选择控件](/zh_CN/components/basic/inputs) |
| **容器、排版与展示** | `Surface`、`Card`、`Collapsible`、`ScrollArea`、`ScrollSync`、`MiuixText`、`SmallTitle`、`Badge`、`HorizontalDivider`、`VerticalDivider`、`Icon`、`Icons`、`AnimatedCheckmark` | [容器、排版与展示](/zh_CN/components/basic/display) |
| **反馈与模态浮层** | `Dialog`、`BottomSheet`、`Snackbar`、`Toaster`、`Tooltip`、`RichTooltip`、`ProgressIndicator`、`MorphOverlay`、`MorphTrigger` | [反馈与模态浮层](/zh_CN/components/basic/overlays) |

## 设置项与级联菜单

| 分组 | 包含组件 | 文档链接 |
| :--- | :--- | :--- |
| **设置行组件家族** | `BasicComponent`、`ArrowPreference`、`SwitchPreference`、`CheckboxPreference`、`RadioButtonPreference`、`SliderPreference` | [设置行组件家族](/zh_CN/components/extended/preferences) |
| **下拉与高级选择器** | `DropdownPreference`、`SpinnerPreference` | [下拉与高级选择器](/zh_CN/components/extended/dropdowns) |
| **动作菜单与级联子菜单** | `DropdownMenu`、`DropdownMenuItem`、`DropdownMenuSeparator`、`DropdownMenuSub`、`DropdownMenuSubTrigger` | [动作菜单与级联子菜单](/zh_CN/components/extended/menus) |

## OS4 毛玻璃与光学表面

| 分组 | 包含组件 | 文档链接 |
| :--- | :--- | :--- |
| **OS4 毛玻璃导航与搜索** | `GlassNavigationRail`、`GlassSearchOverlay`、OS4 `glass` 模式（`TopAppBar` / `NavigationBar` / `FloatingToolbar` / `FloatingActionButton`） | [OS4 毛玻璃导航与搜索](/zh_CN/components/glass/glass-shell) |
| **光学模糊与流光背景** | `BlurSurface`、`BgEffectSurface`、`BlurBlendLayer`、`EdgeStrokeSize` | [光学模糊与流光背景](/zh_CN/components/glass/blur) |
