# 按钮与悬浮操作

涵盖主要、默认、危险、幽灵、圆形图标以及 OS4 毛玻璃悬浮操作控件，全部内置 Miuix 原生按压回弹反馈。

包含组件：`Button`、`TextButton`、`IconButton`、`FloatingActionButton`、`FloatingToolbar`。

## 使用示例

::: code-group

```tsx [TSX]
import { signal, View } from "nsh";
import {
  Button,
  FloatingActionButton,
  FloatingToolbar,
  IconButton,
  TextButton,
} from "nsh-miuix";

export function ActionsDemo() {
  const saving = signal(false);

  return (
    <View class="flex-col gap-[12px]">
      <View class="flex-row gap-[8px] items-center">
        <Button variant="primary" loading={saving()} onPress={() => saving.set(true)}>
          保存
        </Button>
        <Button variant="default" onPress={() => {}}>取消</Button>
        <Button variant="destructive" onPress={() => {}}>删除</Button>
        <TextButton variant="primary" onPress={() => {}}>了解更多</TextButton>
        <IconButton icon="Tune" glass accessibilityLabel="设置" onPress={() => {}} />
      </View>

      <FloatingActionButton icon="Add" glass accessibilityLabel="新建" onPress={() => {}} />

      <FloatingToolbar visible position="bottomCenter" orientation="horizontal" glass>
        <IconButton icon="Edit" onPress={() => {}} />
        <IconButton icon="Share" onPress={() => {}} />
        <IconButton icon="Delete" onPress={() => {}} />
      </FloatingToolbar>
    </View>
  );
}
```

```rust [Rust]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn ActionsDemo() -> impl IntoElement {
    view()
        .flex_row()
        .gap(px(8.0))
        .child(button().variant(ButtonVariant::Primary).child("保存"))
        .child(button().variant(ButtonVariant::Destructive).child("删除"))
        .child(text_button().variant(TextButtonVariant::Primary).child("了解更多"))
        .child(icon_button().icon("Tune").glass(true))
        .child(floating_action_button().icon("Add").glass(true))
}
```

:::

## API 速查表

| 组件 | 属性 | 事件 |
| :--- | :--- | :--- |
| `Button` | `variant`（`"default" \| "primary" \| "destructive" \| "ghost"`）、`size`（`"xs" \| "sm" \| "md" \| "lg"`）、`disabled`、`loading`、`accessibilityLabel` | `onPress` |
| `TextButton` | `variant`（`"primary" \| "default" \| "destructive"`）、`size`、`disabled`、`accessibilityLabel` | `onPress` |
| `IconButton` | `icon`（`string`）、`size`、`disabled`、`glass`（`boolean \| null`，在毛玻璃 `TopAppBar` 内省略时随滚动自动显现）、`accessibilityLabel` | `onPress` |
| `FloatingActionButton` | `icon`、`glass`（`56px` 毛玻璃圆胶囊 / `60px` 实色圆形）、`disabled`、`hidden`（滚动时平滑缩隐）、`accessibilityLabel` | `onPress` |
| `FloatingToolbar` | `visible`、`position`（`"topStart" \| "centerStart" \| "bottomStart" \| "topEnd" \| "centerEnd" \| "bottomEnd" \| "topCenter" \| "bottomCenter" \| "center"`）、`orientation`（`"horizontal" \| "vertical"`）、`glass` | — |
