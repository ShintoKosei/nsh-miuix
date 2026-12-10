# Changelog

All notable changes to **`nsh-miuix`** will be documented in this file.

## [v0.1.0] - 2026-12-10

[English](#en-v010) · [简体中文](#zh-v010)

---

<a id="en-v010"></a>

### 🌍 English

**nsh-miuix v0.1.0** is officially released! 🎉

Built once in pure safe Rust (`#![forbid(unsafe_code)]`) as a single [`nshm`](https://nsh.dev/docs/nshm) native module (`#[native_module("nsh-miuix")]`) for [**Native Shell (NSH) 0.9**](https://nsh.dev), `nsh-miuix` natively implements the Xiaomi HyperOS 4 design language aligned with the [**compose-miuix-ui/miuix**](https://github.com/compose-miuix-ui/miuix) (`v0.9.5+`) specification — sharing one core across **TSX** and **pure Rust** applications.

- 📖 **Documentation**: https://nsh-miuix.8526.nl
- 🌐 **Live Web Wasm Demo**: https://nsh-miuix.8526.nl/demo/
- 🤖 **Agent Skill**: `npx skills add ShintoKosei/nsh-miuix`

#### ✨ Highlights

- 🧩 **50+ Native Components**: `Scaffold`, `TopAppBar`, `GlassNavigationRail`, `NavigationBar`, `NavStack`, `TabDeck`, `TabRow`, `BreadcrumbBar`, `Button`/`TextButton`/`IconButton`/`FloatingActionButton`/`FloatingToolbar`, `Switch`, `Checkbox`, `RadioGroup`, `Slider`/`VerticalSlider`/`RangeSlider`, `NumberPicker`, `TextField`, `SearchBar`, `GlassSearchOverlay`, `ColorPicker`/`ColorPalette`, `*Preference` family, `DropdownMenu*`, `Dialog`, `BottomSheet`, `Snackbar`/`Toaster`, `Tooltip`/`RichTooltip`, `ProgressIndicator`, `MorphOverlay`, `BlurSurface`, and `BgEffectSurface`.
- 🫧 **HyperOS 4 Liquid Glass & Optical Blur**: Hardware backdrop blur, 4-direction `ProgressiveBlur`, `EdgeStrokeSize` specular rim strokes, OS2/OS3 dynamic aurora meshes, and unified `GlassTransformPopup` bounds morphing with real element-own Gaussian blur.
- ⚡ **Closed-Form Folme Physics Springs**: Analytical Folme (`ω = 2π/r`, `k = ω²`) and Compose spring channels preserving velocity across mid-flight interruptions, plus `PageActiveContext` off-screen zero-wake suspension.
- 🎨 **Three-Tier Tokens & Monet HCT Engine**: 53 semantic Light/Dark tokens, subtree `ThemeScope`, spring-animated `globalScale`, and runtime Monet dynamic palettes (`8` key seeds × `10` `PaletteStyle` × `Spec2021/2025/2026`).
- 🧭 **580 Variable Symbols & Bundled MiSans**: Continuous `wght 150..700` `miuix-icons-symbol` TrueType contours (`Icons.names()`) paired with 4-weight full Simplified Chinese & Latin `MiSans` WOFF2 fonts.

#### 📦 Multi-Platform Demo Downloads

All binaries are transparently built by GitHub Actions with `SHA256SUMS.txt` and SLSA Build Provenance attestations (`actions/attest-build-provenance`).

| Platform | Release Artifacts | Notes |
| :--- | :--- | :--- |
| 🪟 **Windows (`x64`)** | `nsh-miuix-demo-windows-x64-setup.exe` · `nsh-miuix-demo-windows-x64-portable.zip` | NSIS user installer & portable ZIP |
| 🐧 **Linux (`x64` / `arm64`)** | `nsh-miuix-demo-linux-{x64,arm64}.{deb,rpm,tar.gz}` | GTK 4 native packages & tarball |
| 🍎 **macOS (`arm64` / `x64`)** | `nsh-miuix-demo-macos-{arm64,x64}.dmg` | Apple Silicon & Intel disk images |
| 📱 **iOS (`arm64`)** | `nsh-miuix-demo-ios-arm64-unsign.ipa` | Unsigned `Payload/*.app` for sideloading (TrollStore / SideStore / LiveContainer) |
| 🤖 **Android (Universal)** | `nsh-miuix-demo-android-universal.apk` | Officially release-signed (`CN=NL8526`) Universal APK (`arm64-v8a`, `armeabi-v7a`, `x86_64`) |
| 🌐 **Web (`wasm32`)** | `nsh-miuix-demo-web.tar.gz` | Static WebAssembly site bundle (`index.html` at root) |
| 🔐 **Checksums** | `SHA256SUMS.txt` | SHA-256 digests for every release asset |

#### 🔐 Verify Integrity & Provenance

```sh
# 1. Verify SHA-256 checksum (Linux / macOS)
sha256sum -c SHA256SUMS.txt --ignore-missing

# 2. Verify SHA-256 checksum (Windows PowerShell)
Get-FileHash .\nsh-miuix-demo-windows-x64-setup.exe -Algorithm SHA256

# 3. Verify GitHub SLSA Build Provenance Attestation
gh attestation verify nsh-miuix-demo-android-universal.apk --owner ShintoKosei
```

---

<a id="zh-v010"></a>

### 🇨🇳 简体中文

**nsh-miuix v0.1.0** 正式发布！🎉

基于纯安全 Rust（`#![forbid(unsafe_code)]`）编写的 [**Native Shell (NSH) 0.9**](https://nsh.dev) 单一原生模块（`#[native_module("nsh-miuix")]`），遵循 Xiaomi HyperOS 4 与 [**compose-miuix-ui/miuix**](https://github.com/compose-miuix-ui/miuix)（`v0.9.5+`）设计规范原生实现 —— 一套 Rust 核心同时驱动 **TSX** 与 **纯 Rust** 全平台应用。

- 📖 **在线文档**：https://nsh-miuix.8526.nl/zh_CN/
- 🌐 **Web Wasm 在线演示**：https://nsh-miuix.8526.nl/demo/
- 🤖 **Agent Skill**：`npx skills add ShintoKosei/nsh-miuix`

#### ✨ 核心亮点

- 🧩 **50+ 原生组件全覆盖**：涵盖 `Scaffold`、`TopAppBar`、`GlassNavigationRail`、`NavigationBar`、`NavStack`、`TabDeck`、`TabRow`、`BreadcrumbBar`、全套按钮与悬浮工具栏、输入与多色彩空间拾色器、`*Preference` 设置项家族、`DropdownMenu*` 级联菜单、模态浮层以及 `BlurSurface` / `BgEffectSurface`。
- 🫧 **HyperOS 4 毛玻璃与光学模糊**：硬件级背景模糊、四向渐进模糊（`ProgressiveBlur`）、斜向高光内描边（`EdgeStrokeSize`）、OS2/OS3 动态流光网格与 `GlassTransformPopup` 元素自身实时高斯模糊形变。
- ⚡ **闭式 Folme 物理弹簧引擎**：按上游公式解析换算 Folme（`ω = 2π/r`, `k = ω²`）与 Compose 阻尼弹簧，打断切换 100% 保留瞬时速度，并由 `PageActiveContext` 实现离屏零唤醒挂起。
- 🎨 **三层设计令牌与莫奈动态取色**：53 项 Miuix 亮/暗语义色彩、子树 `ThemeScope`、弹簧全局密度缩放与运行时莫奈 HCT 色板（`8` 种种子色 × `10` 种 `PaletteStyle` × `Spec2021/2025/2026`）。
- 🧭 **580 枚可变图标与内置完整中文 `MiSans`**：支持连续字重（`wght 150..700`）的官方 `miuix-icons-symbol` 矢量轮廓（`Icons.names()`）及 4 字重全量简中 + 拉丁 `MiSans` WOFF2 字库。

#### 📦 全平台演示包下载说明

所有二进制安装包均由 GitHub Actions 公开透明构建，随附 `SHA256SUMS.txt` 与 SLSA 构建溯源证明（`actions/attest-build-provenance`）。

| 平台 | Release 产物 | 说明 |
| :--- | :--- | :--- |
| 🪟 **Windows (`x64`)** | `nsh-miuix-demo-windows-x64-setup.exe` · `nsh-miuix-demo-windows-x64-portable.zip` | NSIS 安装包与绿色便携压缩包 |
| 🐧 **Linux (`x64` / `arm64`)** | `nsh-miuix-demo-linux-{x64,arm64}.{deb,rpm,tar.gz}` | GTK 4 原生安装与归档包 |
| 🍎 **macOS (`arm64` / `x64`)** | `nsh-miuix-demo-macos-{arm64,x64}.dmg` | Apple Silicon 与 Intel 双架构磁盘镜像 |
| 📱 **iOS (`arm64`)** | `nsh-miuix-demo-ios-arm64-unsign.ipa` | 未签名 `Payload/*.app` 免签侧载包（适用于 TrollStore / SideStore / LiveContainer） |
| 🤖 **Android（通用多架构）** | `nsh-miuix-demo-android-universal.apk` | `CN=NL8526` 正式签名通用 APK（含 `arm64-v8a` / `armeabi-v7a` / `x86_64`） |
| 🌐 **Web (`wasm32`)** | `nsh-miuix-demo-web.tar.gz` | 静态 WebAssembly 站点压缩包（根目录即为 `index.html`） |
| 🔐 **校验和文件** | `SHA256SUMS.txt` | 全部产物的 SHA-256 摘要清单 |

#### 🔐 完整性与构建溯源校验

```sh
# 1. 校验 SHA-256（Linux / macOS）
sha256sum -c SHA256SUMS.txt --ignore-missing

# 2. 校验 SHA-256（Windows PowerShell）
Get-FileHash .\nsh-miuix-demo-windows-x64-setup.exe -Algorithm SHA256

# 3. 校验 GitHub SLSA 构建溯源证明
gh attestation verify nsh-miuix-demo-android-universal.apk --owner ShintoKosei
```
