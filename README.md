# nsh-miuix

<img src="gallery/assets/ic_launcher.png" align="right" width="96" height="96" alt="nsh-miuix Logo" />

**Xiaomi HyperOS / Miuix UI Component Library for Native Shell (NSH)**

**English** · [简体中文](README.zh-CN.md)

A safe Rust UI component library built as a single [nshm](https://nsh.dev/docs/nshm) (`#[native_module("nsh-miuix")]`) for [Native Shell](https://github.com/longbridge/nsh), natively implementing the Xiaomi HyperOS 4 design language aligned with the [compose-miuix-ui/miuix](https://github.com/compose-miuix-ui/miuix) (`v0.9.5-rc08`) specification — one native core shared across **TSX** and **Rust** applications.

[![CI](https://github.com/ShintoKosei/nsh-miuix/actions/workflows/ci.yml/badge.svg)](https://github.com/ShintoKosei/nsh-miuix/actions/workflows/ci.yml)
[![NSH](https://img.shields.io/badge/NSH-0.12-16A34A)](https://nsh.dev)
[![Rust](https://img.shields.io/badge/Rust-2024%20%7C%201.97%2B-DEA584?logo=rust&logoColor=white)](https://github.com/ShintoKosei/nsh-miuix)
[![Docs](https://img.shields.io/badge/Docs-nsh--miuix.8526.nl-3482FF)](https://nsh-miuix.8526.nl)
[![Agent Skill](https://img.shields.io/badge/Agent_Skill-skills%2Fnsh--miuix-8B5CF6)](skills/nsh-miuix/SKILL.md)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue)](LICENSE)

<br clear="right" />

---

## Supported Platforms

![Windows](https://img.shields.io/badge/Windows-Direct2D%20%7C%20Win32-0078D4?logo=windows&logoColor=white)
![macOS](https://img.shields.io/badge/macOS-AppKit%20(arm64%20%7C%20x64)-000000?logo=apple&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-GTK%204%20(.deb%20%7C%20.rpm)-FCC624?logo=linux&logoColor=black)
![iOS](https://img.shields.io/badge/iOS-UIKit%20(arm64)-000000?logo=apple&logoColor=white)
![Android](https://img.shields.io/badge/Android-Native%20APK-3DDC84?logo=android&logoColor=white)
![Web](https://img.shields.io/badge/Web-WebAssembly-4285F4?logo=webassembly&logoColor=white)

## Demos & Releases

[![Web Demo](https://img.shields.io/badge/Demo-Web%20(Wasm)-3482FF?logo=googlechrome&logoColor=white)](https://nsh-miuix.8526.nl/demo/)
[![Documentation](https://img.shields.io/badge/Docs-VitePress-16A34A?logo=readthedocs&logoColor=white)](https://nsh-miuix.8526.nl)
[![Releases](https://img.shields.io/badge/Downloads-All%20Platforms-2088FF?logo=githubactions&logoColor=white)](https://github.com/ShintoKosei/nsh-miuix/releases)

---

## Highlights

- **One Safe Rust Core for TSX & Rust**: `#![forbid(unsafe_code)]` crate built on `nsh-core 0.12` and `nsh-base 0.12`. Automatically generates strict TypeScript declarations (`.nsh/types/nsh-miuix.d.ts`) for TSX apps while offering ergonomic builder APIs (`use nsh_miuix::*`) for pure Rust apps.
- **Authentic HyperOS 4 Glass & Progressive Blur**: Hardware backdrop blur, 4-direction multi-slice `ProgressiveBlur`, `BgEffectSurface` OS2/OS3 dynamic aurora meshes, directional Lambertian specular rim strokes, and a single-container cross-space morphing `GlassNavigationRail` (expanded left sidebar ⇄ collapsed centered top capsule).
- **Closed-Form Physics Springs**: Exact Folme (`ω = 2π / r`, `k = ω²`) and Compose spring channels preserving instantaneous velocity across mid-flight interruptions, paired with real element-own Gaussian blur transitions (`GlassTransformPopup` & `GlassDropdownPopup`).
- **Three-Tier Tokens & Monet HCT Palettes**: 53 semantic Miuix Light/Dark tokens (`Colors.kt`), subtree `ThemeScope` overrides, spring-animated `globalScale`, and runtime Monet dynamic color generation (`8` key color seeds × `10` `PaletteStyle` variants × `Spec2021 / Spec2025 / Spec2026`).
- **920 Variable Symbols & Bundled Full MiSans**: Built-in `miuix-icons-symbol` TrueType contour decoder supporting continuous variable weight (`wght = 150..700`), paired with bundled 4-weight full Simplified Chinese + Latin `MiSans` WOFF2 fonts (zero system font fallback).
- **Built-in Agent Skill (`skills/nsh-miuix`)**: Ships an official specification skill package so coding agents (Claude Code, Codex, Cursor, Gemini, etc.) can load it with a single command and naturally pick up `ThemeScope`, 50+ component Props/Event signatures, three-tier tokens, Monet palettes, and NSH 0.12 conventions without verbose manual prompts.

---

## Subsystems (1:1 Upstream Mapping)

Unlike Compose Multiplatform where Miuix is split across multiple Gradle artifacts, `nsh-miuix` ships the entire design system in **one unified `nshm`** with `nsh 0.12` split component registration:

| Upstream Module | `nsh-miuix` Equivalent | Description |
| :--- | :--- | :--- |
| `miuix-ui` | `src/components/*` & `src/theme/*` | Core controls, 53 semantic Light/Dark tokens, 14 typography presets, and `ScrollArea` (`SlideAndFade` dynamic scrollbar + `OverScroll` damping) |
| `miuix-preference` | `*Preference` & `DropdownMenu*` | Full-row interactive preferences (`Arrow`, `Switch`, `Checkbox`, `RadioButton`, `Slider`, `Dropdown`, `Spinner`) and cascading submenus |
| `miuix-glass` | `GlassNavigationRail`, `glass_popup`, `GlassSearchOverlay` | OS4 frosted glass shell, speed-swapped arc dropdowns, liquid dual-edge `GlassDragPill`, glass dialogs, sheets, toolbars, and FABs |
| `miuix-blur` & `miuix-material` | `BlurSurface` & `BgEffectSurface` | `Texture`, `Foreground`, and 4-way `Progressive` blur with `ColorBlendToken` layers, grain noise, specular `EdgeStroke`, and OS2/OS3 aurora backdrops |
| `miuix-icons-symbol` | `Icon` & `Icons` (`src/foundation/symbol.rs`) | All 920 official variable symbols decoded natively from Base91 contours (`wght 150..700`), exported to TSX via `Icons.names()` |
| `miuix-nav` | `NavStack`, `TabDeck`, `TabPane` | Physical Push/Pop navigation (`Miuix`, `AOSP`, `Expansion`) with corner clip, dim scrim, input shield, interactive mouse/touch `Swipe Back`, and cross-axis pager |

<details>
<summary><strong>Complete Component Catalog (50+ Exported Elements — Click to Expand)</strong></summary>

| Family | Exported Components (TSX & Rust) |
| :--- | :--- |
| **App Shell & Navigation** | `Scaffold`, `TopAppBar`, `GlassNavigationRail`, `NavigationRail`, `NavigationRailItem`, `TopNavigationCapsule`, `NavigationBar`, `NavigationBarItem`, `NavStack`, `TabDeck`, `TabPane`, `TabRow`, `Tab`, `BreadcrumbBar` |
| **Actions & Floating** | `Button`, `TextButton`, `IconButton`, `FloatingActionButton`, `FloatingToolbar` |
| **Inputs & Selection** | `Switch`, `Checkbox`, `RadioGroup`, `Radio`, `Slider`, `VerticalSlider`, `RangeSlider`, `NumberPicker`, `TextField`, `SearchBar`, `GlassSearchOverlay`, `ColorPicker`, `ColorPalette` |
| **Preferences & Menus** | `BasicComponent`, `ArrowPreference`, `SwitchPreference`, `CheckboxPreference`, `RadioButtonPreference`, `SliderPreference`, `DropdownPreference`, `SpinnerPreference`, `DropdownMenu`, `DropdownMenuItem`, `DropdownMenuSeparator`, `DropdownMenuSub`, `DropdownMenuSubTrigger` |
| **Overlays & Feedback** | `Dialog`, `BottomSheet`, `Snackbar`, `Toaster`, `Tooltip`, `RichTooltip`, `ProgressIndicator`, `MorphOverlay`, `MorphTrigger` |
| **Surfaces, Blur & Display** | `Surface`, `Card`, `Collapsible`, `ScrollArea`, `ScrollSync`, `BlurSurface`, `BgEffectSurface`, `MiuixText`, `SmallTitle`, `Badge`, `HorizontalDivider`, `VerticalDivider`, `Icon`, `Icons`, `AnimatedCheckmark`, `ThemeScope` |

</details>

---

## Getting Started

### Install via `nsh add`

Install from crates.io (recommended), or directly from GitHub:

```sh
# Recommended (crates.io)
nsh add nsh-miuix

# Or from GitHub
nsh add github:ShintoKosei/nsh-miuix
```

To share the exact Miuix palette with Tailwind utility classes (`bg-background`, `text-foreground`, `border-border`), point your app's `nsh.json` `"theme"` to `themes/default.json` (or copy it into your app):

```json
{
  "name": "My Miuix App",
  "id": "com.example.miuixapp",
  "version": "0.1.0",
  "dependencies": {
    "nsh-miuix": "0.3"
  }
}
```

### Agent Skill (Natural AI Coding Support)

This repository includes a maintained skill package at [`skills/nsh-miuix/SKILL.md`](skills/nsh-miuix/SKILL.md) for Claude Code, Codex, Cursor, Gemini, and other Agent Skills–compatible tools:

```sh
npx skills add ShintoKosei/nsh-miuix
```

Once installed, coding agents naturally follow `nsh-miuix` patterns in new projects — including zero-bridge `<ScrollSync>` header coupling, three-tier design token overrides, Monet HCT configuration, and idiomatic TSX / Rust component builders — without needing hand-written reference prompts.

---

## Usage

### In a TSX App

Wrap your root tree in `<ThemeScope surface>` to activate Miuix Light/Dark tokens, bundled `MiSans` typography, dynamic scrollbars, and optional **Monet Dynamic Color**:

```tsx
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

function App() {
  const monet = signal(true);
  const dark = signal(false);

  return (
    <ThemeScope
      class="w-full h-full flex-1 min-h-0 flex-col"
      appearance={dark() ? "dark" : "light"}
      monetEnabled={monet()}
      monetKeyColor={1}        // 0=Default, 1=Blue, 2=Green, 3=Purple, 4=Yellow, 5=Orange, 6=Pink, 7=Teal
      monetPaletteStyle={0}    // 0=TonalSpot, 1=Neutral, 2=Vibrant, 3=Expressive ... 9=Cmf
      monetColorSpec={1}       // 0=Spec2021, 1=Spec2025
      surface
    >
      <Scaffold>
        <ScrollSync>
          <TopAppBar title="Miuix for NSH" large glass />
          <ScrollArea topInset={102} bottomInset={24}>
            <View class="px-[12px] flex-col gap-[12px]">
              <SmallTitle text="Appearance" />
              <Card>
                <SwitchPreference
                  title="Dark Mode"
                  checked={dark()}
                  onChange={(e) => dark.set(e.checked)}
                />
                <SwitchPreference
                  title="Monet Dynamic Color"
                  summary="Real-time HCT tonal palette derivation"
                  checked={monet()}
                  onChange={(e) => monet.set(e.checked)}
                />
              </Card>
              <Button variant="primary" onPress={() => {}}>
                Confirm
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

### In a Pure Rust App

Add `nsh-miuix` to `Cargo.toml` and build views directly with the strongly-typed Rust component builders:

```rust
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn App() -> impl IntoElement {
    let checked = signal(true);

    theme_scope()
        .monet_enabled(true)
        .monet_key_color(1)
        .surface(true)
        .child(
            card()
                .child(
                    switch_preference()
                        .title("Monet Dynamic Color")
                        .checked(move || checked.get())
                        .on_change(move |next| checked.set(*next)),
                ),
        )
}
```

---

## Running the Showcase Gallery (`gallery/`)

`gallery/` is a comprehensive interactive showcase aligned with the official Miuix specification (all 5 primary destinations, 17+ interactive subpages, bilingual `English` / `简体中文` live switching, FPS monitor, and responsive 3-stage desktop/tablet/mobile shell):

```sh
cd gallery
nsh run --target windows   # or macos / linux / web / ios / android
```

### Development & Verification

```sh
# Rust unit & headless physics/geometry test suites
cargo fmt --check
cargo test

# Regenerate themes/default.json after modifying design tokens
NSH_MIUIX_WRITE=1 cargo test --test integration tokens

# Headless gallery E2E tests
cd gallery
nsh check
nsh test
```

---

## Acknowledgments & License

- Design language, component specifications, `miuix-icons-symbol` outlines, and showcase architecture are aligned with [**compose-miuix-ui/miuix**](https://github.com/compose-miuix-ui/miuix) (`Apache-2.0`).
- Runtime engine, cross-platform host architecture, and `nsh/base` behavioral primitives are powered by [**Longbridge Native Shell (NSH)**](https://github.com/longbridge/nsh) (`Apache-2.0`).
- Bundled `MiSans` font files follow the [Xiaomi MiSans Font License](https://hyperos.mi.com/font/en/). See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) for full attribution.

Copyright © 2026 [ShintoKosei](https://github.com/ShintoKosei) & `nsh-miuix` contributors. Licensed under the [Apache License, Version 2.0](LICENSE).
