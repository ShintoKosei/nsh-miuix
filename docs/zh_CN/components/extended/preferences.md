# 设置行组件家族

专为分组 `Card`（`16px` 圆角裁剪）打造的整行可交互 Miuix 设置项组件，提供统一的按压高亮反馈与完整无障碍热区。

包含组件：`BasicComponent`、`ArrowPreference`、`SwitchPreference`、`CheckboxPreference`、`RadioButtonPreference`、`SliderPreference`、`TextFieldPreference`。

## 使用示例

::: code-group

```tsx [TSX]
import { signal } from "nsh";
import {
  ArrowPreference,
  BasicComponent,
  Card,
  CheckboxPreference,
  HorizontalDivider,
  Icon,
  RadioButtonPreference,
  SliderPreference,
  SmallTitle,
  SwitchPreference,
} from "nsh-miuix";

export function PreferencesDemo() {
  const wifi = signal(true);
  const autoUpdate = signal(false);
  const density = signal("standard");
  const brightness = signal(72);

  return (
    <>
      <SmallTitle text="连接与显示" />
      <Card>
        <BasicComponent
          title="设备名称"
          summary="HyperOS 工作站"
          startAction={<Icon name="Info" size="md" />}
          onPress={() => {}}
        />
        <HorizontalDivider />
        <ArrowPreference
          title="网络与互联网"
          endText="已连接"
          onPress={() => {}}
        />
        <HorizontalDivider />
        <SwitchPreference
          title="WLAN"
          summary="自动连接受信任网络"
          checked={wifi()}
          onChange={(e) => wifi.set(e.checked)}
        />
        <HorizontalDivider />
        <CheckboxPreference
          title="自动检查更新"
          checked={autoUpdate()}
          onChange={(e) => autoUpdate.set(e.checked)}
        />
        <HorizontalDivider />
        <RadioButtonPreference
          title="标准密度"
          selected={density() === "standard"}
          onSelect={() => density.set("standard")}
        />
        <HorizontalDivider />
        <SliderPreference
          title="屏幕亮度"
          valueText={`${Math.round(brightness())}%`}
          value={brightness()}
          min={0}
          max={100}
          keyPoints={[0, 50, 100]}
          showKeyPoints
          onChange={(e) => brightness.set(e.value)}
        />
      </Card>
    </>
  );
}
```

```rust [Rust]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn PreferencesDemo() -> impl IntoElement {
    let wifi = signal(true);
    let brightness = signal(72.0_f32);

    card()
        .child(arrow_preference().title("网络与互联网").end_text("已连接"))
        .child(horizontal_divider())
        .child(
            switch_preference()
                .title("WLAN")
                .checked(move || wifi.get())
                .on_change(move |v| wifi.set(*v)),
        )
        .child(horizontal_divider())
        .child(
            slider_preference()
                .title("屏幕亮度")
                .value(move || Some(brightness.get()))
                .min(0.0)
                .max(100.0)
                .on_change(move |v| brightness.set(*v)),
        )
}
```

:::

## API 速查表

| 组件 | 关键属性 | 事件 |
| :--- | :--- | :--- |
| `BasicComponent` | `title`、`summary`、`startAction`、`endAction`、`interactive`（默认 `true`）、`disabled`、`accessibilityLabel` | `onPress` |
| `ArrowPreference` | `title`、`summary`、`endText`、`startAction`、`bottom`、`disabled`、`holdDown`、`accessibilityLabel` | `onPress` |
| `SwitchPreference` | `title`、`summary`、`checked`、`startAction`、`disabled`、`accessibilityLabel` | `onChange({ checked })` |
| `CheckboxPreference` | `title`、`summary`、`checked`、`startAction`、`disabled`、`accessibilityLabel` | `onChange({ checked })` |
| `RadioButtonPreference` | `title`、`summary`、`selected`、`startAction`、`disabled`、`accessibilityLabel` | `onSelect` |
| `SliderPreference` | `title`、`summary`、`valueText`、`value`、`defaultValue`、`min`、`max`、`step`、`steps`、`keyPoints`、`showKeyPoints`、`magnetThreshold`、`disabled`、`startAction`、`accessibilityLabel` | `onChange({ value })`、`onChangeEnd({ value })` |
| `TextFieldPreference` | `title`、`summary`、`value`、`defaultValue`、`placeholder`、`disabled`、`maxLength`、`masked`、`startAction`、`endAction`、`insideMargin` | `onChange({ value })`、`onSubmit({ value })` |
