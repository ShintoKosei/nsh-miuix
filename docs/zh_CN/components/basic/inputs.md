# 输入与选择控件

HyperOS 胶囊开关、圆形复选框、单选组、厚胶囊滑块与区间滑块、物理滚轮数值选择器、浮动标签输入框、胶囊搜索框及多色彩空间拾色器。

包含组件：`Switch`、`Checkbox`、`RadioGroup`、`Radio`、`Slider`、`VerticalSlider`、`RangeSlider`、`NumberPicker`、`TextField`、`SearchBar`、`ColorPicker`、`ColorPalette`。

## 使用示例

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
      <Switch checked={enabled()} onChange={(e) => enabled.set(e.checked)}>WLAN</Switch>
      <Checkbox checked={checked()} onChange={(e) => checked.set(e.checked)}>同意服务条款</Checkbox>
      <RadioGroup value={mode()} onChange={(e) => mode.set(e.value)}>
        <Radio value="balanced">均衡模式</Radio>
        <Radio value="performance">性能模式</Radio>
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
        label="显示名称"
        maxLength={32}
        clearable
        onChange={(e) => name.set(e.value)}
      />
      <SearchBar value={query()} placeholder="搜索设置项" onChange={(e) => query.set(e.value)} />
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
                .child("WLAN"),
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
                .label("显示名称")
                .value(move || Some(name.get()))
                .on_change(move |v: &SharedString| name.set(v.clone())),
        )
}
```

:::

## API 速查表

| 组件 | 关键属性 | 事件 |
| :--- | :--- | :--- |
| `Switch` | `checked`、`disabled`、`accessibilityLabel`、`children` | `onChange({ checked })` |
| `Checkbox` | `checked`、`indeterminate`、`disabled`、`accessibilityLabel`、`children` | `onChange({ checked })` |
| `RadioGroup` / `Radio` | `RadioGroup`: `value`、`disabled`、`accessibilityLabel`；`Radio`: `value`、`disabled` | `onChange({ value })` |
| `Slider` / `VerticalSlider` | `value`、`defaultValue`、`min`、`max`、`step`、`steps`、`showKeyPoints`、`keyPoints`、`snapOnly`、`magnetThreshold`、`disabled`（`VerticalSlider` 额外支持 `height`） | `onChange({ value })`、`onChangeEnd({ value })` |
| `RangeSlider` | `start`、`end`、`defaultStart`、`defaultEnd`、`min`、`max`、`step`、`steps`、`showKeyPoints`、`keyPoints`、`snapOnly`、`magnetThreshold`、`disabled` | `onChange({ start, end })`、`onChangeEnd({ start, end })` |
| `NumberPicker` | `value`、`defaultValue`、`min`、`max`、`step`、`wrapAround`、`padZero`、`suffix`、`disabled` | `onChange({ value })` |
| `TextField` | `value`、`defaultValue`、`label`、`useLabelAsPlaceholder`、`placeholder`、`leadingText`、`trailingText`、`maxLength`、`clearable`、`error`、`size`、`disabled`、`masked` | `onChange({ value })`、`onSubmit({ value })` |
| `SearchBar` | `value`、`defaultValue`、`expanded`、`defaultExpanded`、`placeholder`、`cancelText`、`disabled`、`children` | `onChange({ value })`、`onExpandedChange({ expanded })`、`onSearch({ value })` |
| `ColorPicker` | `value`、`defaultValue`、`colorSpace`（`"hsv" \| "okhsv" \| "oklab" \| "oklch"`）、`showRgba`、`showPreview`、`showAlpha`、`showHex`、`disabled` | `onChange({ value })`、`onChangeEnd({ value })` |
| `ColorPalette` | `value`、`defaultValue`、`rows`（`7`）、`hueColumns`（`12`）、`includeGrayColumn`、`grayColumnStart`、`showPreview`、`showAlpha`、`showHex`、`showRgba`、`disabled` | `onChange({ value })` |
