# 反馈与模态浮层

支持物理弹簧入退场的居中对话框、底部抽屉、顶部/底部 Snackbar、多条堆叠 Toaster、普通与富文本提示气泡、GPU 进度指示器，以及从触发锚点形变展开的毛玻璃预览浮层。

包含组件：`Dialog`、`BottomSheet`、`Snackbar`、`Toaster`、`Tooltip`、`RichTooltip`、`ProgressIndicator`、`MorphOverlay`、`MorphTrigger`。

## 使用示例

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
        <Button variant="primary" onPress={() => dialogOpen.set(true)}>打开对话框</Button>
        <Button onPress={() => sheetOpen.set(true)}>打开底部抽屉</Button>
        <Button onPress={() => snackOpen.set(true)}>弹出提示条</Button>
        <Tooltip placement="bottom">
          <IconButton icon="Info" />
        </Tooltip>
        <RichTooltip
          trigger={<IconButton icon="Help" />}
          title="使用提示"
          text="悬停或点击即可查看详细说明。"
          actionLabel="知道了"
        />
      </View>

      <ProgressIndicator variant="linear" value={65} />
      <ProgressIndicator variant="infinite" />

      <MorphTrigger
        onPress={(b) => morph.set({ open: true, x: b.x, y: b.y, w: b.width, h: b.height })}
      >
        点击触发锚点形变预览
      </MorphTrigger>

      <Dialog
        open={dialogOpen()}
        title="确认操作"
        summary="此更改将立即同步生效。"
        cancelText="取消"
        confirmText="确认"
        centerInContent
        onOpenChange={(e) => dialogOpen.set(e.open)}
        onConfirm={() => dialogOpen.set(false)}
      />

      <BottomSheet
        open={sheetOpen()}
        title="更多选项"
        showHandle
        showConfirm
        centerInContent
        onOpenChange={(e) => sheetOpen.set(e.open)}
        onConfirm={() => sheetOpen.set(false)}
      >
        <View class="py-[12px]">底部抽屉内容区域</View>
      </BottomSheet>

      <Snackbar
        open={snackOpen()}
        message="保存成功"
        variant="success"
        actionLabel="撤销"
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
        title="预览详情"
        onOpenChange={(e) => morph.update((m) => ({ ...m, open: e.open }))}
      >
        <View class="p-[16px]">展开态毛玻璃预览卡片</View>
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
                .child("打开对话框"),
        )
        .child(progress_indicator().variant(ProgressVariant::Linear).value(65.0))
        .child(
            dialog()
                .open(move || open.get())
                .title("确认操作")
                .summary("此更改将立即同步生效。")
                .cancel_text("取消")
                .confirm_text("确认")
                .center_in_content(true)
                .on_open_change(move |v| open.set(*v))
                .on_confirm(move || open.set(false)),
        )
}
```

:::

## API 速查表

| 组件 | 关键属性 | 事件 |
| :--- | :--- | :--- |
| `Dialog` | `open`、`title`、`summary`、`cancelText`、`confirmText`、`destructive`、`secondaryConfirm`、`fullBleedBody`、`closeOnEscape`、`closeOnBackdropPress`、`maxWidth`、`centerInContent`、`largeScreen` | `onOpenChange({ open })`、`onCancel`、`onConfirm` |
| `BottomSheet` | `open`、`defaultOpen`、`title`、`showHandle`、`showConfirm`、`closeOnEscape`、`closeOnBackdropPress`、`centerInContent` | `onOpenChange({ open, reason })`、`onConfirm` |
| `Snackbar` | `open`、`message`、`variant`（`"default" \| "success" \| "error"`）、`position`（`"bottom" \| "top"`）、`actionLabel`、`dismissible`、`durationMs`（默认 `4000`，`0` 表示常驻） | `onAction`、`onDismiss` |
| `Toaster` | `items`（`ToastItem[]`: `{ id, message, variant?, actionLabel?, dismissible? }`）、`maxVisible`、`position` | `onAction({ id })`、`onDismiss({ id })` |
| `Tooltip` | `placement`、`align`、`delay`、`open`、`defaultOpen`、`disabled` | `onOpenChange`、`onOpen`、`onClose` |
| `RichTooltip` | `trigger`、`title`、`text`、`actionLabel`、`placement`、`align`、`open`、`defaultOpen` | `onOpenChange`、`onAction` |
| `ProgressIndicator` | `value`（`0..100`）、`variant`（`"linear" \| "circular" \| "infinite"`）、`indeterminate`、`looping`、`accessibilityLabel` | — |
| `MorphOverlay` / `MorphTrigger` | `MorphOverlay`: `open`、`originX/Y/Width/Height`、`title`、`maxWidth`；`MorphTrigger`: `cornerRadius`、`disabled` | `MorphOverlay`: `onOpenChange`、`onExitComplete`；`MorphTrigger`: `onPress({ x, y, width, height })`、`onLongPress` |
