# 下拉与高级选择器

支持单组、多独立分组（`1.5px` 分割线）、锚点毛玻璃形变弹窗（`GlassTransformPopup`）与居中模态对话框模式的 Miuix 选择型设置项。

包含组件：`DropdownPreference`、`SpinnerPreference`。

## 使用示例

::: code-group

```tsx [TSX]
import { signal } from "nsh";
import { Card, DropdownPreference, HorizontalDivider, SpinnerPreference } from "nsh-miuix";

export function DropdownsDemo() {
  const themeMode = signal<string | null>("system");
  const accent = signal("blue");

  return (
    <Card>
      <DropdownPreference
        title="外观模式"
        summary="跟随系统或锁定浅色/深色"
        value={themeMode()}
        items={[
          { value: "system", title: "跟随系统" },
          { value: "light", title: "浅色模式" },
          { value: "dark", title: "深色模式" },
        ]}
        onChange={(e) => themeMode.set(e.value)}
      />
      <HorizontalDivider />
      <SpinnerPreference
        title="莫奈种子色"
        mode="popup"
        value={accent()}
        items={[
          { value: "blue", title: "海洋蓝", summary: "HyperOS 默认", color: "#3482ff" },
          { value: "green", title: "翡翠绿", summary: "自然森系", color: "#36d167" },
          { value: "purple", title: "鸢尾紫", summary: "深邃紫韵", color: "#7c4dff" },
        ]}
        onChange={(e) => accent.set(e.value)}
      />
    </Card>
  );
}
```

```rust [Rust]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn DropdownsDemo() -> impl IntoElement {
    let accent = signal(SharedString::from("blue"));

    card()
        .child(
            dropdown_preference()
                .title("外观模式")
                .items(vec![
                    SelectItem::new("system", "跟随系统"),
                    SelectItem::new("light", "浅色模式"),
                    SelectItem::new("dark", "深色模式"),
                ])
                .default_value("system"),
        )
        .child(horizontal_divider())
        .child(
            spinner_preference()
                .title("莫奈种子色")
                .mode(SpinnerMode::Popup)
                .value(move || Some(accent.get()))
                .items(vec![
                    SpinnerItem {
                        value: "blue".into(),
                        title: "海洋蓝".into(),
                        summary: Some("HyperOS 默认".into()),
                        icon: None,
                        color: Some("#3482ff".into()),
                        disabled: false,
                    },
                ])
                .on_change(move |v: &SharedString| accent.set(v.clone())),
        )
}
```

:::

## API 速查表

### `DropdownPreference`

| 属性 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `title` / `summary` | `string` / `string \| null` | — | 设置项主标题与副标题。 |
| `items` | `SelectItem[]` | `[]` | 单组选项列表（`{ value, title, disabled?, group? }`）。 |
| `groups` | `DropdownGroup[]` | `[]` | 多组独立选择项（`{ items, selected? }`），组间由 `1.5px` 分割线分隔。 |
| `value` / `defaultValue` / `placeholder` | `string \| null` | `null` | 当前选中值及未选占位文本。 |
| `showValue` / `collapseOnSelection` | `boolean` / `boolean \| null` | `true` / 自动 | 显示当前选中值；单组默认选后收起，多组默认保持展开。 |
| `windowMode` / `holdDown` / `disabled` | `boolean` | `false` | 启用单行自适应宽度窗口弹窗模式（`WindowDropdownPreference`）与行状态。 |
| `startAction` | `JSX.Element` | — | 可选前导图标槽位。 |
| **事件** | `onChange({ value })`、`onChangeGroup({ groupIndex, value })`、`onOpenChange({ open })` | — | 单组选择、多组选择与弹窗开关回调。 |

### `SpinnerPreference`

| 属性 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `title` / `summary` | `string` / `string \| null` | — | 设置项标题与副标题。 |
| `mode` | `"popup" \| "dialog"` | `"popup"` | 锚点 `GlassTransformPopup` 或居中 `Dialog` 选择器。 |
| `dialogButtonText` / `centerInContent` | `string` / `boolean` | `"OK"` / `false` | 对话框底部按钮文案与 `Scaffold` 内容区居中定位。 |
| `items` / `groups` | `SpinnerItem[]` / `SpinnerGroup[]` | `[]` | 富文本选项（支持 `summary`、`icon`、`color` 色块与 `disabled`）或分组列表。 |
| `value` / `defaultValue` / `collapseOnSelection` | `string \| null` / `boolean \| null` | `null` | 受控/非受控选中值及选后自动关闭策略。 |
| `startAction` / `disabled` | `JSX.Element` / `boolean` | — / `false` | 可选前导槽位与禁用态。 |
| **事件** | `onChange({ value })`、`onChangeGroup({ groupIndex, value })`、`onOpenChange({ open })` | — | 选择变更与浮层开合回调。 |
