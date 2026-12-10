# Theme & Monet System

`nsh-miuix` implements a reactive **three-tier design token architecture** with subtree overrides via `ThemeScope`, dual OS4/OS3 visual styles, spring-animated UI density scaling, and a full **Monet HCT dynamic color engine** aligned with the `compose-miuix-ui/miuix` specification.

## `ThemeScope` Props & Events

Wrap your root application—or any nested preview card—in `ThemeScope`:

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `tokens` | `Record<string, string \| number \| { light: string; dark: string }>` | `{}` | Kebab-case token overrides scoped to this subtree. |
| `appearance` | `"light" \| "dark" \| null` | `null` | Forces light or dark mode inside this subtree (follows OS/host when omitted). |
| `themeStyle` | `"os4" \| "os3" \| null` | `"os4"` | Selects HyperOS 4 frosted glass surfaces (`"os4"`) or classic solid surfaces (`"os3"`). |
| `monetEnabled` | `boolean` | `false` | Enables real-time Monet HCT derivation over all 53 semantic Miuix color tokens. |
| `monetKeyColor` | `number` (`0..=7`) | `0` | Key seed index (`0=Default` .. `7=Teal`). |
| `monetPaletteStyle` | `number` (`0..=9`) | `0` | Monet palette style (`0=TonalSpot` .. `9=Cmf`). |
| `monetColorSpec` | `number` (`0..=2`) | `0` | Color specification (`0=Spec2021`, `1=Spec2025`, `2=Spec2026`). |
| `globalScale` | `number` (`0.8..=1.1`) | `1.0` | Spring-animated global UI density scale factor. |
| `enableScrollEndHaptic` | `boolean` | `true` | Enables boundary haptic feedback on descendant `ScrollArea` instances. |
| `enableGestureScroll` | `boolean` | `false` | Enables desktop pointer drag-to-scroll with elastic overscroll & fling on descendant `ScrollArea`s. |
| `surface` | `boolean` | `false` | Paints the scope container with `surface` background and `on-surface` foreground. |
| `onScaleFrame` | `(event: { scale: number }) => void` | — | Fires on each animated frame when `globalScale` transitions so layouts can sync logical breakpoints. |

## Monet Dynamic Color Matrix

When `monetEnabled` is `true`, `src/theme/monet.rs` computes all 53 semantic tokens + OS4 glass tints in CIE `L*` / HCT-equivalent OKLCH space:

### 8 Key Color Seeds (`monetKeyColor`)

| Index | Name | Hex Seed |
| :---: | :--- | :--- |
| `0` | Default (Desktop fallback) | `#6750A4` |
| `1` | Blue | `#3482FF` |
| `2` | Green | `#36D167` |
| `3` | Purple | `#7C4DFF` |
| `4` | Yellow | `#FFB21D` |
| `5` | Orange | `#FF5722` |
| `6` | Pink | `#E91E63` |
| `7` | Teal | `#00BCD4` |

### 10 Palette Styles (`monetPaletteStyle`) & Color Specs (`monetColorSpec`)

| Index | Style | Supported Specs |
| :---: | :--- | :--- |
| `0` | `TonalSpot` | `Spec2021` (`0`), `Spec2025` (`1`) |
| `1` | `Neutral` | `Spec2021` (`0`), `Spec2025` (`1`) |
| `2` | `Vibrant` | `Spec2021` (`0`), `Spec2025` (`1`) |
| `3` | `Expressive` | `Spec2021` (`0`), `Spec2025` (`1`) |
| `4` | `Rainbow` | `Spec2021` (`0`) |
| `5` | `FruitSalad` | `Spec2021` (`0`) |
| `6` | `Monochrome` | `Spec2021` (`0`) |
| `7` | `Fidelity` | `Spec2021` (`0`) |
| `8` | `Content` | `Spec2021` (`0`) |
| `9` | `Cmf` | `Spec2026` (`2`, auto-selected) |

## Usage Example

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
          title="Monet Dynamic Palette"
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
                    .title("Monet Dynamic Palette")
                    .checked(move || monet.get())
                    .on_change(move |next| monet.set(*next)),
            ),
        )
}
```

:::
