# Dropdowns & Spinners

Anchored OS4 glass dropdown preferences and rich spinner pickers supporting single-group, multi-group (`HorizontalDivider`), popup morph (`GlassTransformPopup`), and centered dialog presentations.

Includes: `DropdownPreference`, `SpinnerPreference`.

## Usage Example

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
        title="Appearance"
        summary="Follow OS or force Light/Dark"
        value={themeMode()}
        items={[
          { value: "system", title: "Follow System" },
          { value: "light", title: "Light" },
          { value: "dark", title: "Dark" },
        ]}
        onChange={(e) => themeMode.set(e.value)}
      />
      <HorizontalDivider />
      <SpinnerPreference
        title="Monet Key Color"
        mode="popup"
        value={accent()}
        items={[
          { value: "blue", title: "Ocean Blue", summary: "HyperOS default", color: "#3482ff" },
          { value: "green", title: "Emerald", summary: "Botanical green", color: "#36d167" },
          { value: "purple", title: "Iris", summary: "Deep violet", color: "#7c4dff" },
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
                .title("Appearance")
                .items(vec![
                    SelectItem::new("system", "Follow System"),
                    SelectItem::new("light", "Light"),
                    SelectItem::new("dark", "Dark"),
                ])
                .default_value("system"),
        )
        .child(horizontal_divider())
        .child(
            spinner_preference()
                .title("Monet Key Color")
                .mode(SpinnerMode::Popup)
                .value(move || Some(accent.get()))
                .items(vec![
                    SpinnerItem {
                        value: "blue".into(),
                        title: "Ocean Blue".into(),
                        summary: Some("HyperOS default".into()),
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

## API Reference

### `DropdownPreference`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `title` / `summary` | `string` / `string \| null` | — | Row title and optional summary. |
| `items` | `SelectItem[]` | `[]` | Single-group items (`{ value, title, disabled?, group? }`). |
| `groups` | `DropdownGroup[]` | `[]` | Multi-group independent selection entries (`{ items, selected? }`) separated by `1.5px` dividers. |
| `value` / `defaultValue` / `placeholder` | `string \| null` | `null` | Selected item value and fallback label. |
| `showValue` / `collapseOnSelection` | `boolean` / `boolean \| null` | `true` / auto | Displays chosen value(s); auto-collapses in single-group mode. |
| `windowMode` / `holdDown` / `disabled` | `boolean` | `false` | Single-line auto-growing window popup (`WindowDropdownPreference`) & row state. |
| `startAction` | `JSX.Element` | — | Optional leading icon slot. |
| **Events** | `onChange({ value })`, `onChangeGroup({ groupIndex, value })`, `onOpenChange({ open })` | — | Single-group, multi-group, and popup lifecycle callbacks. |

### `SpinnerPreference`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `title` / `summary` | `string` / `string \| null` | — | Setting title and optional helper summary. |
| `mode` | `"popup" \| "dialog"` | `"popup"` | Anchored `GlassTransformPopup` or centered `Dialog` picker. |
| `dialogButtonText` / `centerInContent` | `string` / `boolean` | `"OK"` / `false` | Dialog confirm button label & `Scaffold` content-pane anchoring. |
| `items` / `groups` | `SpinnerItem[]` / `SpinnerGroup[]` | `[]` | Rich options (`{ value, title, summary?, icon?, color?, disabled? }`) or grouped entries. |
| `value` / `defaultValue` / `collapseOnSelection` | `string \| null` / `boolean \| null` | `null` | Controlled/uncontrolled value and selection close behavior. |
| `startAction` / `disabled` | `JSX.Element` / `boolean` | — / `false` | Optional leading slot and disabled flag. |
| **Events** | `onChange({ value })`, `onChangeGroup({ groupIndex, value })`, `onOpenChange({ open })` | — | Selection and popup/dialog open-state callbacks. |
