# Blur & Aurora Surfaces

Hardware backdrop blur, foreground content blur, four-direction multi-slice progressive blur, ordered `ColorBlendToken` blend layers, directional specular edge strokes, and HyperOS 2 / HyperOS 3 dynamic aurora mesh backdrops.

Includes: `BlurSurface`, `BgEffectSurface`, `BlurBlendLayer`, `EdgeStrokeSize`.

## Usage Example

::: code-group

```tsx [TSX]
import { View } from "nsh";
import { BgEffectSurface, BlurSurface, MiuixText } from "nsh-miuix";

export function BlurDemo() {
  return (
    <BgEffectSurface variant="os3" dynamic class="w-full h-[320px] p-[24px] rounded-[20px]">
      <View class="flex-col gap-[16px]">
        <BlurSurface
          mode="texture"
          blurRadius={24}
          saturation={1.25}
          noiseCoefficient={0.02}
          cornerRadius={20}
          edgeStroke
          edgeStrokeSize="medium"
          blendLayers={[
            { color: "rgba(255, 255, 255, 0.56)", mode: "normal" },
            { color: "rgba(255, 255, 255, 0.14)", mode: "screen" },
          ]}
          class="p-[16px]"
        >
          <MiuixText textType="title4">Texture Frosted Glass</MiuixText>
        </BlurSurface>

        <BlurSurface
          mode="progressive"
          direction="top"
          blurRadius={28}
          startFraction={0.0}
          endFraction={1.0}
          curve={1.2}
          cornerRadius={16}
          class="p-[16px]"
        >
          <MiuixText textType="body2">Progressive Top-Down Attenuation</MiuixText>
        </BlurSurface>
      </View>
    </BgEffectSurface>
  );
}
```

```rust [Rust]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn BlurDemo() -> impl IntoElement {
    bg_effect_surface()
        .variant(BgEffectVariant::Os3)
        .dynamic(true)
        .child(
            blur_surface()
                .mode(BlurMode::Texture)
                .blur_radius(24.0)
                .saturation(1.25)
                .corner_radius(20.0)
                .edge_stroke(true)
                .edge_stroke_size(EdgeStrokeSize::Medium)
                .blend_layers(vec![BlurBlendLayer {
                    color: "rgba(255, 255, 255, 0.56)".into(),
                    mode: "normal".into(),
                }])
                .child(miuix_text().text_type(MiuixTextType::Title4).child("Texture Frosted Glass")),
        )
}
```

:::

## API Reference

### `BlurSurface`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `mode` | `"texture" \| "foreground" \| "progressive"` | `"texture"` | Uniform frosted backdrop, foreground blur pass, or multi-slice graduated blur. |
| `direction` | `"top" \| "bottom" \| "left" \| "right"` | `"top"` | Attenuation edge for `mode="progressive"`. |
| `blurRadius` | `number` | `20` | Gaussian blur radius in points (`BlurDefaults.kt`). |
| `brightness` / `contrast` / `saturation` | `number` | `0` / `1` / `1` | Backdrop color adjustments (`brightness: -1..1`, `contrast/saturation: 0..3`). |
| `noiseCoefficient` | `number` (`0..0.1`) | `0` | Subtle frosted grain overlay intensity. |
| `blendLayers` | `BlurBlendLayer[]` | `[]` | Ordered `{ color, mode? }` entries (`"normal"`, `"screen"`, `"overlay"`, `"soft-light"`, `"hard-light"`, `"color-dodge"`, `"color-burn"`, `"luminosity"`, `"plus-darker"`, `"plus-lighter"`). |
| `blendTint` / `alpha` | `string \| null` / `number \| null` | `null` | Fallback tint color or legacy surface tint opacity when `blendLayers` is empty. |
| `backdropImage` | `string \| ImageAsset \| null` | `null` | Direct bitmap source for zero-bleed `Progressive` blur via `D2D1_BORDER_MODE_HARD`. |
| `startFraction` / `endFraction` / `curve` | `number` | `0` / `1` / `1` | Progressive blur start/end range (`0..1`) and attenuation curve exponent (`0.25..3.0`). |
| `cornerRadius` | `number` | `20` | Corner radius in points. |
| `edgeStroke` / `edgeStrokeSize` | `boolean` / `"none" \| "large" \| "medium" \| "small"` | `true` / `"small"` | Directional OS4 specular rim stroke toggle and preset (`EdgeStrokeConfig.kt`). |
| `shadow` | `boolean` | `true` | Soft OS4 floating shadow. |

### `BgEffectSurface`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `variant` | `"os2" \| "os3"` | `"os3"` | HyperOS 2 pastel mesh or HyperOS 3 peach/lavender dynamic aurora (`BgEffectConfig.kt`). |
| `dynamic` | `boolean` | `true` | Animates orbital drift & `3.5s` color stages; auto-suspends via `PageActiveContext` when off-screen. |
| `children` | `JSX.Element` | — | Foreground content rendered over the aurora backdrop. |
