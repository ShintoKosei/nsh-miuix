# Multi-Platform Packaging

Because `nsh-miuix` compiles into a single safe Rust `nshm` native module on **Native Shell (NSH) 0.9**, one codebase packages cleanly for all six official desktop, mobile, and web targets—plus community HarmonyOS builds.

## Supported Targets & Release Artifacts

Every tagged release (`v*`) is transparently built on GitHub Actions with `SHA256SUMS.txt` and SLSA Build Provenance attestations (`actions/attest-build-provenance`):

| Platform | Native Backend | Artifact Format | Release Filename Pattern |
| :--- | :--- | :--- | :--- |
| **Windows (`x64`)** | Win32 / Direct2D | NSIS Installer + Portable `.zip` | `nsh-miuix-demo-windows-x64-setup.exe`, `nsh-miuix-demo-windows-x64-portable.zip` |
| **Linux (`x64`, `arm64`)** | GTK 4 | `.deb`, `.rpm`, `.tar.gz` | `nsh-miuix-demo-linux-{x64,arm64}.{deb,rpm,tar.gz}` |
| **macOS (`arm64`, `x64`)** | AppKit / Metal | Signed/Unsigned `.dmg` | `nsh-miuix-demo-macos-{arm64,x64}.dmg` |
| **iOS (`arm64`)** | UIKit | Unsigned `.ipa` (`Payload/*.app`) | `nsh-miuix-demo-ios-arm64-unsign.ipa` |
| **Android (Universal)** | Android Native (`arm64-v8a`, `armeabi-v7a`, `x86_64`) | Universal `.apk` | `nsh-miuix-demo-android-universal.apk` |
| **Web (`wasm32`)** | WebAssembly Static Site | Static bundle / `/demo/` | `nsh-miuix-demo-web.tar.gz` |

## Packaging Commands

Run `nsh package` inside your application directory (e.g. `gallery/`):

::: code-group

```sh [Windows / Linux]
# Windows (portable directory + zip)
nsh package --target windows -o out-win

# Linux Debian & RPM packages
nsh package --target linux --format deb -o out-deb
nsh package --target linux --format rpm -o out-rpm
```

```sh [macOS / iOS]
# macOS Apple Silicon & Intel
nsh package --target macos --arch arm64 -o out-macos-arm64
nsh package --target macos --arch x86_64 -o out-macos-x64

# iOS unsigned .app bundle (zip Payload/*.app into unsign.ipa for TrollStore / SideStore / LiveContainer)
nsh component add ios
nsh package --target ios -o out-ios
```

```sh [Android / Web]
# Android universal APK (add --keystore / --key-alias for signed releases)
nsh component add android
nsh package --target android --format apk --abi arm64-v8a,armeabi-v7a,x86_64 -o out-android

# Web Wasm static site (deployed at /demo/ alongside this VitePress site)
nsh component add web
nsh package --target web -o ../docs/public/demo
```

:::

## Responsive 3-Stage Layout Across Form Factors

`nsh-miuix` exports viewport helpers (`is_wide_screen`, `should_expand_navigation_rail`, `responsive_dialog_max_width`, `responsive_icon_columns`) and adaptive shell components so one app scales naturally from phones to desktop monitors:

- **Wide Desktop (`≥ 840px`)**: Expanded left floating `GlassNavigationRail` (`250px`) or collapsed centered top glass capsule (`TopNavigationCapsule`), centered `Dialog`, and `ScrollArea` hover-widening `SlideAndFade` scrollbars.
- **Tablet / Compact Window**: Collapsible glass top capsule or classic `NavigationRail`.
- **Mobile (`< 840px`)**: Bottom floating `GlassNavigationBar` (`NavigationBar` with `floating` + `glass`) with liquid dual-edge drag-scrubbing and interactive full-screen `NavStack` Swipe Back.

## HarmonyOS (OpenHarmony) Compatibility

`nsh-miuix` uses pure safe Rust (`#![forbid(unsafe_code)]`) and standard `nsh-core` / `nsh-base` primitives with zero platform-specific FFI calls in component code. Community HarmonyOS targets powered by [`nsh-platform-harmonyos`](https://github.com/ShintoKosei/nsh-miuix) (NSH HarmonyOS platform adapters) can consume `nsh-miuix` directly once the platform backend implements the NSH 0.9 host traits.
