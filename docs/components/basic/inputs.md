# Inputs & Selection

HyperOS switches, circular checkboxes, radio groups, thick-capsule sliders, drum wheel pickers, floating-label text fields, capsule search bars, and multi-colorspace color pickers.

Includes: `Switch`, `Checkbox`, `RadioGroup`, `Radio`, `Slider`, `VerticalSlider`, `RangeSlider`, `NumberPicker`, `TextField`, `SearchBar`, `ColorPicker`, `ColorPalette`.

## Usage Example

::: code-group

```tsx [TSX]
import { signal, View } from "nsh";
import {
  Checkbox,
  ColorPalette,
  ColorPicker,
  NumberPicker,
  Radio,
  RadioGroup,
  RangeSlider,
  SearchBar,
  Slider,
  Switch,
  TextField,
} from "nsh-miuix";

export function InputsDemo() {
  const enabled = signal(true);
  const checked = signal(false);
  const mode = signal("balanced");
  const level = signal(60);
  const range = signal({ start: 20, end: 80 });
  const count = signal(5);
  const name = signal("");
  const query = signal("");
  const hex = signal("#3482ff");

  return (
    <View class="flex-col gap-[12px]">
      <Switch checked={enabled()} onChange={(e) => enabled.set(e.checked)}>Wi-Fi</Switch>
      <Checkbox checked={checked()} onChange={(e) => checked.set(e.checked)}>Accept Terms</Checkbox>
      <RadioGroup value={mode()} onChange={(e) => mode.set(e.value)}>
        <Radio value="balanced">Balanced</Radio>
        <Radio value="performance">Performance</Radio>
      </RadioGroup>
      <Slider
        value={level()}
        min={0}
        max={100}
        keyPoints={[0, 25, 50, 75, 100]}
        showKeyPoints
        onChange={(e) => level.set(e.value)}
      />
      <RangeSlider
        start={range().start}
        end={range().end}
        onChange={(e) => range.set(e)}
      />
      <NumberPicker value={count()} min={0} max={20} suffix="px" onChange={(e) => count.set(e.value)} />
      <TextField
        value={name()}
        label="Display Name"
        maxLength={32}
        clearable
        onChange={(e) => name.set(e.value)}
      />
      <SearchBar value={query()} placeholder="Search settings" onChange={(e) => query.set(e.value)} />
      <ColorPicker value={hex()} colorSpace="oklch" showHex showAlpha onChange={(e) => hex.set(e.value)} />
      <ColorPalette value={hex()} showHex showAlpha onChange={(e) => hex.set(e.value)} />
    </View>
  );
}
```

```rust [Rust]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn InputsDemo() -> impl IntoElement {
    let enabled = signal(true);
    let level = signal(60.0_f32);
    let name = signal(SharedString::new_static(""));

    view()
        .flex_col()
        .gap(px(12.0))
        .child(
            switch()
                .checked(move || enabled.get())
                .on_change(move |v| enabled.set(*v))
                .child("Wi-Fi"),
        )
        .child(
            slider()
                .value(move || Some(level.get()))
                .min(0.0)
                .max(100.0)
                .show_key_points(true)
                .on_change(move |v| level.set(*v)),
        )
        .child(
            text_field()
                .label("Display Name")
                .value(move || Some(name.get()))
                .on_change(move |v: &SharedString| name.set(v.clone())),
        )
}
```

:::

## API Reference

| Component | Key Props | Events |
| :--- | :--- | :--- |
| `Switch` | `checked`, `disabled`, `accessibilityLabel`, `children` | `onChange({ checked })` |
| `Checkbox` | `checked`, `indeterminate`, `disabled`, `accessibilityLabel`, `children` | `onChange({ checked })` |
| `RadioGroup` / `Radio` | `RadioGroup`: `value`, `disabled`, `accessibilityLabel`; `Radio`: `value`, `disabled` | `onChange({ value })` |
| `Slider` / `VerticalSlider` | `value`, `defaultValue`, `min`, `max`, `step`, `steps`, `showKeyPoints`, `keyPoints`, `snapOnly`, `magnetThreshold`, `disabled` (`VerticalSlider` adds `height`) | `onChange({ value })`, `onChangeEnd({ value })` |
| `RangeSlider` | `start`, `end`, `defaultStart`, `defaultEnd`, `min`, `max`, `step`, `steps`, `showKeyPoints`, `keyPoints`, `snapOnly`, `magnetThreshold`, `disabled` | `onChange({ start, end })`, `onChangeEnd({ start, end })` |
| `NumberPicker` | `value`, `defaultValue`, `min`, `max`, `step`, `wrapAround`, `padZero`, `suffix`, `disabled` | `onChange({ value })` |
| `TextField` | `value`, `defaultValue`, `label`, `useLabelAsPlaceholder`, `placeholder`, `leadingText`, `trailingText`, `maxLength`, `clearable`, `error`, `size`, `disabled`, `masked` | `onChange({ value })`, `onSubmit({ value })` |
| `SearchBar` | `value`, `defaultValue`, `expanded`, `defaultExpanded`, `placeholder`, `cancelText`, `disabled`, `children` | `onChange({ value })`, `onExpandedChange({ expanded })`, `onSearch({ value })` |
| `ColorPicker` | `value`, `defaultValue`, `colorSpace` (`"hsv" \| "okhsv" \| "oklab" \| "oklch"`), `showRgba`, `showPreview`, `showAlpha`, `showHex`, `disabled` | `onChange({ value })`, `onChangeEnd({ value })` |
| `ColorPalette` | `value`, `defaultValue`, `rows` (`7`), `hueColumns` (`12`), `includeGrayColumn`, `grayColumnStart`, `showPreview`, `showAlpha`, `showHex`, `showRgba`, `disabled` | `onChange({ value })` |
