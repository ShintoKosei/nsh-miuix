# Getting Started

`nsh-miuix` brings the Xiaomi HyperOS 4 / Miuix design language to **[Native Shell (NSH) 0.12](https://nsh.dev)**. Every component is implemented once in safe Rust (`unsafe_code = "forbid"`) and exposed simultaneously to **TSX** and **pure Rust** applications through `#[native_module("nsh-miuix")]`.

- **Supported Targets**: **Windows** (Win32 / Direct2D / GPUI) · **Linux** (GTK 4) · **macOS** (AppKit `arm64` & `x86_64`) · **iOS** (`arm64`) · **Android** (`arm64-v8a`, `armeabi-v7a`, `x86_64`) · **Web** (`wasm32` static site)
- **Toolchain Baseline**: Rust `1.97+`, `nsh 0.12.0+`

## 1. Install Native Shell CLI

::: code-group

```sh [macOS / Linux]
curl -fsSL https://nsh.dev/install.sh | sh
```

```powershell [Windows (PowerShell)]
irm https://nsh.dev/install.ps1 | iex
```

:::

Verify your installation:

```sh
nsh --version
# nsh 0.12.0+
```

## 2. Add `nsh-miuix` to Your App

::: code-group

```sh [TSX App (crates.io / GitHub)]
# Recommended (crates.io)
nsh add nsh-miuix

# Or from GitHub
nsh add github:ShintoKosei/nsh-miuix

# Or from a local checkout
nsh add --path ../nsh-miuix
```

```toml [Pure Rust App (Cargo.toml)]
[dependencies]
nsh-core = "0.12.0"
nsh-base = { version = "0.12.0", default-features = false }
nsh-miuix = "0.4"
# Or from GitHub:
# nsh-miuix = { git = "https://github.com/ShintoKosei/nsh-miuix" }
```

:::

### Configure `nsh.json` & `tsconfig.json`

The root `<ThemeScope surface>` automatically syncs Miuix semantic tokens to NSH global tokens (`set_tokens`), so Tailwind utilities (`bg-background`, `text-foreground`, `border-border`) resolve the exact Miuix light/dark palette out of the box without a `theme.json`. If you want static `theme.json` overrides, copy `themes/default.json` into your app repo and set `"theme": "./theme.json"`:

::: code-group

```json [nsh.json]
{
  "name": "My Miuix App",
  "id": "com.example.miuixapp",
  "version": "0.1.0",
  "icon": "./assets/icon.png",
  "dependencies": {
    "nsh-miuix": "0.4"
  }
}
```

```json [tsconfig.json]
{
  "extends": "./.nsh/tsconfig.json",
  "include": ["**/*.ts", "**/*.tsx"]
}
```

:::

## 3. Minimal App Example (TSX & Rust)

Wrap your root tree in `ThemeScope` (with `surface` enabled) and `Scaffold`:

::: code-group

```tsx [App.tsx (TSX)]
import { mount, signal, View } from "nsh";
import {
  Button,
  Card,
  Scaffold,
  ScrollArea,
  ScrollSync,
  SmallTitle,
  SwitchPreference,
  ThemeScope,
  TopAppBar,
} from "nsh-miuix";

export default function App() {
  const monet = signal(false);
  const notifications = signal(true);

  return (
    <ThemeScope class="w-full h-full flex-1 flex-col" monetEnabled={monet()} surface>
      <Scaffold>
        <ScrollSync>
          <TopAppBar title="Settings" glass progressiveBlur />
          <ScrollArea topInset={56} bottomInset={24}>
            <View class="px-[12px] pb-[24px] flex-col gap-[12px]">
              <SmallTitle text="Preferences" />
              <Card>
                <SwitchPreference
                  title="Monet Dynamic Color"
                  summary="Derive 53 HCT semantic tokens dynamically"
                  checked={monet()}
                  onChange={(e) => monet.set(e.checked)}
                />
                <SwitchPreference
                  title="Push Notifications"
                  checked={notifications()}
                  onChange={(e) => notifications.set(e.checked)}
                />
              </Card>
              <Button variant="primary" onPress={() => monet.update((v) => !v)}>
                Toggle Dynamic Palette
              </Button>
            </View>
          </ScrollArea>
        </ScrollSync>
      </Scaffold>
    </ThemeScope>
  );
}

mount(App);
```

```rust [src/main.rs (Pure Rust)]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn App() -> impl IntoElement {
    let monet = signal(false);

    theme_scope()
        .monet_enabled(move || monet.get())
        .surface(true)
        .child(
            scaffold().child(
                scroll_sync()
                    .child(top_app_bar().title("Settings").glass(true))
                    .child(
                        scroll_area().top_inset(56.0).child(
                            view()
                                .px(px(12.0))
                                .gap(px(12.0))
                                .flex_col()
                                .child(small_title().text("Preferences"))
                                .child(
                                    card().child(
                                        switch_preference()
                                            .title("Monet Dynamic Color")
                                            .checked(move || monet.get())
                                            .on_change(move |next| monet.set(next)),
                                    ),
                                )
                                .child(
                                    button()
                                        .variant(ButtonVariant::Primary)
                                        .on_press(move || monet.set(!monet.get()))
                                        .child("Toggle Dynamic Palette"),
                                ),
                        ),
                    ),
            ),
        )
}
```

:::

## 4. Type-Check, Test & Run

```sh
nsh check                 # Native TypeScript 7 + Cargo type checking
nsh test -v               # Headless integration & layout tests
nsh run --target windows  # Hot-reload desktop host (windows / macos / linux / web)
```

Continue to [Multi-Platform Packaging](./multiplatform) or browse the [Component Index](/components/).
