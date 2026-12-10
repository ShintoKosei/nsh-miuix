# Feedback & Overlays

Spring-animated dialogs, bottom sheets, snackbars, multi-toast queues, plain & rich tooltips, GPU progress indicators, and shared-anchor morphing preview overlays.

Includes: `Dialog`, `BottomSheet`, `Snackbar`, `Toaster`, `Tooltip`, `RichTooltip`, `ProgressIndicator`, `MorphOverlay`, `MorphTrigger`.

## Usage Example

::: code-group

```tsx [TSX]
import { signal, View } from "nsh";
import {
  BottomSheet,
  Button,
  Dialog,
  IconButton,
  MorphOverlay,
  MorphTrigger,
  ProgressIndicator,
  RichTooltip,
  Snackbar,
  Toaster,
  Tooltip,
} from "nsh-miuix";

export function OverlaysDemo() {
  const dialogOpen = signal(false);
  const sheetOpen = signal(false);
  const snackOpen = signal(false);
  const morph = signal<{ open: boolean; x: number; y: number; w: number; h: number }>({
    open: false, x: 0, y: 0, w: 0, h: 0,
  });

  return (
    <View class="flex-col gap-[12px]">
      <View class="flex-row gap-[8px]">
        <Button variant="primary" onPress={() => dialogOpen.set(true)}>Open Dialog</Button>
        <Button onPress={() => sheetOpen.set(true)}>Open Sheet</Button>
        <Button onPress={() => snackOpen.set(true)}>Show Snackbar</Button>
        <Tooltip placement="bottom">
          <IconButton icon="Info" />
        </Tooltip>
        <RichTooltip
          trigger={<IconButton icon="Help" />}
          title="Quick Tip"
          text="Hover or press to inspect details."
          actionLabel="Got it"
        />
      </View>

      <ProgressIndicator variant="linear" value={65} />
      <ProgressIndicator variant="infinite" />

      <MorphTrigger
        onPress={(b) => morph.set({ open: true, x: b.x, y: b.y, w: b.width, h: b.height })}
      >
        Tap to Morph Preview
      </MorphTrigger>

      <Dialog
        open={dialogOpen()}
        title="Confirm Action"
        summary="This change will sync immediately."
        cancelText="Cancel"
        confirmText="Confirm"
        centerInContent
        onOpenChange={(e) => dialogOpen.set(e.open)}
        onConfirm={() => dialogOpen.set(false)}
      />

      <BottomSheet
        open={sheetOpen()}
        title="Options"
        showHandle
        showConfirm
        centerInContent
        onOpenChange={(e) => sheetOpen.set(e.open)}
        onConfirm={() => sheetOpen.set(false)}
      >
        <View class="py-[12px]">Bottom sheet content</View>
      </BottomSheet>

      <Snackbar
        open={snackOpen()}
        message="Saved successfully"
        variant="success"
        actionLabel="Undo"
        dismissible
        onDismiss={() => snackOpen.set(false)}
      />

      <Toaster items={[]} position="bottom" />

      <MorphOverlay
        open={morph().open}
        originX={morph().x}
        originY={morph().y}
        originWidth={morph().w}
        originHeight={morph().h}
        title="Preview"
        onOpenChange={(e) => morph.update((m) => ({ ...m, open: e.open }))}
      >
        <View class="p-[16px]">Expanded glass preview</View>
      </MorphOverlay>
    </View>
  );
}
```

```rust [Rust]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn OverlaysDemo() -> impl IntoElement {
    let open = signal(false);

    view()
        .flex_col()
        .gap(px(12.0))
        .child(
            button()
                .variant(ButtonVariant::Primary)
                .on_press(move || open.set(true))
                .child("Open Dialog"),
        )
        .child(progress_indicator().variant(ProgressVariant::Linear).value(65.0))
        .child(
            dialog()
                .open(move || open.get())
                .title("Confirm Action")
                .summary("This change will sync immediately.")
                .cancel_text("Cancel")
                .confirm_text("Confirm")
                .center_in_content(true)
                .on_open_change(move |v| open.set(*v))
                .on_confirm(move || open.set(false)),
        )
}
```

:::

## API Reference

| Component | Key Props | Events |
| :--- | :--- | :--- |
| `Dialog` | `open`, `title`, `summary`, `cancelText`, `confirmText`, `destructive`, `secondaryConfirm`, `fullBleedBody`, `closeOnEscape`, `closeOnBackdropPress`, `maxWidth`, `centerInContent`, `largeScreen` | `onOpenChange({ open })`, `onCancel`, `onConfirm` |
| `BottomSheet` | `open`, `defaultOpen`, `title`, `showHandle`, `showConfirm`, `closeOnEscape`, `closeOnBackdropPress`, `centerInContent` | `onOpenChange({ open, reason })`, `onConfirm` |
| `Snackbar` | `open`, `message`, `variant` (`"default" \| "success" \| "error"`), `position` (`"bottom" \| "top"`), `actionLabel`, `dismissible`, `durationMs` (`4000`, `0` = indefinite) | `onAction`, `onDismiss` |
| `Toaster` | `items` (`ToastItem[]`: `{ id, message, variant?, actionLabel?, dismissible? }`), `maxVisible`, `position` | `onAction({ id })`, `onDismiss({ id })` |
| `Tooltip` | `placement`, `align`, `delay`, `open`, `defaultOpen`, `disabled` | `onOpenChange`, `onOpen`, `onClose` |
| `RichTooltip` | `trigger`, `title`, `text`, `actionLabel`, `placement`, `align`, `open`, `defaultOpen` | `onOpenChange`, `onAction` |
| `ProgressIndicator` | `value` (`0..100`), `variant` (`"linear" \| "circular" \| "infinite"`), `indeterminate`, `looping`, `accessibilityLabel` | — |
| `MorphOverlay` / `MorphTrigger` | `MorphOverlay`: `open`, `originX/Y/Width/Height`, `title`, `maxWidth`; `MorphTrigger`: `cornerRadius`, `disabled` | `MorphOverlay`: `onOpenChange`, `onExitComplete`; `MorphTrigger`: `onPress({ x, y, width, height })`, `onLongPress` |
