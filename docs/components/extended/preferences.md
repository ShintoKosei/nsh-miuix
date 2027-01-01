# Preference Rows

Full-row interactive Miuix settings components designed to live inside grouped `Card` containers with `16px` radius clipping and unified press feedback.

Includes: `BasicComponent`, `ArrowPreference`, `SwitchPreference`, `CheckboxPreference`, `RadioButtonPreference`, `SliderPreference`, `TextFieldPreference`.

## Usage Example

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
      <SmallTitle text="Connectivity" />
      <Card>
        <BasicComponent
          title="Device Name"
          summary="HyperOS Workstation"
          startAction={<Icon name="Info" size="md" />}
          onPress={() => {}}
        />
        <HorizontalDivider />
        <ArrowPreference
          title="Network & Internet"
          endText="Connected"
          onPress={() => {}}
        />
        <HorizontalDivider />
        <SwitchPreference
          title="Wi-Fi"
          summary="Auto-join trusted networks"
          checked={wifi()}
          onChange={(e) => wifi.set(e.checked)}
        />
        <HorizontalDivider />
        <CheckboxPreference
          title="Automatic Updates"
          checked={autoUpdate()}
          onChange={(e) => autoUpdate.set(e.checked)}
        />
        <HorizontalDivider />
        <RadioButtonPreference
          title="Standard Density"
          selected={density() === "standard"}
          onSelect={() => density.set("standard")}
        />
        <HorizontalDivider />
        <SliderPreference
          title="Display Brightness"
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
        .child(arrow_preference().title("Network & Internet").end_text("Connected"))
        .child(horizontal_divider())
        .child(
            switch_preference()
                .title("Wi-Fi")
                .checked(move || wifi.get())
                .on_change(move |v| wifi.set(*v)),
        )
        .child(horizontal_divider())
        .child(
            slider_preference()
                .title("Display Brightness")
                .value(move || Some(brightness.get()))
                .min(0.0)
                .max(100.0)
                .on_change(move |v| brightness.set(*v)),
        )
}
```

:::

## API Reference

| Component | Key Props | Events |
| :--- | :--- | :--- |
| `BasicComponent` | `title`, `summary`, `startAction`, `endAction`, `interactive` (`true`), `disabled`, `accessibilityLabel` | `onPress` |
| `ArrowPreference` | `title`, `summary`, `endText`, `startAction`, `bottom`, `disabled`, `holdDown`, `accessibilityLabel` | `onPress` |
| `SwitchPreference` | `title`, `summary`, `checked`, `startAction`, `disabled`, `accessibilityLabel` | `onChange({ checked })` |
| `CheckboxPreference` | `title`, `summary`, `checked`, `startAction`, `disabled`, `accessibilityLabel` | `onChange({ checked })` |
| `RadioButtonPreference` | `title`, `summary`, `selected`, `startAction`, `disabled`, `accessibilityLabel` | `onSelect` |
| `SliderPreference` | `title`, `summary`, `valueText`, `value`, `defaultValue`, `min`, `max`, `step`, `steps`, `keyPoints`, `showKeyPoints`, `magnetThreshold`, `disabled`, `startAction`, `accessibilityLabel` | `onChange({ value })`, `onChangeEnd({ value })` |
| `TextFieldPreference` | `title`, `summary`, `value`, `defaultValue`, `placeholder`, `disabled`, `maxLength`, `masked`, `startAction`, `endAction`, `insideMargin` | `onChange({ value })`, `onSubmit({ value })` |
