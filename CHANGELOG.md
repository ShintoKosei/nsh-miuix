# Changelog

All notable changes to **`nsh-miuix`** will be documented in this file.

## [v0.4.0] - 2027-01-02

[English](#en-v040) · [简体中文](#zh-v040)

---

<a id="en-v040"></a>

### 🌍 English

- Upgraded Native Shell baseline and crate dependencies to `v0.12.0` (`nsh-core` / `nsh-base` / `nsh-engine` / `nsh-testing` / `nsh-macros`), flattened `gallery/assets/icon.png` to opaque RGB (`#8985`), and synced docs and Agent Skill to `"0.4"`.
- Aligned with upstream `compose-miuix-ui/miuix` `v0.9.5-rc08` (`14a5fe7`): added `TextFieldPreference`, regenerated 920 variable symbols (`Font` added, duplicate `Recent` removed, 193 backwards-compatible aliases), and upgraded `skills/nsh-miuix` (`SKILL.md` + `references/patterns.md`) against `compose-miuix-ui/miuix-skills`.
- Fixed `NavigationBar` Original floating capsule clipping (`#6`), added `ScrollArea` automatic `Scaffold` chrome clearance and modal isolation (`#8`), and fixed Android `Dialog` / `BottomSheet` status-bar dimming, measured compact exit slide, and `closeOnEscape` gating (`#9`).
- Synced root `ThemeScope` semantic tokens to NSH global `Tokens` (`set_tokens`) without feedback loops and trimmed `themes/default.json` to Tier-1/Tier-2 semantic tokens (`#7`).
- Migrated Linux-hosted macOS CI checks and Release `.dmg` builds to `ShintoKosei/apple-cross-action@v3.0.1` (`actions/setup` and `actions/package`).

---

<a id="zh-v040"></a>

### 🇨🇳 简体中文

- 升级 Native Shell 基线与核心依赖至 `v0.12.0`（`nsh-core` / `nsh-base` / `nsh-engine` / `nsh-testing` / `nsh-macros`），将 `gallery/assets/icon.png` 压平为不透明 RGB（`#8985`），并同步文档与技能包至 `"0.4"` 版本线。
- 对齐上游 `compose-miuix-ui/miuix` `v0.9.5-rc08`（`14a5fe7`）：新增 `TextFieldPreference`，重新生成 920 个官方可变符号（新增 `Font`、去重 `Recent`、保留 193 个兼容别名），并对照 `compose-miuix-ui/miuix-skills` 升级 `skills/nsh-miuix`（`SKILL.md` 与 `references/patterns.md`）。
- 修复 `NavigationBar` 原生悬浮胶囊裁切（`#6`），为 `ScrollArea` 新增 `Scaffold` 悬浮留白自动避让与弹窗隔离（`#8`），并修复 Android `Dialog` / `BottomSheet` 状态栏未压暗、紧凑退场实测高度滑出与 `closeOnEscape` 拦截（`#9`）。
- 实现根 `ThemeScope` 语义令牌向 NSH 全局 `Tokens`（`set_tokens`）的无回环同步，并将 `themes/default.json` 精简为 Tier-1/Tier-2 语义令牌（`#7`）。
- 将 Linux 托管的 macOS CI 检查与 Release `.dmg` 打包迁移至 `ShintoKosei/apple-cross-action@v3.0.1`（`actions/setup` 与 `actions/package`）。

## [v0.3.1] - 2026-12-29

[English](#en-v031) · [简体中文](#zh-v031)

---

<a id="en-v031"></a>

### 🌍 English

- Aligned with upstream `compose-miuix-ui/miuix` `v0.9.5-rc07` (`fd21be9`), expanding official variable symbols from `580` to `920` with backwards-compatible aliases for the 5 renamed/removed icons.
- Added `GlassActionBar`, animated alternate button slots (`showAlternateButtons` / `alternateNavigation` / `alternateActions`) and tuned `20dp`/`18dp` progressive blur on `TopAppBar`, plus `capsuleMaxWidth` on `NavigationBar`.
- Aligned `NumberPicker` (`42px` default row height, reactive `itemHeight`, disabled foreground token), `ColorPalette` (proportional selection ring and compact wide height), `ColorPicker` (animated track tap), `GlassSearchOverlay` (`scrollOffset`), `BottomSheet` (rebound flick dismissal), and `Snackbar` (directional swipe exit).
- Updated Gallery demos, bilingual documentation, and the bundled `skills/nsh-miuix` Agent Skill for `v0.9.5-rc07`, and guarded Dependabot auto-approve reviews so auto-merge always completes.

---

<a id="zh-v031"></a>

### 🇨🇳 简体中文

- 对齐上游 `compose-miuix-ui/miuix` `v0.9.5-rc07`（`fd21be9`），将内置官方可变符号图标从 `580` 扩充至 `920` 个，并为 5 个重命名/移除图标保留向后兼容别名。
- 新增 `GlassActionBar` 悬浮操作栏，为 `TopAppBar` 补齐交替按钮槽位（`showAlternateButtons` / `alternateNavigation` / `alternateActions`）与 `20dp`/`18dp` 渐进模糊调优，并为 `NavigationBar` 新增 `capsuleMaxWidth`。
- 对齐 `NumberPicker`（默认行高 `42px`、响应式 `itemHeight` 与禁用前景色令牌）、`ColorPalette`（等比选中环与宽屏紧凑高度）、`ColorPicker`（点击轨道平滑滑动）、`GlassSearchOverlay`（`scrollOffset`）、`BottomSheet`（回弹期间平滑关闭）与 `Snackbar`（按滑出方向退场）。
- 同步更新 Gallery 演示、双语文档与内置 `skills/nsh-miuix` Agent 技能包至 `v0.9.5-rc07`，并加固 Dependabot 自动审批流程以确保自动合并稳定执行。

## [v0.3.0] - 2026-12-26

[English](#en-v030) · [简体中文](#zh-v030)

---

<a id="en-v030"></a>

### 🌍 English

- Upgraded engine baseline to Native Shell `v0.11.1` (`nsh-core` / `nsh-base` / `nsh-engine` / `nsh-testing` / `nsh-macros`), aligned Android release packaging with API 36 (`targetSdk 36`), disabled `autoCorrect` on technical/masked inputs, and synced the `"0.3"` line across docs, Gallery, and Agent Skill.
- Added native NSH 0.11 glyph-clipped gradients (`bgClipText`, `gradientFrom`/`gradientVia`/`gradientTo`, `gradientAngle`) and `fontVariationSettings` to `MiuixText`, upgrading Gallery's `ForegroundBlur` demo to single-node gradient text.
- Added `sharedScope` and `sharedResize` shared-transition props to `Card`, `Surface`, and `Icon`, and re-exported `SharedResize` from the crate root.
- Migrated macOS CI checks and Release `aarch64` / `x86_64` ad-hoc–signed UDIF `.dmg` builds to `ubuntu-24.04` Linux cross-compilation via `ios-linux/darwinkit` (`@v1.2.6`), Apple CLT `MacOSX.sdk` (`14.0`), and `rcodesign`, keeping `ios` as the sole `macos-latest` job.

---

<a id="zh-v030"></a>

### 🇨🇳 简体中文

- 升级引擎基线至 Native Shell `v0.11.1`（`nsh-core` / `nsh-base` / `nsh-engine` / `nsh-testing` / `nsh-macros`），同步 Android 发布流水线至 API 36（`targetSdk 36`）、为技术类与掩码输入框关闭默认 `autoCorrect`，并统一文档、Gallery 与 Agent Skill 至 `"0.3"` 版本线。
- 为 `MiuixText` 新增 NSH 0.11 原生字形裁剪渐变（`bgClipText`、`gradientFrom`/`gradientVia`/`gradientTo`、`gradientAngle`）与 `fontVariationSettings` 属性，并将 Gallery 的 `ForegroundBlur` 演示升级为单节点渐变文本。
- 为 `Card`、`Surface` 与 `Icon` 新增 `sharedScope` 与 `sharedResize` 共享元素转场属性，并在 crate 根模块重导出 `SharedResize`。
- 将 macOS CI 检查及 Release 的 `aarch64` / `x86_64` ad-hoc 签名 UDIF `.dmg` 构建迁移至 `ubuntu-24.04` Linux 交叉编译（基于 `ios-linux/darwinkit` `@v1.2.6`、Apple CLT `MacOSX.sdk` `14.0` 与 `rcodesign`），仅保留 `ios` 为唯一 `macos-latest` 构建作业。

## [v0.2.1] - 2026-12-24

[English](#en-v021) · [简体中文](#zh-v021)

---

<a id="en-v021"></a>

### 🌍 English

- Upgraded Native Shell baseline and crate dependencies (`nsh-core`, `nsh-base`, `nsh-engine`, `nsh-testing`, `nsh-macros`) to `v0.10.1` for ~190 cross-platform runtime, rendering, high-DPI, and diagnostic fixes.
- Updated `THIRD-PARTY-NOTICES.md`, `AGENTS.md`, Gallery license metadata, and bilingual documentation toolchain references to `nsh 0.10.1+`, achieving zero reactive diagnostics across all Gallery E2E suites.

---

<a id="zh-v021"></a>

### 🇨🇳 简体中文

- 升级 Native Shell 工具链与全套核心依赖（`nsh-core`、`nsh-base`、`nsh-engine`、`nsh-testing`、`nsh-macros`）至 `v0.10.1`，合入约 190 项跨平台运行时、渲染、高 DPI 与诊断修复。
- 同步 `THIRD-PARTY-NOTICES.md`、`AGENTS.md`、Gallery 许可元数据及双语文档基线至 `nsh 0.10.1+`，全套 Gallery 端到端测试实现零响应式诊断告警通过。

## [v0.2.0] - 2026-12-17

[English](#en-v020) · [简体中文](#zh-v020)

---

<a id="en-v020"></a>

### 🌍 English

- Upgraded engine baseline to Native Shell `v0.10.0` (`nsh-core 0.10` / `nsh-base 0.10`), synced the bundled `skills/nsh-miuix` Agent Skill and bilingual docs to the `"0.2"` line, and eliminated library/gallery 0.10 reactive re-entry diagnostics.
- Added native `nsh 0.10.0` `fadingEdgeLength` scroll-edge fades to `BreadcrumbBar` (default `20pt`) and `ScrollArea` (`fadingEdgeStart`/`fadingEdgeEnd`), and forwarded Folme spring–driven `sharedElement` / `sharedBounds` transitions on `Card`, `Surface`, and `Icon`.
- Enabled native `nsh-base 0.10.0` `min()` / `max()` expressions (`calc(max(...))` radius tokens) and numeric `font-weight-*` token emission, and added explicit macOS `--sign -` ad-hoc signing (`#6154`) to the release workflow.
- Fixed Android `NumberPicker` slow-drag oscillation using window `ev.page.y` + `PanActivation` + `0.54` hysteresis, and further boosted Android 120fps scrolling and tab transitions via 2-band `TopAppBar` blur, `IconButton` blur deduplication, zero-wakeup looping `ProgressIndicator`, and `TabDeck` transition blur pausing.

---

<a id="zh-v020"></a>

### 🇨🇳 简体中文

- 升级引擎基线至 Native Shell `v0.10.0`（`nsh-core 0.10` / `nsh-base 0.10`），同步内置 `skills/nsh-miuix` 技能包与双语文档至 `"0.2"` 版本线，并在全库与 Gallery 中清零 0.10 响应式图重入诊断告警。
- 为 `BreadcrumbBar`（默认 `20pt`）与 `ScrollArea`（支持 `fadingEdgeStart`/`fadingEdgeEnd`）接入 `nsh 0.10.0` 原生 `fadingEdgeLength` 滚动边缘渐隐，并为 `Card`、`Surface` 与 `Icon` 透传 Folme 弹簧驱动的 `sharedElement` / `sharedBounds` 共享转场属性。
- 启用 `nsh-base 0.10.0` 原生 `min()` / `max()` 表达式（`calc(max(...))` 圆角推导）与数值化 `font-weight-*` 令牌生成，并在发布流水线中适配 macOS `--sign -` ad-hoc 签名策略（`#6154`）。
- 修复 Android `NumberPicker` 慢速拖拽跳变震荡（`ev.page.y` 锚点 + `PanActivation` + `0.54` 滞回），并通过 2 层 `TopAppBar` 模糊、`IconButton` 模糊去重、零唤醒线性循环 `ProgressIndicator` 与 `TabDeck` 切页模糊挂起进一步提升 Android 120fps 渲染表现。

## [v0.1.5] - 2026-12-11

[English](#en-v015) · [简体中文](#zh-v015)

---

<a id="en-v015"></a>

### 🌍 English

- Added native downward swipe-to-dismiss with nested scroll handoff and IME keyboard lift to `BottomSheet`, plus dynamic IME avoidance for `Dialog` and `GlassPopup` and drag-to-dismiss keyboard on `ScrollArea`.
- Fixed scroll-takeover sticky press states via `TouchPhase::Cancel`, expanded small touch targets to `44pt` with non-overlapping asymmetric `hit_slop`, added race-free mobile long-press support to `Tooltip`, and unified interaction haptics across controls.
- Eliminated Android 120fps frame drops via `NavStack` covered-base `.hidden()` dormancy, transition blur pausing, 3-band Android `mask_linear` with resting large-title blur sleep, zero-reflow GPU `translateX` `ProgressIndicator`, single-canvas `ColorPalette`, and solid translucent `FpsMonitorOverlay`.
- Highlighted the built-in `skills/nsh-miuix` Agent Skill in `README.md` / `README.zh-CN.md` and added deterministic mobile & Android performance regression tests (`tests/suite/mobile_audit.rs`).

---

<a id="zh-v015"></a>

### 🇨🇳 简体中文

- 为 `BottomSheet` 新增原生下拉跟手关闭、嵌套滚动无缝移交与软键盘（IME）避让，为 `Dialog` / `GlassPopup` 接入动态 IME 避让，并为 `ScrollArea` 补齐滑动收起键盘。
- 接入 `TouchPhase::Cancel` 消除滚动按压粘连，为全部小控件补齐非重叠非对称 `44pt` `hit_slop` 触控热区，为 `Tooltip` 补充防竞态移动端长按呼出，并统一全组件交互触觉反馈。
- 根治 Android 120fps 掉帧瓶颈：落地 `NavStack` 覆盖底页 `.hidden()` 休眠与转场模糊暂停、Android 3 层 `mask_linear` 与大标题顶部模糊休眠、零布局重排 GPU 位移 `ProgressIndicator`、单 `canvas` `ColorPalette` 及无根层模糊 `FpsMonitorOverlay`。
- 在中英 `README` 中强化内置 `skills/nsh-miuix` Agent Skill 自然学习支持，并新增确定性移动端交互与性能回归测试套件（`tests/suite/mobile_audit.rs`）。

## [v0.1.4] - 2026-12-11

[English](#en-v014) · [简体中文](#zh-v014)

---

<a id="en-v014"></a>

### 🌍 English

- Unified 5-layer `mask_linear` 2D progressive blur across Android, Web, and Desktop with `safe_area` status-bar compensation and `10dp` overhang, eliminating horizontal blur banding.
- Fixed `BgEffectSurface` radial gradient cutoff to eliminate hard circular disc edges on iOS/iPadOS.
- Upgraded iOS/iPadOS glass components to full-strength `30pt` `Thin`/`Regular` native materials with theme-aware backdrop luminance hints and live `ForegroundBlur` overlay support.
- Split Gallery E2E tests for 4-core parallel execution and optimized CI/Release caching, cutting warm PR gate times to ~3 minutes.

---

<a id="zh-v014"></a>

### 🇨🇳 简体中文

- Android / Web / 桌面端统一采用 5 层 `mask_linear` 2D 渐进模糊并适配状态栏安全区与 `10dp` 底部延伸，消除顶栏横向模糊拉丝。
- 修复 `BgEffectSurface` 径向渐变截止半径，解决 iOS / iPadOS 动态极光背景出现硬边圆盘的问题。
- 升级 iOS / iPadOS 全系毛玻璃组件为满强度 `30pt` 原生 `Thin` / `Regular` 材质并补齐明暗引导色与 `ForegroundBlur` 实时模糊。
- 拆分 Gallery E2E 测试支持 4 核并行并优化 CI / Release 缓存与工具链短路，热缓存 PR 门禁耗时缩短至约 3 分钟。

## [v0.1.3] - 2026-12-11

[English](#en-v013) · [简体中文](#zh-v013)

---

<a id="en-v013"></a>

### 🌍 English

**nsh-miuix v0.1.3** delivers native-grade glass pill liquid physics and Web Wasm 60fps interaction performance across `NavigationBar`, `GlassNavigationRail`, `TabRow`, `ScrollArea`, and `IconPage`.

#### 🐛 Bug Fixes & Performance

- 💧 **Continuous `GlassNavigationBar` Search Contraction, Web Right-to-Left Drag Fix & 1:1 Upstream Liquid Stretch (`GlassNavigationBar.kt` / `NavigationDragTarget.kt`)**:
  - Fixed `NavigationBar`'s `.on_layout` passing `force_snap = true` whenever the trailing Search button expands/contracts (`trail_driver`), which previously killed the active pill spring on frame 1; `GlassDragPill::update_slot_geometry` now retargets `(left, right)` springs dynamically while preserving instantaneous spring velocity.
  - Isolated `TouchPhase::Start` capsule anchor (`touch_anchor_local_x` + derived `track_page_x`) from child button `on_press_up` (fixing Web `decideGate()` `pressOut` clearing the drag origin before `on_responder_grant` and causing right-to-left drags from `Settings` to snap back to `Home`), and wired shared `HorizontalLockGuard` (`TabDeck` + `NavigationBar` + `GlassNavigationRail`) so dragging the floating bar never swipes the background pager.
  - Aligned immediate `PressDown` liquid spring launch (locking `grab_offset` at `pressedLeft`) and dual-edge asymmetric cross-slot stretch (`folme(0.70, 0.40)` lead / `folme(0.75, 0.50)` trail when crossing slots) vs tight same-slot follow (`folme(1.0, 0.14)` + `<= 60px` velocity rubber trail).
- 🪟 **High-Translucency `PuredThinGlass` Optical Material & `GlassShadows.Float`**:
  - Tuned `GLASS_NAV_BAR_BACKGROUND` (`0.46` light / `0.50` dark), `0.8dp` `GLASS_EDGE_STROKE` (`0.62` / `0.14`), `GLASS_NAV_INDICATOR_*` (with Monet `PRIMARY` dynamic tint), `20dp` blur + `saturate(1.80/1.60)` + `brightness(1.05/0.96)`, and whisper-light `0-offset 24dp 5%` `GlassShadows.Float` across `NavigationBar`, `GlassNavigationRail`, `TabRow(GlassSegmented)`, and glass `IconButton`.
- 🛠️ **Official `native-shell/setup-nsh@v1`, Modern PR Gate + Bot Matrix & Cargo/CI Build Acceleration (`huacnlee/cargo` best practices)**:
  - Migrated all 7 NSH installation/component steps across `.github/workflows/docs.yml` and `.github/workflows/release.yml` (Windows x64/arm64, Linux x64/arm64, macOS arm64/x64, iOS, Android, Web) to `native-shell/setup-nsh@v1` with built-in caching.
  - Added tracked target-scoped `.cargo/config.toml` (Windows `rust-lld.exe`, Linux `clang + lld`, macOS `split-debuginfo=unpacked`, sparse registry; excluded from `crates.io` package), layered `Cargo.toml` profiles (`debug = "line-tables-only"`, `[profile.dev.package."*"] opt-level = 2`, thin LTO release), ThinLTO overrides (`CARGO_PROFILE_WEB_LTO=thin`, `CARGO_PROFILE_RUNNER_LTO=thin`) eliminating single-threaded fat-LTO link stalls, unified single-binary `tests/integration.rs` (eliminating 8× duplicate GUI test binary links with RwLock-isolated global counter tests for parallel `cargo test`), unified CI `CARGO_TARGET_DIR` + per-target `Swatinem/rust-cache@v2` (`cache-on-failure: true`, `cache-all-crates: true`), Ubuntu `lld`, `actions/cache@v5` Bun cache, and shallow `release.yml` checkouts.
  - Added 100% Node-24 `.github/workflows/ci.yml` (`PR Governance` semantic title / area labeler / dependency review, `Rust Quality` fmt / zero-warning clippy / `cargo-deny` / `cargo-nextest` / wasm32 / `.crate` budget, `Cross-Host Check` Windows & macOS, `Gallery UI Tests + Web Wasm + Docs`, and unified `CI Gate` + pinned PR report bot + `main` warm cache pool), alongside `.github/dependabot.yml`, `.github/workflows/dependabot-auto.yml`, `.github/labeler.yml`, `deny.toml`, `.github/CODEOWNERS`, and `.github/PULL_REQUEST_TEMPLATE.md`.
- ⚡ **Zero-Taffy-Relayout 3-Piece GPU Pill & VSync Frame Coalescing**:
  - Rebuilt the glass sliding indicator across `NavigationBar`, collapsed `GlassNavigationRail`, and `TabRow (GlassSegmented)` as a static-size 3-piece GPU compositor capsule (`left cap` + `mid rect` + `right cap` driven strictly by `AnimatedValue` transforms, with CSS isolated-group flattening on Web for 0px gap / 0% double-alpha seam at every DPR & scale).
  - Coalesced high-frequency `pointermove` drag updates to one VSync frame tick (`pending_cur_x`), eliminating Web drag stutter.
- 🚀 **Web Wasm `IconPage` 60fps Scroll, Hover & Weight-Slider Optimization**:
  - Replaced heavy per-cell `<MorphTrigger>` wrappers across the 580-icon grid with lightweight zero-`AnimatedValue` `<View>` cells using pure CSS `:hover` / `:active`, flattened recycled row memos, added `120ms` / `50`-unit Web throttling on `Variable Weight` slider drags (exact snap on `onChangeEnd`, live 60fps in detail dialog), and added opt-out `ScrollArea.emit_scroll` (`emitScroll={false}` on `ScrollSync`-only pages) to eliminate unnecessary Wasm→JS scroll event serialization.

---

<a id="zh-v013"></a>

### 🇨🇳 简体中文

**nsh-miuix v0.1.3** 聚焦液态胶囊物理手感对齐与 Web Wasm 端 60fps 交互性能优化。

#### 🐛 修复与性能优化

- 💧 **修复 `NavigationBar` 搜索图标伸缩掐断滑块动画、Web 右向左拖动跳回 `Home` 与 1:1 液态拉伸物理**：
  - 修复右侧搜索按钮伸缩（`trail_driver`）触发 `on_layout` 误传 `force_snap = true` 导致滑块弹簧被当场掐死的 Bug；`GlassDragPill::update_slot_geometry` 在运行期胶囊宽度变化时保留弹簧瞬时速度动态追随目标坐标。
  - 将 `TouchPhase::Start` 记录的胶囊局部起始锚点（`touch_anchor_local_x` 与反推 `track_page_x`）与子按钮 `on_press_up` 彻底隔离（根治 Web `decideGate` 在 `4px` 先触发 `pressOut` 清空锚点导致从最右侧 `Settings` 左拖瞬间跳回 `Home` 的缺陷），并统一共享 `HorizontalControlLock` + `HorizontalLockGuard`，确保底栏拖拽绝不误滑底层 `TabDeck` 页面。
  - 严格对齐上游 `GlassNavigationBar.kt` / `NavigationDragTarget.kt`：实现 `PressDown` 按下即刻发起液态拉伸飞跃（锚点锁定 `pressedLeft`），跨格瞬间切换双边异速拉伸（前缘 `folme(0.70, 0.40)` / 后缘 `folme(0.75, 0.50)`），同格移动保持紧致跟手（`folme(1.0, 0.14)` + 同向 `<= 60px` 橡胶尾）。
- 🪟 **还原原版 `PuredThinGlass` 高通透玻璃材质与 `GlassShadows.Float` 轻盈悬浮光晕**：
  - 校准 `GLASS_NAV_BAR_BACKGROUND`（亮 `0.46` / 暗 `0.50`）、`0.8dp` 细腻高光描边 `GLASS_EDGE_STROKE`（`0.62` / `0.14`）、指示器休息/按压态透明度及 Monet 动态主色跟随、光学滤镜 `blur(20px) saturate(1.80/1.60) brightness(1.05/0.96)` 与 `0-offset 24dp 5%` 悬浮阴影。
- 🛠️ **全面接入 `native-shell/setup-nsh@v1`、现代化 PR 门禁与 Bot 矩阵及本地/CI 构建深度提速（基于 `huacnlee/cargo` 最佳实践）**：
  - 将 `.github/workflows/docs.yml` 与 `.github/workflows/release.yml` 全部 7 处手写安装脚本与 `nsh component add` 替换为官方 `native-shell/setup-nsh@v1`（自带跨平台缓存加速）。
  - 纳入按 Target 隔离的 `.cargo/config.toml`（Windows `rust-lld.exe`、Linux `clang + lld`、macOS `split-debuginfo=unpacked`、sparse 协议；不打入 `crates.io` 发布包）、根 `Cargo.toml` 分层 Profile（`debug = "line-tables-only"`、依赖 `O2` 无调试符号、Release `thin` LTO）、无侵入覆盖 `nsh package` 单线程 Fat-LTO 为并行 ThinLTO（`CARGO_PROFILE_WEB_LTO=thin` / `CARGO_PROFILE_RUNNER_LTO=thin`）、将 8 个集成测试收敛为单一 `tests/integration.rs` 二进制（配合读写锁隔离全局计数器用例，默认并行 `cargo test` 零竞争稳定全绿），并打通 `main` 默认分支共享 `CARGO_TARGET_DIR` + 分架构 `Swatinem/rust-cache@v2` 热缓存池、Ubuntu `lld`、`actions/cache@v5` Bun 缓存与 `release.yml` 浅克隆。
  - 新增全量 Node 24 `.github/workflows/ci.yml`（语义化 PR 标题 / 模块自动打标 / 依赖漏洞审计、`cargo fmt` / 零警告 `clippy` / `cargo-deny` / `cargo-nextest` / `wasm32` / `.crate` 体积门禁、Windows & macOS 跨宿主快检、Gallery UI 集成测试 + Web Wasm 体积统计 + Docs 构建、置顶体检报告 Bot 与 `CI Gate` 必选门禁），配套落地 `.github/dependabot.yml`、`.github/workflows/dependabot-auto.yml`、`.github/labeler.yml`、`deny.toml`、`.github/CODEOWNERS` 与双语 `.github/PULL_REQUEST_TEMPLATE.md`。
- ⚡ **零 Taffy 重排三段式 GPU 合成胶囊 + VSync 拖拽帧合并**：
  - 将 `NavigationBar`、收起态 `GlassNavigationRail` 与 `TabRow (GlassSegmented)` 统一升级为纯 `AnimatedValue` 驱动的固定尺寸三段式 GPU 合成胶囊（Web 端采用外层透明合成组 + 实心 RGB 内片与 `0.5px` 搭接，任意缩放/DPR 下零缝隙、零双倍透明黑线），拖拽与飞行全程 **0 次 Taffy Layout 重排**。
  - 高频 `pointermove` 仅 O(1) 记录最新坐标并由 `FrameDriver` 按 VSync 帧消费，根治 Web 端灰色胶囊拖动卡顿。
- 🚀 **根治 Web 端 `IconPage` 滚动、悬停与字重滑块卡顿**：
  - 将 580 图标网格单元从重型 `<MorphTrigger>` 替换为零 `AnimatedValue`、零 `on_layout`、纯 CSS `:hover`/`:active` 的轻量 `<View>` 单元并扁平化虚拟行闭包；
  - Web 端 `Variable Weight` 滑块拖动时网格按 `120ms` / `50` 桶节流（松手瞬间精确对齐，弹窗单图标保持 60fps 实时变化）；为 `ScrollArea` 新增 `emit_scroll`（纯 `ScrollSync` 主页设为 `false`）消除逐帧无意义跨桥事件序列化。

---

## [v0.1.2] - 2026-12-11

[English](#en-v012) · [简体中文](#zh-v012)

---

<a id="en-v012"></a>

### 🌍 English

**nsh-miuix v0.1.2** consolidates all mobile, dark-mode, motion, and Web Wasm fixes (superseding the unapproved `v0.1.1` GitHub Release draft so GitHub Release, `crates.io` via OIDC Trusted Publishing, and the live Web Demo stay 100% in sync).

#### 🐛 Bug Fixes & Improvements

- 🌐 **Web Wasm 2D Progressive Blur (`mask_linear`) & `IconPage` 580-Icon Rendering Fix**:
  - Replaced Web CSS narrow-slice backdrop blur (`TopAppBar` & `BlurSurface` `BlurMode::Progressive`) with 5 full-height `mask_linear` (`mask-image` + `-webkit-mask-image`) layers when `os() == Os::Web`, eliminating 1D horizontal blur streaking while keeping the native GPUI/Direct2D path unchanged; single-row `TopAppBar` also avoids clipping floating glass `IconButton` shadows.
  - Guarded `BackHandler?.on` on Web (`nsh/mobile` omits `BackHandler` in `nsh-platform-web`, which previously threw on tab switches and aborted downstream effects) and refactored `IconPage` main & search `<List>` rows to fixed column slots with active-tab `<List>` gating, restoring all 580 symbols on Web Wasm.

- 🌌 **OS2 / OS3 Dark Dynamic Aurora (`BgEffectSurface`) & Unified `Theme::is_dark()`**:
  - Added reactive `Theme::is_dark(&self)` in `src/theme/resolve.rs` so `<ThemeScope appearance="dark">` / `"light"` overrides consistently take precedence over host OS `dark()`.
  - Rebuilt `BgEffectSurface` presets to match upstream `BgEffectConfig.kt` across Phone (`< 600pt`) and Pad layouts for both OS2 and OS3 dark/light palettes, fixing dark-mode fallback to light colors, hardcoded `light_p.points` coordinates, and live static refresh when toggling Light/Dark/Follow System.
  - Updated `BlurSurface` shadow color selection and replaced all remaining bare `dark()` call sites (`FloatingActionButton`, `SearchBar`, `GlassSearchOverlay`, `TextField`, `Classes`) with `t.is_dark()`.
- 📱 **Edge-to-Edge `safe_area()` Clearance for Notches, Punch-Holes & Gesture Bars**:
  - Integrated `nsh_core::prelude::safe_area()` across `TopAppBar`, `ScrollArea`, `NavigationBar` (docked & floating), `NavigationRail`, `GlassNavigationRail`, `Scaffold` (`FAB`, top capsule, bottom clearance), `FloatingToolbar`, `Snackbar`/`Toaster`, `BottomSheet`, `Dialog`, `GlassPopup`, `GlassSearchOverlay`, and Gallery's `FpsMonitorOverlay`.
  - Backgrounds and progressive/frosted blur remain immersive edge-to-edge while interactive controls, titles, scroll start/end padding, and overlays stay inside the physical safe area (zero visual change on desktop/Web where `safe_area()` is `0`).
- ↩️ **Android System Back & Android 14+ Predictive Back Gesture**:
  - Added `close_on_back` (`true` default) and `enable_predictive_back` (`true` default) to `NavStack`, dynamically registering `on_back_press` and `on_back_progress` only while open and not closing — supporting live Miuix/AOSP/Expansion parallax + corner-clip preview, cancel rebound, and strict LIFO unwinding across nested stacks.
  - Registered dynamic `on_back_press` in `GlassSearchOverlay` and expanded `SearchBar` so system back dismisses active search before popping pages.
  - Wired `enablePredictiveBack` across all Gallery `<NavStack>` layers and added `BackHandler` in `gallery/App.tsx` so non-home top-level tabs return to Home first, while Home registers zero listeners so the platform exits cleanly.
- 🏷️ **Dynamic Gallery Version Display**: `SettingsPage` and `AboutSubpage` now read the app version dynamically via `appInfo().version`.
- 🧭 **Adaptive `TabRow` / `TabRowWithContour` & Transparent Embedded `TabPane`**:
  - Implemented upstream `calculateTabWidth` equal-width filling on wide tracks and automatic `min_w` (`76dp` / `62dp`) horizontal overflow scrolling with wheel-centering (`scrollToSelected`), desktop mouse-drag / touch-drag + inertia + `overscroll_damped` rubber-band bounce.
  - Default `TabPane` background is now transparent (with opt-in `opaqueSurface` for root pagers), eliminating square backdrop boxes inside `<Card>` and wiring bidirectional `TabDeck` drag sync in Gallery.
- ✨ **1:1 `AboutPage` Scroll Choreography, Mobile Subpage Bar, `GlassNavigationRail` Axis & Unified `Slider` Momentum**:
  - Added `TopAppBar.chromeless` and rebuilt `AboutSubpage` with fixed fading OS2/OS3 aurora + staged scroll-fade hero (`version -> title -> icon`), full-height scrollable glass cards, and delayed `"About"` title reveal (`>= 0.45`).
  - Aligned `GlassNavigationRail` (`44×44` toggle with `28dp` icon, collinear `24dp` row icons at `x = 38px`) and `IconButton` defaults (`28dp` in Glass TopAppBar, `24dp` standard).
  - Hid mobile bottom `NavigationBar` on pushed subpages, eliminated `GlassNavigationBar`/`GlassDragPill` drag stutter & layout thrashing via synchronous local coordinates and GPU compositor transforms, and unified `Slider`/`VerticalSlider`/`RangeSlider` onto continuous `folme(0.96, 0.35)` damped momentum.
- 🔐 **CI OIDC Trusted Publishing**: Added `rust-lang/crates-io-auth-action@v1` with version matching and `crates.io` idempotency checks to `.github/workflows/release.yml`.

---

<a id="zh-v012"></a>

### 🇨🇳 简体中文

**nsh-miuix v0.1.2** 合并交付全部移动端、深色模式、动效与 Web Wasm 修复（取代未审批发布的 `v0.1.1` GitHub Release 草稿，确保 GitHub Release、`crates.io` OIDC 自动发包与线上 Web Demo 三端代码 100% 同步）。

#### 🐛 修复与改进

- 🌐 **Web Wasm 真 2D 渐进模糊（`mask_linear`）与 `IconPage` 580 图标空白根治**：
  - 在 `os() == Os::Web` 下，将 `TopAppBar` 与 `BlurSurface`（`BlurMode::Progressive`）的窄条切片改为 5 层全高 `mask_linear`（`mask-image` / `-webkit-mask-image`）叠层，彻底消除浏览器 CSS `backdrop-filter` 盒裁切导致的横向拉丝断层（桌面 GPUI / 原生路径保持零回归）；同时单行 `TopAppBar` 不再裁切悬浮玻璃 `IconButton` 阴影。
  - 在 `gallery/App.tsx` 中保护 Web 端缺失的 `BackHandler?.on`（修复切换非首页 Tab 抛 `TypeError` 导致后续 `effect` 中断的根因），并将 `IconPage` 主列表与搜索列表重构为固定列槽 + 激活态挂载 `<List>`，彻底消除内嵌 `<Each key="index">` 并恢复 Web Wasm 全量 580 图标渲染与搜索。

- 🌌 **OS2 / OS3 深色动态流光背景修复与全库 `Theme::is_dark()` 统一**：
  - 在 `Theme`（`src/theme/resolve.rs`）新增响应式 `pub fn is_dark(&self) -> bool`，使 `<ThemeScope appearance="dark" | "light">` 覆写始终优先于宿主系统 `dark()`。
  - 完整对齐上游 `BgEffectConfig.kt` 的 OS2 / OS3 亮暗双态与手机/平板（`< 600pt` / `>= 600pt`）响应式预设，修复深色模式下颜色回退亮色、光斑锚点写死为 `light_p.points` 以及静态模式切换主题不即时刷新的问题。
  - 修复 `BlurSurface` 暗色投影选择，并将 `FloatingActionButton`、`SearchBar`、`GlassSearchOverlay`、`TextField`、`Classes` 中全部裸调 `dark()` 统一替换为 `t.is_dark()`。
- 📱 **全组件接入 `safe_area()`（沉浸式背景延伸 + 挖孔/手势条避让）**：
  - 为 `TopAppBar`、`ScrollArea`、`NavigationBar`（停靠与悬浮）、`NavigationRail`、`GlassNavigationRail`、`Scaffold`（`FAB`、顶部胶囊、底部避让）、`FloatingToolbar`、`Snackbar`/`Toaster`、`BottomSheet`、`Dialog`、`GlassPopup`、`GlassSearchOverlay` 以及 Gallery `FpsMonitorOverlay` 完整接入 `safe_area()`。
  - 背景与渐进/毛玻璃模糊继续铺满物理屏幕边缘，仅将可交互行、标题、叠加顶栏滚动首屏内边距与浮层夹紧边界推入安全区（桌面与 Web 上 `safe_area()` 为 `0`，零视觉变化）。
- ↩️ **Android 系统返回手势与 Android 14+ Predictive Back 跟手视差**：
  - 为 `NavStack` 新增默认开启的 `close_on_back` 与 `enable_predictive_back`，在动态挂载子作用域内注册 `on_back_press` 与 `on_back_progress`，支持 Miuix / AOSP / Expansion 实时跟手视差、圆角裁剪与取消回弹，多层嵌套严格按 LIFO 逐级退栈。
  - 为 `GlassSearchOverlay` 与展开态 `SearchBar` 接入动态 `on_back_press`，侧滑返回优先收起搜索框。
  - Gallery 全部 `<NavStack>` 同步绑定 `enablePredictiveBack`，并通过 `BackHandler` 实现非首页一级 Tab 按返回先回首页、在首页无监听交由系统正常退出。
- 🏷️ **动态版本号展示**：`SettingsPage` 与 `AboutSubpage` 改为通过 `appInfo().version` 动态读取当前应用版本。
- 🧭 **自适应均分 `TabRow` / `TabRowWithContour` 与透明内嵌 `TabPane`**：
  - 对齐上游 `calculateTabWidth`，宽屏自动等宽铺满、窄屏自动保持最小宽度（`76dp` / `62dp`）并开启轮盘居中滚动、桌面鼠标左键拖拽/触摸拖拽、惯性滑行与左右边界 `overscroll_damped` 橡皮筋回弹。
  - `TabPane` 默认背景改为透明（根分页器显式开启 `opaqueSurface`），消除嵌在 `<Card>` 内的方形底色块并补齐 `HomePage` 双向手势联动。
- ✨ **1:1 `About` 页分层渐隐联动、手机子页隐藏底栏、侧栏/顶栏图标尺寸对齐与 `Slider` 统一阻尼动量**：
  - 为 `TopAppBar` 新增 `chromeless` 无框透明模式，重做 `AboutSubpage` 分层架构（底层渐隐流光与三段渐隐微缩 Hero、中层全高可上滑卡片、顶栏 `>= 0.45` 延迟淡入 `"About"` 标题与 `>= 0.98` 激活模糊）。
  - 1:1 对齐 `GlassNavigationRail`（`44×44` 切换热区配 `28dp` 图标、导航行 `24dp` 图标严格共线 `x = 38px`）与 `IconButton` 默认尺寸（Glass 顶栏 `28dp`、常规 `24dp`）。
  - 手机端进入二级子页时隐藏底部悬浮导航栏；根治 `GlassNavigationBar`/`GlassDragPill` 拖动卡顿（同步局部坐标 + 全程跟手弹簧 + GPU 合成位移零重排）；统一 `Slider`/`VerticalSlider`/`RangeSlider` 连续/分段拖动为柔和 `folme(0.96, 0.35)` 阻尼动量手感。
- 🔐 **CI OIDC 自动发包**：在 `.github/workflows/release.yml` 的 `publish` 阶段接入 `rust-lang/crates-io-auth-action@v1`、版本一致性校验与 `crates.io` 幂等判断。

---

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

#### 📦 Multi-Platform Release Downloads (22 Assets)

All binaries are transparently built by GitHub Actions with `SHA256SUMS.txt`, GPG detached signature `SHA256SUMS.txt.asc`, and SLSA Build Provenance attestations (`actions/attest-build-provenance`).

| Platform | Release Artifacts | Notes |
| :--- | :--- | :--- |
| 🤖 **Android (4 APKs)** | `nsh-miuix-v0.1.0-android-arm64-v8a.apk`<br>`nsh-miuix-v0.1.0-android-armeabi-v7a.apk`<br>`nsh-miuix-v0.1.0-android-x86_64.apk`<br>`nsh-miuix-v0.1.0-android-universal.apk` | Officially release-signed (`CN=NL8526`) single-ABI & Universal APKs |
| 📱 **iOS / iPadOS (1 IPA)** | `nsh-miuix-v0.1.0-ios-arm64-unsigned.ipa` | Unsigned `Payload/*.app` for sideloading (TrollStore / SideStore / LiveContainer) |
| 🍎 **macOS (2 DMGs)** | `nsh-miuix-v0.1.0-macos-aarch64.dmg`<br>`nsh-miuix-v0.1.0-macos-x86_64.dmg` | Apple Silicon & Intel disk images (`.app` + `/Applications` link) |
| 🪟 **Windows (4 Files)** | `nsh-miuix-v0.1.0-windows-x86_64-setup.exe` · `nsh-miuix-v0.1.0-windows-x86_64-portable.zip`<br>`nsh-miuix-v0.1.0-windows-arm64-setup.exe` · `nsh-miuix-v0.1.0-windows-arm64-portable.zip` | Native `x86_64` & `arm64` NSIS installers and portable ZIPs |
| 🐧 **Linux (8 Files)** | `nsh-miuix-v0.1.0-linux-amd64.deb` · `nsh-miuix-v0.1.0-linux-arm64.deb`<br>`nsh-miuix-v0.1.0-linux-x86_64.rpm` · `nsh-miuix-v0.1.0-linux-aarch64.rpm`<br>`nsh-miuix-v0.1.0-linux-x86_64.AppImage` · `nsh-miuix-v0.1.0-linux-aarch64.AppImage`<br>`nsh-miuix-v0.1.0-linux-x86_64.tar.gz` · `nsh-miuix-v0.1.0-linux-aarch64.tar.gz` | GTK 4 native `.deb`, `.rpm`, executable `.AppImage`, and `.tar.gz` for `x86_64` & `aarch64` |
| 🌐 **Web (1 ZIP)** | `nsh-miuix-v0.1.0-web-dist.zip` | Static WebAssembly site bundle (`index.html` at root) |
| 🔐 **Verification (2 Files)** | `SHA256SUMS.txt` · `SHA256SUMS.txt.asc` | SHA-256 digests for all 20 binaries + GPG detached signature (`8526CFFFFF7F8526`) |

#### 🔐 Verify Integrity, GPG Signature & Provenance

```sh
# 1. Verify GPG detached signature of SHA256SUMS.txt
gpg --verify SHA256SUMS.txt.asc SHA256SUMS.txt

# 2. Verify SHA-256 checksum (Linux / macOS)
sha256sum -c SHA256SUMS.txt --ignore-missing

# 3. Verify SHA-256 checksum (Windows PowerShell)
Get-FileHash .\nsh-miuix-v0.1.0-windows-x86_64-setup.exe -Algorithm SHA256

# 4. Verify GitHub SLSA Build Provenance Attestation
gh attestation verify nsh-miuix-v0.1.0-android-universal.apk --owner ShintoKosei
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

#### 📦 全平台演示包下载说明（共 22 项标准附件）

所有二进制安装包均由 GitHub Actions 公开透明构建，随附 `SHA256SUMS.txt`、GPG 分离签名 `SHA256SUMS.txt.asc` 与 SLSA 构建溯源证明（`actions/attest-build-provenance`）。

| 平台 | Release 产物 | 说明 |
| :--- | :--- | :--- |
| 🤖 **Android（4 项 APK）** | `nsh-miuix-v0.1.0-android-arm64-v8a.apk`<br>`nsh-miuix-v0.1.0-android-armeabi-v7a.apk`<br>`nsh-miuix-v0.1.0-android-x86_64.apk`<br>`nsh-miuix-v0.1.0-android-universal.apk` | `CN=NL8526` 正式签名分架构与通用 APK |
| 📱 **iOS / iPadOS（1 项 IPA）** | `nsh-miuix-v0.1.0-ios-arm64-unsigned.ipa` | 未签名 `Payload/*.app` 免签侧载包（适用于 TrollStore / SideStore / LiveContainer） |
| 🍎 **macOS（2 项 DMG）** | `nsh-miuix-v0.1.0-macos-aarch64.dmg`<br>`nsh-miuix-v0.1.0-macos-x86_64.dmg` | Apple Silicon 与 Intel 双架构磁盘镜像（内含 `.app` + `/Applications` 快捷软链） |
| 🪟 **Windows（4 项）** | `nsh-miuix-v0.1.0-windows-x86_64-setup.exe` · `nsh-miuix-v0.1.0-windows-x86_64-portable.zip`<br>`nsh-miuix-v0.1.0-windows-arm64-setup.exe` · `nsh-miuix-v0.1.0-windows-arm64-portable.zip` | 原生 `x86_64` 与 `arm64` NSIS 安装包及便携压缩包 |
| 🐧 **Linux（8 项）** | `nsh-miuix-v0.1.0-linux-amd64.deb` · `nsh-miuix-v0.1.0-linux-arm64.deb`<br>`nsh-miuix-v0.1.0-linux-x86_64.rpm` · `nsh-miuix-v0.1.0-linux-aarch64.rpm`<br>`nsh-miuix-v0.1.0-linux-x86_64.AppImage` · `nsh-miuix-v0.1.0-linux-aarch64.AppImage`<br>`nsh-miuix-v0.1.0-linux-x86_64.tar.gz` · `nsh-miuix-v0.1.0-linux-aarch64.tar.gz` | GTK 4 原生 `.deb` / `.rpm` / 可执行 `.AppImage` / `.tar.gz`（覆盖 `x86_64` & `aarch64`） |
| 🌐 **Web（1 项 ZIP）** | `nsh-miuix-v0.1.0-web-dist.zip` | 静态 WebAssembly 站点压缩包（解压根目录即为 `index.html`） |
| 🔐 **校验与签名（2 项）** | `SHA256SUMS.txt` · `SHA256SUMS.txt.asc` | 全部 20 项产物的 SHA-256 清单与 GPG 分离签名（`8526CFFFFF7F8526`） |

#### 🔐 完整性、GPG 签名与构建溯源校验

```sh
# 1. 校验 SHA256SUMS.txt 的 GPG 分离签名
gpg --verify SHA256SUMS.txt.asc SHA256SUMS.txt

# 2. 校验 SHA-256（Linux / macOS）
sha256sum -c SHA256SUMS.txt --ignore-missing

# 3. 校验 SHA-256（Windows PowerShell）
Get-FileHash .\nsh-miuix-v0.1.0-windows-x86_64-setup.exe -Algorithm SHA256

# 4. 校验 GitHub SLSA 构建溯源证明
gh attestation verify nsh-miuix-v0.1.0-android-universal.apk --owner ShintoKosei
```
