# Actions & Buttons

Primary, secondary, destructive, ghost, icon, and floating action controls with native Miuix press feedback and OS4 glass capsules.

Includes: `Button`, `TextButton`, `IconButton`, `FloatingActionButton`, `FloatingToolbar`.

## Usage Example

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
          Save
        </Button>
        <Button variant="default" onPress={() => {}}>Cancel</Button>
        <Button variant="destructive" onPress={() => {}}>Delete</Button>
        <TextButton variant="primary" onPress={() => {}}>Learn More</TextButton>
        <IconButton icon="Tune" glass accessibilityLabel="Settings" onPress={() => {}} />
      </View>

      <FloatingActionButton icon="Add" glass accessibilityLabel="New Item" onPress={() => {}} />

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
        .child(button().variant(ButtonVariant::Primary).child("Save"))
        .child(button().variant(ButtonVariant::Destructive).child("Delete"))
        .child(text_button().variant(TextButtonVariant::Primary).child("Learn More"))
        .child(icon_button().icon("Tune").glass(true))
        .child(floating_action_button().icon("Add").glass(true))
}
```

:::

## API Reference

| Component | Props | Events |
| :--- | :--- | :--- |
| `Button` | `variant` (`"default" \| "primary" \| "destructive" \| "ghost"`), `size` (`"xs" \| "sm" \| "md" \| "lg"`), `disabled`, `loading`, `accessibilityLabel` | `onPress` |
| `TextButton` | `variant` (`"primary" \| "default" \| "destructive"`), `size`, `disabled`, `accessibilityLabel` | `onPress` |
| `IconButton` | `icon` (`string`), `size`, `disabled`, `glass` (`boolean \| null` — auto-fades inside glass `TopAppBar` when omitted), `accessibilityLabel` | `onPress` |
| `FloatingActionButton` | `icon`, `glass` (`56px` frosted vs `60px` solid), `disabled`, `hidden` (animated shrink/hide), `accessibilityLabel` | `onPress` |
| `FloatingToolbar` | `visible`, `position` (`"topStart" \| "centerStart" \| "bottomStart" \| "topEnd" \| "centerEnd" \| "bottomEnd" \| "topCenter" \| "bottomCenter" \| "center"`), `orientation` (`"horizontal" \| "vertical"`), `glass` | — |
