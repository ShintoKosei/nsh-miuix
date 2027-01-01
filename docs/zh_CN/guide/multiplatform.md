# 全平台构建与分发

`nsh-miuix` 以单一安全 Rust `nshm` 原生模块运行于 **Native Shell (NSH) 0.12**，同一套业务代码即可透明打包输出全部六大桌面、移动与 Web 目标平台，并兼容社区鸿蒙适配层。

## 支持目标与 Release 产物规范（共 22 项标准附件）

每次打入 `v*` 标签后，GitHub Actions 会并行构建全平台安装包，自动生成 `SHA256SUMS.txt`、GPG 分离签名 `SHA256SUMS.txt.asc` 与 SLSA 构建溯源证明（`actions/attest-build-provenance`）：

| 目标平台 | 原生渲染后端 | 产物格式 | Release 产物命名（`<tag>` 如 `v0.1.0`） |
| :--- | :--- | :--- | :--- |
| **Android** | Android Native（`arm64-v8a` / `armeabi-v7a` / `x86_64`） | 3 项单架构 + 通用正式签名 `.apk`（`CN=NL8526`） | `nsh-miuix-<tag>-android-{arm64-v8a,armeabi-v7a,x86_64,universal}.apk` |
| **iOS / iPadOS (`arm64`)** | UIKit | 未签名 `.ipa`（`Payload/*.app` 结构） | `nsh-miuix-<tag>-ios-arm64-unsigned.ipa` |
| **macOS (`aarch64`, `x86_64`)** | AppKit / Metal | `.dmg`（`.app` + `/Applications`） | `nsh-miuix-<tag>-macos-{aarch64,x86_64}.dmg` |
| **Windows (`x86_64`, `arm64`)** | Win32 / Direct2D | NSIS 安装包 + 绿色便携 `.zip` | `nsh-miuix-<tag>-windows-{x86_64,arm64}-{setup.exe,portable.zip}` |
| **Linux (`x86_64`, `aarch64`)** | GTK 4 | `.deb`、`.rpm`、`.AppImage`、`.tar.gz` | `nsh-miuix-<tag>-linux-{amd64,arm64}.deb`、`nsh-miuix-<tag>-linux-{x86_64,aarch64}.{rpm,AppImage,tar.gz}` |
| **Web (`wasm32`)** | WebAssembly 静态站点 | 平铺 `.zip` / 在线 `/demo/` | `nsh-miuix-<tag>-web-dist.zip` |
| **校验与签名** | SHA-256 + OpenPGP | 摘要清单 + GPG 分离签名 | `SHA256SUMS.txt`、`SHA256SUMS.txt.asc` |

### CI 与 Release 构建机拓扑

- **macOS CI 与 Release 迁移至 `ubuntu-24.04` 交叉编译**：macOS CI 检查（`.github/workflows/ci.yml`，覆盖 `aarch64-apple-darwin` 与 `x86_64-apple-darwin`）及 Release 的 macOS `aarch64` / `x86_64` ad-hoc 签名 UDIF `.dmg` 构建（`.github/workflows/release.yml`）均已迁移至 `ubuntu-24.04` Linux 构建机，通过 [`ios-linux/darwinkit`](https://github.com/ios-linux/darwinkit)（`@v1.2.6`）、Apple CLT `MacOSX.sdk`（`14.0`）与 `rcodesign` 完成交叉编译与签名打包。
- **iOS 保留唯一 `macos-latest` 构建机**：`ios` 发布作业仍运行于 `macos-latest`，因为 `nsh package --target ios` 依赖 Apple 公开 CLT SDK 中不包含的 `iPhoneOS.sdk` 与 `xcrun actool`（`Assets.car`）。

## 校验 Release 完整性与 GPG 签名

```sh
# 1. 校验 SHA256SUMS.txt 的 GPG 分离签名
gpg --verify SHA256SUMS.txt.asc SHA256SUMS.txt

# 2. 校验 SHA-256（Linux / macOS）
sha256sum -c SHA256SUMS.txt --ignore-missing

# 3. 校验 GitHub SLSA 构建溯源证明
gh attestation verify nsh-miuix-<tag>-android-universal.apk --owner ShintoKosei
```

## 本地打包命令

在应用根目录（例如 `gallery/`）中运行 `nsh package`：

::: code-group

```sh [Windows / Linux]
# Windows（分别在 x86_64 或 Windows 11 ARM64 宿主上编译对应原生架构）
nsh package --target windows -o out-win

# Linux Debian、RPM 与 AppImage（AppImage 需在 PATH 中安装 appimagetool）
nsh package --target linux --format deb -o out-deb
nsh package --target linux --format rpm -o out-rpm
nsh package --target linux --format appimage -o out-appimage
```

```sh [macOS / iOS]
# macOS Apple Silicon 与 Intel 双架构（NSH 0.10+ 需显式传入 `--sign -` 写入 ad-hoc 签名）
nsh package --target macos --arch arm64 --sign - -o out-macos-arm64
nsh package --target macos --arch x86_64 --sign - -o out-macos-x64

# iOS 未签名 .app（打包为 Payload/*.app -> -unsigned.ipa，支持 TrollStore / SideStore / LiveContainer）
nsh component add ios
nsh package --target ios -o out-ios
```

```sh [Android / Web]
# Android 分架构或通用 APK（正式发布附加 --keystore / --key-alias）
nsh component add android
nsh package --target android --format apk --abi arm64-v8a,armeabi-v7a,x86_64 -o out-android

# Web Wasm 静态演示站（与本文档同域部署于 /demo/）
nsh component add web
nsh package --target web -o out-web
```

:::

## 三段式全端响应式布局

`nsh-miuix` 内置响应式视口工具（`is_wide_screen`、`should_expand_navigation_rail`、`responsive_dialog_max_width`、`responsive_icon_columns`）与自适应外壳组件：

- **宽屏桌面（`≥ 840px`）**：左侧展开态悬浮毛玻璃侧栏 `GlassNavigationRail`（`250px`）或顶部居中收起胶囊 `TopNavigationCapsule`，居中 `Dialog` 弹窗，以及悬停自动加宽的 `SlideAndFade` 滚动条。
- **平板 / 紧凑窗口**：可折叠顶部玻璃胶囊或经典 `NavigationRail`。
- **手机窄屏（`< 840px`）**：底部悬浮 `GlassNavigationBar`（带双边缘液态拖拽滑块）及全屏左滑返回 `NavStack`。

## HarmonyOS（鸿蒙）社区兼容说明

`nsh-miuix` 全库严格遵守 `#![forbid(unsafe_code)]`，组件层完全构建于标准的 `nsh-core` / `nsh-base` 跨平台原语之上，零平台硬编码 FFI。社区维护的 `nsh-platform-harmonyos` 平台后端实现 NSH 0.12 宿主 trait 后，可直接无缝运行 `nsh-miuix` 及其全套组件。
