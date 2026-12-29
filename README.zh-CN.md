# nsh-miuix

<img src="gallery/assets/ic_launcher.png" align="right" width="96" height="96" alt="nsh-miuix Logo" />

**面向 Native Shell (NSH) 的 Xiaomi HyperOS / Miuix 原生组件库**

[English](README.md) · **简体中文**

基于纯安全 Rust 编写的 [Native Shell](https://github.com/longbridge/nsh) 原生模块（[nshm](https://nsh.dev/docs/nshm)，`#[native_module("nsh-miuix")]`），遵循 Xiaomi HyperOS 4 与 [compose-miuix-ui/miuix](https://github.com/compose-miuix-ui/miuix)（`v0.9.5-rc07`）设计规范原生实现 —— 一套 Rust 核心同时驱动 **TSX** 与 **Rust** 跨平台应用。

[![CI](https://github.com/ShintoKosei/nsh-miuix/actions/workflows/ci.yml/badge.svg)](https://github.com/ShintoKosei/nsh-miuix/actions/workflows/ci.yml)
[![NSH](https://img.shields.io/badge/NSH-0.11-16A34A)](https://nsh.dev)
[![Rust](https://img.shields.io/badge/Rust-2024%20%7C%201.97%2B-DEA584?logo=rust&logoColor=white)](https://github.com/ShintoKosei/nsh-miuix)
[![Docs](https://img.shields.io/badge/文档-nsh--miuix.8526.nl-3482FF)](https://nsh-miuix.8526.nl/zh_CN/)
[![Agent Skill](https://img.shields.io/badge/Agent_Skill-skills%2Fnsh--miuix-8B5CF6)](skills/nsh-miuix/SKILL.md)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue)](LICENSE)

<br clear="right" />

---

## 支持平台

![Windows](https://img.shields.io/badge/Windows-Direct2D%20%7C%20Win32-0078D4?logo=windows&logoColor=white)
![macOS](https://img.shields.io/badge/macOS-AppKit%20(arm64%20%7C%20x64)-000000?logo=apple&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-GTK%204%20(.deb%20%7C%20.rpm)-FCC624?logo=linux&logoColor=black)
![iOS](https://img.shields.io/badge/iOS-UIKit%20(arm64)-000000?logo=apple&logoColor=white)
![Android](https://img.shields.io/badge/Android-Native%20APK-3DDC84?logo=android&logoColor=white)
![Web](https://img.shields.io/badge/Web-WebAssembly-4285F4?logo=webassembly&logoColor=white)

## 在线演示与全平台下载

[![Web Demo](https://img.shields.io/badge/在线演示-Web%20(Wasm)-3482FF?logo=googlechrome&logoColor=white)](https://nsh-miuix.8526.nl/demo/)
[![Documentation](https://img.shields.io/badge/使用文档-VitePress-16A34A?logo=readthedocs&logoColor=white)](https://nsh-miuix.8526.nl/zh_CN/)
[![Releases](https://img.shields.io/badge/安装包下载-全平台%20Releases-2088FF?logo=githubactions&logoColor=white)](https://github.com/ShintoKosei/nsh-miuix/releases)

---

## 核心特性

- **一套安全 Rust 核心，TSX 与 Rust 双栈共享**：全库 `#![forbid(unsafe_code)]`，构建于 `nsh-core 0.11` 与 `nsh-base 0.11` 之上。为 TSX 应用自动生成完整的 TypeScript 类型声明（`.nsh/types/nsh-miuix.d.ts`），同时为纯 Rust 应用提供零开销链式构建器 API（`use nsh_miuix::*`）。
- **原生 OS4 毛玻璃与渐进光学模糊**：实装硬件级离屏高斯模糊、四向多切片渐进模糊（`ProgressiveBlur`）、`BgEffectSurface` OS2/OS3 动态流光背景、斜向兰伯特高光内描边（`EdgeStroke`），以及单容器跨空间一体形变导航 `GlassNavigationRail`（展开态左侧悬浮栏 ⇄ 收起态顶部居中胶囊）。
- **解析闭式物理弹簧引擎**：严格按上游 Folme（`ω = 2π / r`, `k = ω²`）与 Compose 阻尼弹簧公式换算，中途打断或反向切换 100% 继承瞬时位置与速度；统一承载 `GlassTransformPopup` 与 `GlassDropdownPopup` 元素自身实时高斯模糊形变。
- **三层设计令牌与莫奈（Monet）动态取色**：完整覆盖 53 项 Miuix 亮/暗语义 Token（`Colors.kt`）、子树级 `ThemeScope` 覆写、松手弹性缩放 `globalScale`，以及运行时莫奈 HCT 柔和感知色板（`8` 种种子色 × `10` 种 `PaletteStyle` 风格 × `Spec2021 / Spec2025 / Spec2026`）。
- **920 枚可变字重图标 & 内置完整中文 `MiSans`**：原生解码官方 `miuix-icons-symbol` 矢量轮廓（支持 `wght = 150..700` 连续可变字重），并内置 4 字重完整简体中文 + 拉丁 `MiSans` WOFF2 字库（零系统字体回退）。
- **内置 Agent Skill 规范包（`skills/nsh-miuix`）**：仓库原生附带 AI 编程代理技能包，支持 Claude Code、Codex、Cursor、Gemini 等工具一键加载并自然学习 `ThemeScope`、50+ 组件 Props/事件签名、三层设计令牌、莫奈动态取色与 NSH 0.11 最佳实践，无需手写冗长提示词。

---

## 模块映射（1:1 对齐上游架构）

上游 Compose Multiplatform 将 Miuix 拆分为多个 Gradle 子模块；`nsh-miuix` 将全套能力整合为 **单一 `nshm` 原生模块**，并利用 `nsh 0.11` 分片注册表按需裁剪：

| 上游模块 | `nsh-miuix` 对应实现 | 功能说明 |
| :--- | :--- | :--- |
| `miuix-ui` | `src/components/*` & `src/theme/*` | 核心控件、53 项亮/暗语义色彩、14 档排版预设，以及带 `SlideAndFade` 动态加宽滚动条、手势拖拽滚动与 `OverScroll` 阻尼回弹的 `ScrollArea` |
| `miuix-preference` | `*Preference` & `DropdownMenu*` | 整行可交互设置项（`Arrow`、`Switch`、`Checkbox`、`RadioButton`、`Slider`、`Dropdown`、`Spinner`）与原地展开二级级联菜单 |
| `miuix-glass` | `GlassNavigationRail`、`glass_popup`、`GlassSearchOverlay` | OS4 毛玻璃外壳、速度互换弧线下拉框、双边缘液态拉伸滑块 `GlassDragPill`、玻璃弹窗、底部抽屉、悬浮工具栏与 FAB |
| `miuix-blur` & `miuix-material` | `BlurSurface` & `BgEffectSurface` | `Texture` / `Foreground` / 四向 `Progressive` 模糊、`ColorBlendToken` 混合层、噪点纹理、高光内描边与 OS2/OS3 流光网格背景 |
| `miuix-icons-symbol` | `Icon` & `Icons` (`src/foundation/symbol.rs`) | 原生 Base91 + TrueType 轮廓解码全部 920 枚官方可变字重符号（`wght 150..700`），向 TSX 导出 `Icons.names()` |
| `miuix-nav` | `NavStack`、`TabDeck`、`TabPane` | 多层级物理推入/返回栈（`Miuix` / `AOSP` / `Expansion`），支持圆角裁剪、视差暗化、转场防穿透、鼠标/触摸左滑返回与跨轴拖拽切页 |

<details>
<summary><strong>完整导出组件清单（50+ 个组件 —— 点击展开）</strong></summary>

| 分类 | 导出组件（TSX & Rust 同名可用） |
| :--- | :--- |
| **应用外壳与导航** | `Scaffold`, `TopAppBar`, `GlassNavigationRail`, `NavigationRail`, `NavigationRailItem`, `TopNavigationCapsule`, `NavigationBar`, `NavigationBarItem`, `NavStack`, `TabDeck`, `TabPane`, `TabRow`, `Tab`, `BreadcrumbBar` |
| **按钮与悬浮操作** | `Button`, `TextButton`, `IconButton`, `FloatingActionButton`, `FloatingToolbar` |
| **输入与选择控件** | `Switch`, `Checkbox`, `RadioGroup`, `Radio`, `Slider`, `VerticalSlider`, `RangeSlider`, `NumberPicker`, `TextField`, `SearchBar`, `GlassSearchOverlay`, `ColorPicker`, `ColorPalette` |
| **设置项与级联菜单** | `BasicComponent`, `ArrowPreference`, `SwitchPreference`, `CheckboxPreference`, `RadioButtonPreference`, `SliderPreference`, `DropdownPreference`, `SpinnerPreference`, `DropdownMenu`, `DropdownMenuItem`, `DropdownMenuSeparator`, `DropdownMenuSub`, `DropdownMenuSubTrigger` |
| **模态浮层与反馈** | `Dialog`, `BottomSheet`, `Snackbar`, `Toaster`, `Tooltip`, `RichTooltip`, `ProgressIndicator`, `MorphOverlay`, `MorphTrigger` |
| **表面、模糊与展示** | `Surface`, `Card`, `Collapsible`, `ScrollArea`, `ScrollSync`, `BlurSurface`, `BgEffectSurface`, `MiuixText`, `SmallTitle`, `Badge`, `HorizontalDivider`, `VerticalDivider`, `Icon`, `Icons`, `AnimatedCheckmark`, `ThemeScope` |

</details>

---

## 快速开始

### 通过 `nsh add` 安装

首选从 crates.io 正式源安装，亦可直接从 GitHub 仓库安装：

```sh
# 首选（crates.io 正式源）
nsh add nsh-miuix

# 或从 GitHub Git 源安装
nsh add github:ShintoKosei/nsh-miuix
```

若希望应用内的 Tailwind 工具类（如 `bg-background`、`text-foreground`、`border-border`）共享 Miuix 调色板，可在应用的 `nsh.json` 中挂载 `themes/default.json`：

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

### Agent Skill（AI 编程助手自然学习）

仓库在 [`skills/nsh-miuix/SKILL.md`](skills/nsh-miuix/SKILL.md) 持续维护官方 Agent 技能包，支持 Claude Code、Codex、Cursor、Gemini 等兼容 Agent Skills 规范的编程助手一键安装：

```sh
npx skills add ShintoKosei/nsh-miuix
```

安装后，助手可在新项目中自然掌握 `<ScrollSync>` 零跨桥滚动联动、三层设计令牌覆写、莫奈动态取色配置以及 TSX / Rust 双栈惯用写法，减少反复贴文档和纠正 API 的沟通成本。

---

## 基本用法

### 在 TSX 应用中使用

在根节点包裹 `<ThemeScope surface>` 即可启用 Miuix 亮/暗色彩体系、内置 `MiSans` 字体、动态胶囊滚动条以及 **莫奈动态取色**：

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
      monetKeyColor={1}        // 0=默认, 1=蓝, 2=绿, 3=紫, 4=黄, 5=橙, 6=粉, 7=青
      monetPaletteStyle={0}    // 0=TonalSpot, 1=Neutral, 2=Vibrant, 3=Expressive ... 9=Cmf
      monetColorSpec={1}       // 0=Spec2021, 1=Spec2025
      surface
    >
      <Scaffold>
        <ScrollSync>
          <TopAppBar title="Miuix for NSH" large glass />
          <ScrollArea topInset={102} bottomInset={24}>
            <View class="px-[12px] flex-col gap-[12px]">
              <SmallTitle text="外观设置" />
              <Card>
                <SwitchPreference
                  title="深色模式"
                  checked={dark()}
                  onChange={(e) => dark.set(e.checked)}
                />
                <SwitchPreference
                  title="莫奈动态取色"
                  summary="实时派生 53 项柔和感知 HCT 语义令牌"
                  checked={monet()}
                  onChange={(e) => monet.set(e.checked)}
                />
              </Card>
              <Button variant="primary" onPress={() => {}}>
                确认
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

### 在纯 Rust 应用中使用

在 `Cargo.toml` 中引入 `nsh-miuix`，直接调用类型安全的 Rust 组件构建器：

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
                        .title("莫奈动态取色")
                        .checked(move || checked.get())
                        .on_change(move |next| checked.set(*next)),
                ),
        )
}
```

---

## 运行官方示例展厅 (`gallery/`)

`gallery/` 遵循 Miuix 设计规范构建了完整的全功能交互展厅（包含 5 大一级主页面、17+ 个二级子页面、`English` / `简体中文` 实时热切换、可拖拽 `AVG · LOW` 帧率监控胶囊及三段式桌面/平板/手机响应式布局）：

```sh
cd gallery
nsh run --target windows   # 支持 windows / macos / linux / web / ios / android
```

### 本地开发与自动化测试

```sh
# Rust 单元测试与 Headless 物理帧级几何测试
cargo fmt --check
cargo test

# 修改设计令牌后重新生成 themes/default.json
NSH_MIUIX_WRITE=1 cargo test --test integration tokens

# Gallery 无头端到端测试
cd gallery
nsh check
nsh test
```

---

## 致谢与开源许可

- 视觉设计语言、组件交互规范、`miuix-icons-symbol` 矢量轮廓及展厅页面结构遵循 [**compose-miuix-ui/miuix**](https://github.com/compose-miuix-ui/miuix)（`Apache-2.0`）设计规范实现。
- 跨平台原生渲染运行时与 `nsh/base` 无障碍行为原语由 [**Longbridge Native Shell (NSH)**](https://github.com/longbridge/nsh)（`Apache-2.0`）驱动。
- 内置 `MiSans` 字体文件遵循 [Xiaomi MiSans 字体知识产权许可协议](https://hyperos.mi.com/font/en/)，完整第三方归属详见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)。

Copyright © 2026 [ShintoKosei](https://github.com/ShintoKosei) & `nsh-miuix` contributors. 基于 [Apache License, Version 2.0](LICENSE) 许可开源发布。
