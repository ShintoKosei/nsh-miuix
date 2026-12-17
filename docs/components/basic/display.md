# Containers & Display

Page surfaces, grouped cards with native `Sink` / `Tilt` press feedback, animated collapsibles, smooth scroll views with `ScrollSync`, typography presets, badges, dividers, variable icons, and animated checkmarks.

Includes: `Surface`, `Card`, `Collapsible`, `ScrollArea`, `ScrollSync`, `MiuixText`, `SmallTitle`, `Badge`, `HorizontalDivider`, `VerticalDivider`, `Icon`, `AnimatedCheckmark`.

## Usage Example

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
          <SmallTitle text="Overview" />
          <Card padded pressFeedback="sink" onPress={() => expanded.update((v) => !v)}>
            <View class="flex-row items-center justify-between">
              <View class="flex-row items-center gap-[8px]">
                <Icon name="HomeScreen" size="md" weight="medium" />
                <MiuixText textType="title4">System Status</MiuixText>
              </View>
              <Badge variant="primary" text="Active" />
            </View>
            <HorizontalDivider inset={0} />
            <Collapsible open={expanded()}>
              <View class="flex-row items-center gap-[8px] pt-[8px]">
                <AnimatedCheckmark checked={expanded()} size={20} />
                <MiuixText textType="body2" tone="muted">
                  All services operational.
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
                .child(small_title().text("Overview"))
                .child(
                    card()
                        .padded(true)
                        .press_feedback(CardPressFeedback::Sink)
                        .on_press(move || expanded.set(!expanded.get()))
                        .child(miuix_text().text_type(MiuixTextType::Title4).child("System Status"))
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

## API Reference

| Component | Key Props | Events |
| :--- | :--- | :--- |
| `Surface` | `sharedElement`, `sharedBounds`, `children` (paints `surface` canvas & provides `on-surface` foreground) | — |
| `Card` | `variant` (`"default" \| "primary" \| "secondary" \| "glass"`), `shape` (`"default" \| "circle" \| "star"`), `padded`, `pressable`, `pressFeedback` (`"none" \| "sink" \| "tilt"`), `showIndication`, `holdDown`, `sharedElement`, `sharedBounds` | `onPress`, `onLongPress` |
| `Collapsible` | `open`, `children` (kept mounted via `Presence` during spring collapse) | — |
| `ScrollArea` | `orientation` (`"vertical" \| "horizontal" \| "both"`), `mode` (`"scrolling" \| "hover" \| "always"`), `resetKey`, `topInset`, `bottomInset`, `pullToRefresh`, `refreshing`, `overscroll`, `scrollEndHaptic`, `fadingEdgeLength`, `fadingEdgeStart`, `fadingEdgeEnd` | `onScroll({ offsetX, offsetY })`, `onRefresh` |
| `ScrollSync` | `children` (connects sibling `TopAppBar` + `ScrollArea` inside Rust) | — |
| `MiuixText` | `textType` (14 presets: `"main"`, `"paragraph"`, `"body1"`, `"body2"`, `"button"`, `"footnote1"`, `"footnote2"`, `"headline1"`, `"headline2"`, `"subtitle"`, `"title1"`..`"title4"`), `tone` (`"primary" \| "secondary" \| "muted"`), `weight` (`"normal" \| "medium" \| "semibold" \| "bold"`) | — |
| `SmallTitle` | `text` | — |
| `Badge` | `variant` (`"default" \| "primary" \| "secondary" \| "destructive"`), `dot`, `text`, `children` | — |
| `HorizontalDivider` / `VerticalDivider` | `inset` (`16` default for horizontal, `0` for vertical) | — |
| `Icon` | `name`, `size`, `pixelSize`, `weight` (`"light" \| "normal" \| "regular" \| "medium" \| "semibold" \| "bold"`), `wght` (`150..700`), `spin`, `sharedElement` | — |
| `AnimatedCheckmark` | `checked`, `indeterminate`, `size` (`20`), `strokeWidth` | — |
