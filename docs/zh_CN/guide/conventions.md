# 组件开发规范

## 核心架构原则

1. **一套 Rust 核心同时服务 TSX 与 Rust。** 每个组件位于 `src/components/<name>.rs`，在 `src/lib.rs` 中重导出，并以独立分号语句注册在 `#[native_module("nsh-miuix")]` 内（启用 `nsh-macros 0.10.0` 分片编译与 `.d.ts` 自动生成）。
2. **复用 `nsh-base` 无障碍与交互原语。** 交互控件均封装对应的 `nsh_base` 基础组件（`button`、`switch`、`checkbox`、`radio_group`/`radio`、`tabs`/`tab`、`slider`、`select`、`dialog`、`sheet`、`toast`、`scrollbar`、`tooltip`、`popover`）及 `nsh_core::element::input`，确保键盘导航、焦点管理、Escape/外部点击关闭与读屏语义完整一致。
3. **零硬编码颜色字面量。** 所有颜色、圆角、间距与字号必须通过 `crate::theme::theme()` 响应式读取。
4. **浮层 Portal 继承 `ThemeScope`。** `Dialog`、`BottomSheet`、`DropdownMenu`、`DropdownPreference` 与 `SpinnerPreference` 均通过 `capture_scope()` 捕获外层作用域并在 Portal 中重注入，保证局部浅/深色、莫奈色板与缩放倍率一致生效。
5. **图标单一数据源。** 580 枚可变矢量符号轮廓统一托管于 Rust（`src/foundation/symbol_data.rs`），通过 `Icons.names()` 与 `Icons.category(name)` 导出给 TSX。

## Miuix 视觉与交互约束

- **分组卡片（`Card`）**：采用 `16px` 圆角（`radius-lg`）并开启 `overflow_hidden()`，避免内部设置项与按压反馈溢出圆角边界。
- **设置项家族（`*Preference`）**：`SwitchPreference`、`CheckboxPreference`、`RadioButtonPreference` 整行均为单一可访问点击热区；`disabled` 阻断整行响应。
- **HyperOS 特色控件**：
  - `Switch`：圆润胶囊轨道（`49×28px`）搭配白色圆形滑块与按压弹性膨胀。
  - `Slider`：厚胶囊轨道（`28px` 高度）搭配 `primary` 填充与磁吸 `keyPoints`。
  - `TextField`：柔和无边框填充底（`secondary-container`），聚焦时切换为 `primary` 描边（错误时切换为 `error`）。
- **动效与无障碍**：按压反馈严格尊重 `reduce_motion()`；装饰性元素（`HorizontalDivider`）对屏幕阅读器隐藏。

## NSH 0.10 关键工程红线

- **严禁在 `.style_when(...)` 中写入 `pointer_events(PointerEvents::None)`**：`style_when` 修改的 `class_props.pointer_events` 会级联污染可复用的子元素树。必须直接绑定 `.pointer_events(move || if cond() { PointerEvents::None } else { PointerEvents::Auto })`。
- **全窗 `overlay()` 宿主必须添加 `.inset_0()`**：仅含 `.absolute()` 子节点的裸 `overlay()` 命中框会坍缩为 `0×0`，导致点击外部无法关闭浮层。
- **嵌套组件内的 `Slot` 需外包普通 `view()`**：将 `props.start_action.place(...)` 包裹在 `view().child(...)` 中再传入 `base_button()` / `base_switch()`，避免槽位归属警告。

## Headless 优先验证工作流

所有几何 `Bounds`、弹簧中段轨迹（`t = 40ms / 80ms / 150ms`）、手势仲裁（`HorizontalControlLock`）、7 态生命周期（初始 / 入场 / 退场 / 反转 / 快速连点 / 中途打断 / 卸载）与静止零唤醒均通过 `nsh_testing::Headless` + `Clock::manual()` 在毫秒级内完成回归：

```sh
# 日常定向单测（< 2 秒）
cargo test --test motion final_polish_

# 发版前全量 6 门禁校验
cargo fmt --check
cargo check --all-targets
cargo test
cd gallery && nsh check && nsh build && nsh test -v
```
