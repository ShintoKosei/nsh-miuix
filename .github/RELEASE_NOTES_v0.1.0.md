## nsh-miuix v0.1.0 — Initial Release / 首个开源版本

A 1:1 visual, glassmorphic, and physics-spring port of [**compose-miuix-ui/miuix**](https://github.com/compose-miuix-ui/miuix) (`v0.9.5+` HyperOS 4 standard) built in pure safe Rust (`#![forbid(unsafe_code)]`) as a single `nshm` native module (`#[native_module("nsh-miuix")]`) for [**Native Shell (NSH) 0.9**](https://nsh.dev) — powering both **TSX** and **pure Rust** applications.

基于纯安全 Rust 编写的 Native Shell (NSH) 0.9 原生组件库，对官方 `compose-miuix-ui/miuix` 进行 1:1 像素级、OS4 毛玻璃光学级与 Folme 物理弹簧动效级复刻 —— 一套 Rust 核心同时驱动 **TSX** 与 **Rust** 跨平台应用。

- **Documentation / 在线文档**: https://nsh-miuix.8526.nl
- **Live Web Wasm Demo / 在线交互演示**: https://nsh-miuix.8526.nl/demo/
- **Agent Skill**: `npx skills add ShintoKosei/nsh-miuix`

---

### Highlights / 核心亮点

- **50+ Exported Native Components / 50+ 原生组件**：`Scaffold`, `TopAppBar`, `GlassNavigationRail`, `NavigationBar`, `NavStack`, `TabDeck`, `TabRow`, `BreadcrumbBar`, `Card`, `ScrollArea`/`ScrollSync`, `Slider`/`RangeSlider`/`VerticalSlider`, `NumberPicker`, `TextField`, `SearchBar`, `GlassSearchOverlay`, `ColorPicker`/`ColorPalette`, `*Preference` family, `DropdownMenu*`, `Dialog`, `BottomSheet`, `Snackbar`/`Toaster`, `Tooltip`/`RichTooltip`, `MorphOverlay`, `BlurSurface`, `BgEffectSurface`.
- **HyperOS 4 Liquid Glass & Blur / 原生 OS4 毛玻璃与渐进模糊**：Hardware backdrop blur, 4-direction `ProgressiveBlur`, `EdgeStrokeSize` specular rim strokes, OS2/OS3 `BgEffectSurface` aurora mesh, and unified `GlassTransformPopup` bounds-growth + real element-own Gaussian blur.
- **Folme Physics Springs / 闭式物理弹簧引擎**：Analytical Folme (`ω = 2π/r`, `k = ω²`) and Compose spring channels with velocity-preserving mid-flight interruption and `PageActiveContext` off-screen zero-wake suspension.
- **Three-Tier Tokens & Monet HCT / 三层令牌与莫奈动态取色**：53 semantic Miuix Light/Dark color tokens, subtree `ThemeScope`, spring-animated `globalScale`, and runtime Monet palette generation (`8` key seeds × `10` `PaletteStyle` × `Spec2021/2025/2026`).
- **580 Variable Symbols & Bundled MiSans / 580 枚可变图标与内置中文 `MiSans`**：Continuous `wght 150..700` TrueType contours (`Icons.names()`) + 4-weight full Simplified Chinese & Latin `MiSans` WOFF2 fonts.

---

### Multi-Platform Demo Downloads / 全平台演示包说明

All binaries below are transparently built by GitHub Actions with `SHA256SUMS.txt` and SLSA Build Provenance attestations (`actions/attest-build-provenance`).

| Platform / 平台 | Artifact / 安装包 | Notes / 说明 |
| :--- | :--- | :--- |
| **Windows (`x64`)** | `nsh-miuix-demo-windows-x64-setup.exe` · `nsh-miuix-demo-windows-x64-portable.zip` | NSIS user installer & portable ZIP |
| **Linux (`x64` / `arm64`)** | `nsh-miuix-demo-linux-{x64,arm64}.{deb,rpm,tar.gz}` | GTK 4 native build |
| **macOS (`arm64` / `x64`)** | `nsh-miuix-demo-macos-{arm64,x64}.dmg` | Apple Silicon & Intel disk images |
| **iOS (`arm64`)** | `nsh-miuix-demo-ios-arm64-unsign.ipa` | Unsigned `Payload/*.app` (for TrollStore / SideStore / LiveContainer) |
| **Android (Universal)** | `nsh-miuix-demo-android-universal.apk` | `arm64-v8a` + `armeabi-v7a` + `x86_64` |
| **Web (`wasm32`)** | `nsh-miuix-demo-web.tar.gz` | Static WebAssembly bundle |
| **Checksums / 校验和** | `SHA256SUMS.txt` | SHA-256 checksums for every artifact |
