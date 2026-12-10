# 主题与莫奈动态取色

`nsh-miuix` 构建了完整的**三层设计令牌体系**，通过 `ThemeScope` 支持子树级主题覆写、OS4 / OS3 视觉风格切换、松手弹性全局缩放，以及遵循 `compose-miuix-ui/miuix` 设计规范原生实现的 **Monet HCT 莫奈动态取色引擎**。

## `ThemeScope` 属性与事件

在应用根节点（或任意局部预览卡片外层）包裹 `ThemeScope`：

| 属性 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `tokens` | `Record<string, string \| number \| { light: string; dark: string }>` | `{}` | 仅作用于当前子树的 kebab-case Token 覆写映射。 |
| `appearance` | `"light" \| "dark" \| null` | `null` | 强制子树浅色或深色外观（省略时跟随系统/宿主）。 |
| `themeStyle` | `"os4" \| "os3" \| null` | `"os4"` | 视觉世代风格：`"os4"`（HyperOS 4 毛玻璃）或 `"os3"`（经典实色）。 |
| `monetEnabled` | `boolean` | `false` | 开启实时莫奈 HCT 取色，自动派生全部 53 项 Miuix 语义色彩。 |
| `monetKeyColor` | `number`（`0..=7`） | `0` | 莫奈种子色索引（`0=默认` .. `7=青色`）。 |
| `monetPaletteStyle` | `number`（`0..=9`） | `0` | 莫奈调色板风格（`0=TonalSpot` .. `9=Cmf`）。 |
| `monetColorSpec` | `number`（`0..=2`） | `0` | 色彩规范版本（`0=Spec2021`、`1=Spec2025`、`2=Spec2026`）。 |
| `globalScale` | `number`（`0.8..=1.1`） | `1.0` | 全局 UI 密度缩放倍率（变化时平滑弹簧过渡）。 |
| `enableScrollEndHaptic` | `boolean` | `true` | 为子树内 `ScrollArea` 开启边界回弹触感反馈。 |
| `enableGestureScroll` | `boolean` | `false` | 为子树内 `ScrollArea` 开启桌面鼠标拖拽滚动、弹性越界与惯性滑行。 |
| `surface` | `boolean` | `false` | 为当前容器填充 `surface` 画布底色并注入 `on-surface` 前景色。 |
| `onScaleFrame` | `(event: { scale: number }) => void` | — | `globalScale` 动画每帧触发，便于同步逻辑视口断点（`window_px / scale`）。 |

## 莫奈动态取色矩阵

开启 `monetEnabled` 后，`src/theme/monet.rs` 在 CIE `L*` / OKLCH 感知空间实时派生全部 53 项语义 Token 与 OS4 玻璃着色彩：

### 8 种种子色（`monetKeyColor`）

| 索引 | 名称 | 十六进制种子色 |
| :---: | :--- | :--- |
| `0` | 默认（桌面端回退） | `#6750A4` |
| `1` | 蓝色（Blue） | `#3482FF` |
| `2` | 绿色（Green） | `#36D167` |
| `3` | 紫色（Purple） | `#7C4DFF` |
| `4` | 黄色（Yellow） | `#FFB21D` |
| `5` | 橙色（Orange） | `#FF5722` |
| `6` | 粉色（Pink） | `#E91E63` |
| `7` | 青色（Teal） | `#00BCD4` |

### 10 种 `PaletteStyle` 与 `Spec2021 / Spec2025 / Spec2026`

| 索引 | 调色板风格 | 支持规范 |
| :---: | :--- | :--- |
| `0` | `TonalSpot` | `Spec2021` (`0`)、`Spec2025` (`1`) |
| `1` | `Neutral` | `Spec2021` (`0`)、`Spec2025` (`1`) |
| `2` | `Vibrant` | `Spec2021` (`0`)、`Spec2025` (`1`) |
| `3` | `Expressive` | `Spec2021` (`0`)、`Spec2025` (`1`) |
| `4` | `Rainbow` | `Spec2021` (`0`) |
| `5` | `FruitSalad` | `Spec2021` (`0`) |
| `6` | `Monochrome` | `Spec2021` (`0`) |
| `7` | `Fidelity` | `Spec2021` (`0`) |
| `8` | `Content` | `Spec2021` (`0`) |
| `9` | `Cmf` | `Spec2026` (`2`，自动切换) |

## 代码示例

::: code-group

```tsx [TSX]
import { signal } from "nsh";
import { Card, SwitchPreference, ThemeScope } from "nsh-miuix";

export function MonetDemo() {
  const dark = signal(false);
  const monet = signal(true);

  return (
    <ThemeScope
      appearance={dark() ? "dark" : "light"}
      themeStyle="os4"
      monetEnabled={monet()}
      monetKeyColor={1}
      monetPaletteStyle={2}
      monetColorSpec={1}
      globalScale={1.0}
      surface
    >
      <Card>
        <SwitchPreference
          title="莫奈动态取色"
          checked={monet()}
          onChange={(e) => monet.set(e.checked)}
        />
      </Card>
    </ThemeScope>
  );
}
```

```rust [Rust]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn MonetDemo() -> impl IntoElement {
    let monet = signal(true);

    theme_scope()
        .theme_style(ThemeStyle::Os4)
        .monet_enabled(move || monet.get())
        .monet_key_color(1)
        .monet_palette_style(2)
        .monet_color_spec(1)
        .surface(true)
        .child(
            card().child(
                switch_preference()
                    .title("莫奈动态取色")
                    .checked(move || monet.get())
                    .on_change(move |next| monet.set(*next)),
            ),
        )
}
```

:::
