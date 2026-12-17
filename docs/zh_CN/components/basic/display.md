# 容器、排版与展示

页面画布、支持原生 `Sink` / `Tilt` 按压反馈的圆角分组卡片、弹簧折叠面板、带 `ScrollSync` 的平滑滚动容器、14 档排版预设、徽标、分割线、可变字重图标与动画对勾。

包含组件：`Surface`、`Card`、`Collapsible`、`ScrollArea`、`ScrollSync`、`MiuixText`、`SmallTitle`、`Badge`、`HorizontalDivider`、`VerticalDivider`、`Icon`、`AnimatedCheckmark`。

## 使用示例

::: code-group

```tsx [TSX]
import { signal, View } from "nsh";
import {
  AnimatedCheckmark,
  Badge,
  Card,
  Collapsible,
  HorizontalDivider,
  Icon,
  MiuixText,
  ScrollArea,
  SmallTitle,
  Surface,
} from "nsh-miuix";

export function DisplayDemo() {
  const expanded = signal(true);

  return (
    <Surface class="flex-1">
      <ScrollArea mode="hover" overscroll>
        <View class="px-[12px] py-[12px] flex-col gap-[12px]">
          <SmallTitle text="概览" />
          <Card padded pressFeedback="sink" onPress={() => expanded.update((v) => !v)}>
            <View class="flex-row items-center justify-between">
              <View class="flex-row items-center gap-[8px]">
                <Icon name="HomeScreen" size="md" weight="medium" />
                <MiuixText textType="title4">系统状态</MiuixText>
              </View>
              <Badge variant="primary" text="运行中" />
            </View>
            <HorizontalDivider inset={0} />
            <Collapsible open={expanded()}>
              <View class="flex-row items-center gap-[8px] pt-[8px]">
                <AnimatedCheckmark checked={expanded()} size={20} />
                <MiuixText textType="body2" tone="muted">
                  全部后台服务运行正常。
                </MiuixText>
              </View>
            </Collapsible>
          </Card>
        </View>
      </ScrollArea>
    </Surface>
  );
}
```

```rust [Rust]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn DisplayDemo() -> impl IntoElement {
    let expanded = signal(true);

    surface().child(
        scroll_area().overscroll(true).child(
            view()
                .px(px(12.0))
                .gap(px(12.0))
                .flex_col()
                .child(small_title().text("概览"))
                .child(
                    card()
                        .padded(true)
                        .press_feedback(CardPressFeedback::Sink)
                        .on_press(move || expanded.set(!expanded.get()))
                        .child(miuix_text().text_type(MiuixTextType::Title4).child("系统状态"))
                        .child(horizontal_divider().inset(0.0))
                        .child(
                            collapsible()
                                .open(move || expanded.get())
                                .child(animated_checkmark().checked(move || expanded.get())),
                        ),
                ),
        ),
    )
}
```

:::

## API 速查表

| 组件 | 关键属性 | 事件 |
| :--- | :--- | :--- |
| `Surface` | `sharedElement`、`sharedBounds`、`children`（自动填充 `surface` 画布色并向下传递 `on-surface` 前景色） | — |
| `Card` | `variant`（`"default" \| "primary" \| "secondary" \| "glass"`）、`shape`（`"default" \| "circle" \| "star"`）、`padded`、`pressable`、`pressFeedback`（`"none" \| "sink" \| "tilt"`）、`showIndication`、`holdDown`、`sharedElement`、`sharedBounds` | `onPress`、`onLongPress` |
| `Collapsible` | `open`、`children`（通过 `Presence` 在收起动画结束前保持挂载） | — |
| `ScrollArea` | `orientation`（`"vertical" \| "horizontal" \| "both"`）、`mode`（`"scrolling" \| "hover" \| "always"`）、`resetKey`、`topInset`、`bottomInset`、`pullToRefresh`、`refreshing`、`overscroll`、`scrollEndHaptic`、`fadingEdgeLength`、`fadingEdgeStart`、`fadingEdgeEnd` | `onScroll({ offsetX, offsetY })`、`onRefresh` |
| `ScrollSync` | `children`（在 Rust UI 线程直连同级 `TopAppBar` 与 `ScrollArea`） | — |
| `MiuixText` | `textType`（14 档预设：`"main"`、`"paragraph"`、`"body1"`、`"body2"`、`"button"`、`"footnote1"`、`"footnote2"`、`"headline1"`、`"headline2"`、`"subtitle"`、`"title1"`..`"title4"`）、`tone`（`"primary" \| "secondary" \| "muted"`）、`weight`（`"normal" \| "medium" \| "semibold" \| "bold"`） | — |
| `SmallTitle` | `text` | — |
| `Badge` | `variant`（`"default" \| "primary" \| "secondary" \| "destructive"`）、`dot`、`text`、`children` | — |
| `HorizontalDivider` / `VerticalDivider` | `inset`（水平默认 `16`，垂直默认 `0`） | — |
| `Icon` | `name`、`size`、`pixelSize`、`weight`（`"light" \| "normal" \| "regular" \| "medium" \| "semibold" \| "bold"`）、`wght`（`150..700`）、`spin`、`sharedElement` | — |
| `AnimatedCheckmark` | `checked`、`indeterminate`、`size`（`20`）、`strokeWidth` | — |
