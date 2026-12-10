# Icons & Typography

`nsh-miuix` bundles both the complete **580-glyph `miuix-icons-symbol` variable vector library** and **4 full Simplified Chinese + Latin weights of Xiaomi `MiSans`** directly inside the native module—delivering identical rendering on Windows, Linux, macOS, iOS, Android, and Web with zero system-font fallback drift.

## 580 Official Variable Symbols (`Icon` & `Icons`)

All 580 PascalCase symbol outlines from `compose-miuix-ui/miuix` (`miuix-icons-symbol`) are compressed as Base91 TrueType contours in `src/foundation/symbol_data.rs` and decoded natively onto an NSH `CanvasView` with per-`(glyph, wght)` drawing cache.

- **Continuous variable weight (`wght`)**: `150.0` to `700.0` (integer-quantized so every `step=1` drag tick is crisp).
- **Named `IconWeight` presets**:

| Preset | `wght` Value | Role |
| :--- | :---: | :--- |
| `"light"` | `250` | Hairline decorative symbols |
| `"normal"` | `305` | Subtle list icons |
| `"regular"` | `330` | Default Miuix UI weight |
| `"medium"` | `430` | Active navigation & toolbar icons |
| `"semibold"` | `500` | Emphasized indicators |
| `"bold"` | `700` | Official checkmarks & active badges |

### Querying the Registry (`Icons`)

`Icons` is exported directly to TSX and Rust as a single source of truth:

::: code-group

```tsx [TSX]
import { Icon, Icons } from "nsh-miuix";

const allNames: string[] = Icons.names();       // 580 sorted PascalCase names
const category: string = Icons.category("Tune"); // "Core" | "Content" | "Layout"

export function IconDemo() {
  return (
    <>
      <Icon name="HomeScreen" size="md" weight="medium" />
      <Icon name="Tune" pixelSize={28} wght={430} />
      <Icon name="Refresh" size="sm" spin />
    </>
  );
}
```

```rust [Rust]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn IconDemo() -> impl IntoElement {
    let names = Icons::names();
    let _count = names.len(); // 580

    view()
        .flex_row()
        .gap(px(12.0))
        .child(icon().name("HomeScreen").size(Size::Md).weight(IconWeight::Medium))
        .child(icon().name("Tune").pixel_size(28.0).wght(430.0))
        .child(icon().name("Refresh").size(Size::Sm).spin(true))
}
```

:::

## Bundled 4-Weight Full Chinese `MiSans`

`src/lib.rs` registers `r.assets(assets!())` embedding four complete Simplified Chinese + Latin `MiSans` WOFF2 font faces:

- `MiSans-Regular.woff2` (`400`)
- `MiSans-Medium.woff2` (`500`)
- `MiSans-Demibold.woff2` (`600`)
- `MiSans-Bold.woff2` (`700`)

All components—including native `<Input>` controls (`TextField`, `SearchBar`, `ColorPicker`, `ColorPalette`)—resolve `"MiSans"` directly with zero system-font substitution.

## 14 `MiuixText` Typography Presets

`MiuixText` maps 1:1 to `compose-miuix-ui/miuix` `TextStyles.kt`:

| `textType` | Default Size | Typical Role |
| :--- | :---: | :--- |
| `"title1"` | `32px` | Expanded large `TopAppBar` title |
| `"title2"` | `24px` | Dialog / modal hero heading |
| `"title3"` | `20px` | Pinned compact `TopAppBar` title |
| `"title4"` | `18px` | Card / sub-section heading |
| `"main"` | `17px` | Standard primary content (default) |
| `"button"` | `17px` | Button & primary action label |
| `"headline1"` | `17px` | List headline |
| `"paragraph"` | `16px` | Multi-line body copy |
| `"body1"` | `16px` | Preference row title |
| `"headline2"` | `16px` | Secondary headline |
| `"body2"` | `14px` | Preference summary & secondary copy |
| `"subtitle"` | `14px` (bold) | Section `SmallTitle` & group subtitle |
| `"footnote1"` | `13px` | Captions & helper notes |
| `"footnote2"` | `11px` | Badges, compact labels & timestamps |
