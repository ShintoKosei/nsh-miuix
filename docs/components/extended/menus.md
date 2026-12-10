# Cascading Menus

OS4 frosted glass action menus powered by the shared `GlassTransformPopup` bounds morph, staggered element-own Gaussian blur, and in-place cascading submenus (`GlassSecondaryPopup`).

Includes: `DropdownMenu`, `DropdownMenuItem`, `DropdownMenuSeparator`, `DropdownMenuSub`, `DropdownMenuSubTrigger`.

## Usage Example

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
      trigger={<IconButton icon="More" glass accessibilityLabel="More actions" />}
      anchorIcon="More"
      placement="bottom"
      align="end"
    >
      <DropdownMenuItem icon="Refresh" onSelect={() => {}}>
        Refresh
      </DropdownMenuItem>
      <DropdownMenuSub
        trigger={<DropdownMenuSubTrigger icon="Sort">Sort By</DropdownMenuSubTrigger>}
      >
        <DropdownMenuItem
          checked={sort() === "name"}
          closeOnSelect={false}
          onSelect={() => sort.set("name")}
        >
          Name
        </DropdownMenuItem>
        <DropdownMenuItem
          checked={sort() === "date"}
          closeOnSelect={false}
          onSelect={() => sort.set("date")}
        >
          Date Modified
        </DropdownMenuItem>
      </DropdownMenuSub>
      <DropdownMenuSeparator />
      <DropdownMenuItem icon="Delete" destructive onSelect={() => {}}>
        Delete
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
        .child(dropdown_menu_item().icon("Refresh").child("Refresh"))
        .child(
            dropdown_menu_sub()
                .trigger(dropdown_menu_sub_trigger().icon("Sort").child("Sort By"))
                .child(
                    dropdown_menu_item()
                        .checked(move || Some(sort.get() == "name"))
                        .close_on_select(false)
                        .on_select(move || sort.set(SharedString::from("name")))
                        .child("Name"),
                ),
        )
        .child(dropdown_menu_separator())
        .child(dropdown_menu_item().icon("Delete").destructive(true).child("Delete"))
}
```

:::

## API Reference

| Component | Key Props | Events |
| :--- | :--- | :--- |
| `DropdownMenu` | `trigger` (`JSX.Element`), `open`, `defaultOpen`, `placement` (`"top" \| "bottom" \| "left" \| "right"`), `align` (`"start" \| "center" \| "end"`), `anchorIcon` (shared-element morph echo icon) | `onOpenChange({ open, reason })` |
| `DropdownMenuItem` | `icon`, `checked` (`boolean \| null`), `destructive`, `disabled`, `closeOnSelect` (`true`), `children` | `onSelect` |
| `DropdownMenuSeparator` | Standard host props (hairline `divider-line`) | — |
| `DropdownMenuSub` | `trigger` (`DropdownMenuSubTrigger`), `open`, `disabled`, `backLabel` (`"Back"`), `children` | `onOpenChange({ open, reason })` |
| `DropdownMenuSubTrigger` | `icon`, `disabled`, `children` | — |
