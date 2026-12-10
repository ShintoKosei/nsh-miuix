# 全平台构建与分发

`nsh-miuix` 以单一安全 Rust `nshm` 原生模块运行于 **Native Shell (NSH) 0.9**，同一套业务代码即可透明打包输出全部六大桌面、移动与 Web 目标平台，并兼容社区鸿蒙适配层。

## 支持目标与 Release 产物规范

每次打入 `v*` 标签后，GitHub Actions 会自动并行构建全平台 Demo 安装包，生成 `SHA256SUMS.txt` 与 SLSA 构建溯源证明（`actions/attest-build-provenance`）：

| 目标平台 | 原生渲染后端 | 产物格式 | Release 产物命名 |
| :--- | :--- | :--- | :--- |
| **Windows (`x64`)** | Win32 / Direct2D | NSIS 安装包 + 绿色便携 `.zip` | `nsh-miuix-demo-windows-x64-setup.exe`、`nsh-miuix-demo-windows-x64-portable.zip` |
| **Linux (`x64`, `arm64`)** | GTK 4 | `.deb`、`.rpm`、`.tar.gz` | `nsh-miuix-demo-linux-{x64,arm64}.{deb,rpm,tar.gz}` |
| **macOS (`arm64`, `x64`)** | AppKit / Metal | `.dmg` 磁盘镜像 | `nsh-miuix-demo-macos-{arm64,x64}.dmg` |
| **iOS (`arm64`)** | UIKit | 未签名 `.ipa`（`Payload/*.app` 结构） | `nsh-miuix-demo-ios-arm64-unsign.ipa` |
| **Android（通用多架构）** | Android Native（`arm64-v8a` / `armeabi-v7a` / `x86_64`） | 通用 `.apk` | `nsh-miuix-demo-android-universal.apk` |
| **Web (`wasm32`)** | WebAssembly 静态站点 | 静态压缩包 / 在线 `/demo/` | `nsh-miuix-demo-web.tar.gz` |

## 本地打包命令

在应用根目录（例如 `gallery/`）中运行 `nsh package`：

::: code-group

```sh [Windows / Linux]
# Windows（生成便携目录与 zip）
nsh package --target windows -o out-win

# Linux Debian 与 RPM 安装包
nsh package --target linux --format deb -o out-deb
nsh package --target linux --format rpm -o out-rpm
```

```sh [macOS / iOS]
# macOS Apple Silicon 与 Intel 双架构
nsh package --target macos --arch arm64 -o out-macos-arm64
nsh package --target macos --arch x86_64 -o out-macos-x64

# iOS 未签名 .app（打包为 Payload/*.app -> unsign.ipa，支持 TrollStore / SideStore / LiveContainer）
nsh component add ios
nsh package --target ios -o out-ios
```

```sh [Android / Web]
# Android 通用 APK（正式发布可附加 --keystore / --key-alias）
nsh component add android
nsh package --target android --format apk --abi arm64-v8a,armeabi-v7a,x86_64 -o out-android

# Web Wasm 静态演示站（与本文档同域部署于 /demo/）
nsh component add web
nsh package --target web -o ../docs/public/demo
```

:::

## 三段式全端响应式布局

`nsh-miuix` 内置响应式视口工具（`is_wide_screen`、`should_expand_navigation_rail`、`responsive_dialog_max_width`、`responsive_icon_columns`）与自适应外壳组件：

- **宽屏桌面（`≥ 840px`）**：左侧展开态悬浮毛玻璃侧栏 `GlassNavigationRail`（`250px`）或顶部居中收起胶囊 `TopNavigationCapsule`，居中 `Dialog` 弹窗，以及悬停自动加宽的 `SlideAndFade` 滚动条。
- **平板 / 紧凑窗口**：可折叠顶部玻璃胶囊或经典 `NavigationRail`。
- **手机窄屏（`< 840px`）**：底部悬浮 `GlassNavigationBar`（带双边缘液态拖拽滑块）及全屏左滑返回 `NavStack`。

## HarmonyOS（鸿蒙）社区兼容说明

`nsh-miuix` 全库严格遵守 `#![forbid(unsafe_code)]`，组件层完全构建于标准的 `nsh-core` / `nsh-base` 跨平台原语之上，零平台硬编码 FFI。社区维护的 `nsh-platform-harmonyos` 平台后端实现 NSH 0.9 宿主 trait 后，可直接无缝运行 `nsh-miuix` 及其全套组件。
