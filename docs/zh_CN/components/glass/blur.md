# 光学模糊与流光背景

硬件级背景模糊（`texture`）、前景模糊（`foreground`）、四向多切片渐进模糊（`progressive`）、多图层色彩混合（`BlurBlendLayer`）、斜向高光内描边（`EdgeStrokeSize`）以及 HyperOS 2 / HyperOS 3 动态流光网格背景（`BgEffectSurface`）。

包含组件：`BlurSurface`、`BgEffectSurface`、`BlurBlendLayer`、`EdgeStrokeSize`。

## 使用示例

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
          <MiuixText textType="title4">Texture 质感毛玻璃</MiuixText>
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
          <MiuixText textType="body2">顶部向下平滑衰减渐进模糊</MiuixText>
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
                .child(miuix_text().text_type(MiuixTextType::Title4).child("Texture 质感毛玻璃")),
        )
}
```

:::

## API 速查表

### `BlurSurface`

| 属性 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `mode` | `"texture" \| "foreground" \| "progressive"` | `"texture"` | 均匀背景毛玻璃、前景内容模糊或四向渐进模糊。 |
| `direction` | `"top" \| "bottom" \| "left" \| "right"` | `"top"` | `mode="progressive"` 下的渐进模糊衰减方向。 |
| `blurRadius` | `number` | `20` | 高斯模糊半径（点，对齐 `BlurDefaults.kt`）。 |
| `brightness` / `contrast` / `saturation` | `number` | `0` / `1` / `1` | 背景亮度（`-1..1`）、对比度与饱和度（`0..3`）微调。 |
| `noiseCoefficient` | `number`（`0..0.1`） | `0` | 细腻磨砂噪点纹理系数。 |
| `blendLayers` | `BlurBlendLayer[]` | `[]` | 有序色彩混合层 `{ color, mode? }`（支持 `"normal"`、`"screen"`、`"overlay"`、`"soft-light"`、`"hard-light"`、`"color-dodge"`、`"color-burn"`、`"luminosity"`、`"plus-darker"`、`"plus-lighter"`）。 |
| `blendTint` / `alpha` | `string \| null` / `number \| null` | `null` | `blendLayers` 为空时的兜底着色彩或透明度。 |
| `backdropImage` | `string \| ImageAsset \| null` | `null` | 直接绑定背景位图，启用零溢边 `D2D1_BORDER_MODE_HARD` 渐进模糊。 |
| `startFraction` / `endFraction` / `curve` | `number` | `0` / `1` / `1` | 渐进模糊起止比例（`0..1`）与衰减指数曲线（`0.25..3.0`）。 |
| `cornerRadius` | `number` | `20` | 容器圆角半径（点）。 |
| `edgeStroke` / `edgeStrokeSize` | `boolean` / `"none" \| "large" \| "medium" \| "small"` | `true` / `"small"` | OS4 斜向高光内描边开关与尺寸预设（`EdgeStrokeConfig.kt`）。 |
| `shadow` | `boolean` | `true` | OS4 柔和悬浮投影。 |

### `BgEffectSurface`

| 属性 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `variant` | `"os2" \| "os3"` | `"os3"` | HyperOS 2 柔彩网格或 HyperOS 3 桃粉/薰衣草动态流光（`BgEffectConfig.kt`）。 |
| `dynamic` | `boolean` | `true` | 开启轨道漂移与 `3.5s` 色彩周期动画；页面切后台后通过 `PageActiveContext` 自动挂起零耗电。 |
| `children` | `JSX.Element` | — | 渲染在流光背景上方的前景内容。 |
