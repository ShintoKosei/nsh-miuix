# 动作菜单与级联子菜单

采用统一的 OS4 `GlassTransformPopup` 锚点边界形变与元素自身高斯模糊，支持原地展开二级级联子菜单（`GlassSecondaryPopup`）。

包含组件：`DropdownMenu`、`DropdownMenuItem`、`DropdownMenuSeparator`、`DropdownMenuSub`、`DropdownMenuSubTrigger`。

## 使用示例

::: code-group

```tsx [TSX]
import { signal } from "nsh";
import {
  DropdownMenu,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubTrigger,
  IconButton,
} from "nsh-miuix";

export function MenusDemo() {
  const sort = signal("name");

  return (
    <DropdownMenu
      trigger={<IconButton icon="More" glass accessibilityLabel="更多操作" />}
      anchorIcon="More"
      placement="bottom"
      align="end"
    >
      <DropdownMenuItem icon="Refresh" onSelect={() => {}}>
        刷新
      </DropdownMenuItem>
      <DropdownMenuSub
        trigger={<DropdownMenuSubTrigger icon="Sort">排序方式</DropdownMenuSubTrigger>}
      >
        <DropdownMenuItem
          checked={sort() === "name"}
          closeOnSelect={false}
          onSelect={() => sort.set("name")}
        >
          按名称
        </DropdownMenuItem>
        <DropdownMenuItem
          checked={sort() === "date"}
          closeOnSelect={false}
          onSelect={() => sort.set("date")}
        >
          按修改时间
        </DropdownMenuItem>
      </DropdownMenuSub>
      <DropdownMenuSeparator />
      <DropdownMenuItem icon="Delete" destructive onSelect={() => {}}>
        删除
      </DropdownMenuItem>
    </DropdownMenu>
  );
}
```

```rust [Rust]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn MenusDemo() -> impl IntoElement {
    let sort = signal(SharedString::from("name"));

    dropdown_menu()
        .trigger(icon_button().icon("More").glass(true))
        .anchor_icon("More")
        .placement(Placement::Bottom)
        .align(Align::End)
        .child(dropdown_menu_item().icon("Refresh").child("刷新"))
        .child(
            dropdown_menu_sub()
                .trigger(dropdown_menu_sub_trigger().icon("Sort").child("排序方式"))
                .child(
                    dropdown_menu_item()
                        .checked(move || Some(sort.get() == "name"))
                        .close_on_select(false)
                        .on_select(move || sort.set(SharedString::from("name")))
                        .child("按名称"),
                ),
        )
        .child(dropdown_menu_separator())
        .child(dropdown_menu_item().icon("Delete").destructive(true).child("删除"))
}
```

:::

## API 速查表

| 组件 | 关键属性 | 事件 |
| :--- | :--- | :--- |
| `DropdownMenu` | `trigger`（`JSX.Element`）、`open`、`defaultOpen`、`placement`（`"top" \| "bottom" \| "left" \| "right"`）、`align`（`"start" \| "center" \| "end"`）、`anchorIcon`（共享元素形变过渡图标） | `onOpenChange({ open, reason })` |
| `DropdownMenuItem` | `icon`、`checked`（`boolean \| null`）、`destructive`、`disabled`、`closeOnSelect`（默认 `true`）、`children` | `onSelect` |
| `DropdownMenuSeparator` | 标准宿主属性（`divider-line` 细分割线） | — |
| `DropdownMenuSub` | `trigger`（`DropdownMenuSubTrigger`）、`open`、`disabled`、`backLabel`（默认 `"Back"`）、`children` | `onOpenChange({ open, reason })` |
| `DropdownMenuSubTrigger` | `icon`、`disabled`、`children` | — |
