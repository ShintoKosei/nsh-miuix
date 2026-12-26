# Multi-Platform Packaging

Because `nsh-miuix` compiles into a single safe Rust `nshm` native module on **Native Shell (NSH) 0.11**, one codebase packages cleanly for all six official desktop, mobile, and web targets—plus community HarmonyOS builds.

## Supported Targets & Release Artifacts (22 Assets)

Every tagged release (`v*`) is transparently built on GitHub Actions with `SHA256SUMS.txt`, a GPG detached signature (`SHA256SUMS.txt.asc`), and SLSA Build Provenance attestations (`actions/attest-build-provenance`):

| Platform | Native Backend | Artifact Format | Release Filename Pattern (`<tag>` e.g. `v0.1.0`) |
| :--- | :--- | :--- | :--- |
| **Android** | Android Native (`arm64-v8a`, `armeabi-v7a`, `x86_64`) | 3 Single-ABI + Universal Release-Signed `.apk` (`CN=NL8526`) | `nsh-miuix-<tag>-android-{arm64-v8a,armeabi-v7a,x86_64,universal}.apk` |
| **iOS / iPadOS (`arm64`)** | UIKit | Unsigned `.ipa` (`Payload/*.app`) | `nsh-miuix-<tag>-ios-arm64-unsigned.ipa` |
| **macOS (`aarch64`, `x86_64`)** | AppKit / Metal | `.dmg` (`.app` + `/Applications`) | `nsh-miuix-<tag>-macos-{aarch64,x86_64}.dmg` |
| **Windows (`x86_64`, `arm64`)** | Win32 / Direct2D | NSIS Installer + Portable `.zip` | `nsh-miuix-<tag>-windows-{x86_64,arm64}-{setup.exe,portable.zip}` |
| **Linux (`x86_64`, `aarch64`)** | GTK 4 | `.deb`, `.rpm`, `.AppImage`, `.tar.gz` | `nsh-miuix-<tag>-linux-{amd64,arm64}.deb`, `nsh-miuix-<tag>-linux-{x86_64,aarch64}.{rpm,AppImage,tar.gz}` |
| **Web (`wasm32`)** | WebAssembly Static Site | Flattened `.zip` / live `/demo/` | `nsh-miuix-<tag>-web-dist.zip` |
| **Checksums & Signature** | SHA-256 + OpenPGP | Digest list + detached `.asc` | `SHA256SUMS.txt`, `SHA256SUMS.txt.asc` |

### CI & Release Runner Topology

- **macOS CI & Release on `ubuntu-24.04`**: Both macOS CI checks (`.github/workflows/ci.yml`, targeting `aarch64-apple-darwin` & `x86_64-apple-darwin`) and Release macOS `aarch64` / `x86_64` ad-hoc–signed UDIF `.dmg` builds (`.github/workflows/release.yml`) cross-compile on `ubuntu-24.04` via [`ios-linux/darwinkit`](https://github.com/ios-linux/darwinkit) (`@v1.2.6`), Apple CLT `MacOSX.sdk` (`14.0`), and `rcodesign`.
- **iOS on `macos-latest`**: The `ios` release job remains the sole `macos-latest` runner because `nsh package --target ios` requires `iPhoneOS.sdk` and `xcrun actool` (`Assets.car`), which are absent from Apple's public CLT SDK.

## Verifying Release Integrity

```sh
# 1. Verify GPG detached signature of SHA256SUMS.txt
gpg --verify SHA256SUMS.txt.asc SHA256SUMS.txt

# 2. Verify SHA-256 checksums (Linux / macOS)
sha256sum -c SHA256SUMS.txt --ignore-missing

# 3. Verify GitHub SLSA Build Provenance Attestation
gh attestation verify nsh-miuix-<tag>-android-universal.apk --owner ShintoKosei
```

## Packaging Commands

Run `nsh package` inside your application directory (e.g. `gallery/`):

::: code-group

```sh [Windows / Linux]
# Windows (run on x86_64 or Windows 11 ARM64 host for native arch)
nsh package --target windows -o out-win

# Linux Debian, RPM, and AppImage packages (requires appimagetool on PATH for AppImage)
nsh package --target linux --format deb -o out-deb
nsh package --target linux --format rpm -o out-rpm
nsh package --target linux --format appimage -o out-appimage
```

```sh [macOS / iOS]
# macOS Apple Silicon & Intel (pass `--sign -` for ad-hoc signing on NSH 0.10+)
nsh package --target macos --arch arm64 --sign - -o out-macos-arm64
nsh package --target macos --arch x86_64 --sign - -o out-macos-x64

# iOS unsigned .app bundle (zip Payload/*.app into -unsigned.ipa for TrollStore / SideStore / LiveContainer)
nsh component add ios
nsh package --target ios -o out-ios
```

```sh [Android / Web]
# Android single-ABI or universal APK (add --keystore / --key-alias for signed releases)
nsh component add android
nsh package --target android --format apk --abi arm64-v8a,armeabi-v7a,x86_64 -o out-android

# Web Wasm static site (deployed at /demo/ alongside this VitePress site)
nsh component add web
nsh package --target web -o out-web
```

:::

## Responsive 3-Stage Layout Across Form Factors

`nsh-miuix` exports viewport helpers (`is_wide_screen`, `should_expand_navigation_rail`, `responsive_dialog_max_width`, `responsive_icon_columns`) and adaptive shell components so one app scales naturally from phones to desktop monitors:

- **Wide Desktop (`≥ 840px`)**: Expanded left floating `GlassNavigationRail` (`250px`) or collapsed centered top glass capsule (`TopNavigationCapsule`), centered `Dialog`, and `ScrollArea` hover-widening `SlideAndFade` scrollbars.
- **Tablet / Compact Window**: Collapsible glass top capsule or classic `NavigationRail`.
- **Mobile (`< 840px`)**: Bottom floating `GlassNavigationBar` (`NavigationBar` with `floating` + `glass`) with liquid dual-edge drag-scrubbing and interactive full-screen `NavStack` Swipe Back.

## HarmonyOS (OpenHarmony) Compatibility

`nsh-miuix` uses pure safe Rust (`#![forbid(unsafe_code)]`) and standard `nsh-core` / `nsh-base` primitives with zero platform-specific FFI calls in component code. Community HarmonyOS targets powered by [`nsh-platform-harmonyos`](https://github.com/ShintoKosei/nsh-miuix) (NSH HarmonyOS platform adapters) can consume `nsh-miuix` directly once the platform backend implements the NSH 0.11 host traits.
