# Working on `nsh-miuix`

`nsh-miuix` is a Miuix / HyperOS-style component library for Native Shell (NSH),
implemented once in Rust as an `nshm` native module (`#[native_module("nsh-miuix")]`)
for both TSX and Rust apps.

## nsh-miuix Animation Migration Protocol (Supreme Rule)

You are responsible for migrating Compose Miuix (`.reference/miuix`) animations and
interactions 1:1 to Native Shell Rust (`nsh-core 0.12.0`).

### Core Principles
- **Compose Miuix (`.reference/miuix`) is the sole reference standard** for visual and interaction behavior.
- **Native Shell native animation & filter APIs are the only prioritized execution layer.**
- **Never duplicate animation infrastructure per component** — consolidate into `src/foundation/motion.rs` and shared overlay primitives.
- **Never alter upstream animation parameters without analysis, and NEVER substitute optically wrong pseudo-effects** (strictly forbidden: covering elements with a transparent `backdrop_blur` veil + `bind_opacity` to fake element-own `blur` radius transitions!).
- **Never replace upstream Clip/Bounds growth morphs or cross-space morphs with simple fades or rigid full-box uniform `scale`.**

### Phase 1: Source Analysis
Before modifying any code, read the upstream Compose `.kt` source and produce a structured **Animation Specification**:
- Animation API type
- Initial / Target values (explicitly distinguish `scale` vs `clip bounds / size / outsets`, `backdropBlur` vs element-own `blur`)
- Duration & Easing
- Spring parameters (`dampingRatio`, `stiffness` / Folme `response` exact physical conversion)
- Visibility lifecycle
- Interruption behavior
- Gesture coupling
- Enter / Exit symmetry

### Phase 2: API Mapping
Verify against the locked `nsh-core 0.12.0` source and `src/foundation/motion.rs`:
- Reuse first: `AnimatedValue`, `Spring`, `Timing`, `Presence`, `LayoutTransition`, `.follow()`, `Sink`.
- Never invent nonexistent APIs. For native styles lacking a direct `AnimatedValue::bind_*` shortcut (such as element-own Direct2D `Styled::blur(px(r))` or dynamic clip bounds/dimensions), use a lightweight frame-sampled driver active ONLY during the `200ms–350ms` transition window (auto-stopping and removing the filter at rest for 0 idle overhead). Never fall back to `backdrop_blur` top-layer veil ghosting.

### Phase 3: Implementation
- Preserve upstream animation geometry and optical semantics.
- Unify animation parameters and shared component foundations (`DropdownMenu`, `DropdownPreference`, and `SpinnerPreference` Popup mode MUST share ONE native `GlassTransformPopup` implementation).
- Guarantee strict multi-instance isolation.
- Handle interruption and rapid toggling cleanly with zero position jumps or stale artifacts.
- Avoid unnecessary reactive updates at rest.
- Keep exiting nodes mounted until the exit animation fully finishes before unmounting.

### Phase 4: Validation (Single-Track Build Isolation & 2-Step Fast Delivery Protocol)
1. **Single-Track Build Isolation Iron Rule (Highest Priority — 单轨构建隔离铁律)**:
   Because `nsh check` compiles into an isolated `.nsh/rust-describe` with `incremental = false`, `nsh test` compiles into `.nsh/rust`, and root `cargo` compiles into `target/` (3 separate non-shared Cargo caches), NEVER cross-trigger multiple tracks in the same turn:
   - **Scenario A (Rust `src/` internal logic only, no public `Props`/`Event` signature change)**: run ONLY 1 root command: `cargo test --lib <unit_test_name>` or `cargo test --test integration <test_name>`. **FORBIDDEN** in the same turn: `nsh check`, `nsh build`, or `nsh test`.
   - **Scenario B (`gallery/` TSX only, no `src/` Rust edits)**: run ONLY `nsh test --filter "<test_name>"` inside `gallery/` (or `tsc --noEmit` for pure type checks). **FORBIDDEN**: any `cargo` command.
   - **Scenario C (Changed public Rust `Props`/`Event` AND updated `gallery/` TSX together)**: run ONLY `nsh test --filter "<test_name>"` inside `gallery/` (it incrementally compiles Rust in the single `.nsh/rust` track and executes the target TSX test, skipping non-incremental `nsh check`/`nsh build` and duplicate root `cargo test`).
2. **No Live Windows Launches / Screenshot Polling by Default**:
   - Unless the user **explicitly requests** screenshots or a live Windows check, **NEVER** start `nsh run --target windows`, `nsh dev`, or poll `desktop_list_windows`. Live visual/interactive acceptance is performed locally by the user; the agent verifies through Headless tests.
3. **Routine Edits — Targeted Incremental Verification** (Full 6-Gate Suite only on explicit pre-release request):
   - Add `cargo test --test integration tokens` only when tokens change; skip redundant `cargo check --all-targets` and unfiltered full `cargo test` during routine work.
   - **Full Pre-Release Gate Suite** (`cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; `gallery/`: `nsh check`, `nsh test`; `docs/`: `bun run docs:build`): execute **ONLY** when running the Release Workflow below or when explicitly requested ("发版前全量回归 / Pre-release full gate").
4. **No Redundant Exploratory Subagents**:
   - When the prompt already specifies target file paths, line numbers, and fix plans, **NEVER spawn exploratory subagents** to re-search Cargo caches or unrelated code. Read the target files directly, apply the edits, run the single-track targeted verification, and return a concise summary (target `<= 35` tool calls and `3–5` minutes per routine turn).
5. **Headless-First Motion Verification**:
   - Verify animation midpoints, geometry, gesture arbitration, and 7 lifecycle states (`Initial State`, `Enter`, `Exit`, `Reverse`, `Rapid Toggle`, `Interrupted Animation`, `Component Unmount`) via millisecond-fast `nsh_testing::Headless` tests. Report real remaining engine differences honestly.

### Phase 5: Concise Delivery Summary
Report briefly and accurately:
1. Files changed and behavior/motion fixes applied (with exact upstream `.kt` references when porting Miuix animations).
2. Targeted verification commands run and pass/fail results.
3. Any skipped checks or real remaining engine differences.

## Core Rules

1. **Never guess NSH APIs.** Verify props, element builders, and macros against
   `nsh-core` / `nsh-base` docs and `.nsh/types` before writing code.
2. **Wrap `nsh-base` for behavior.** Interactive controls wrap their `nsh_base`
   counterpart for keyboard navigation, focus, dismissal, and accessibility;
   never re-implement base behavior from plain views.
3. **Zero hardcoded color literals in components.** All colors, radii, and sizes
   must come from `crate::theme::theme()` tokens declared via `tokens!`.
4. **CSS alpha color format.** All translucent tokens must use `rgba(r, g, b, a)`
   (never Kotlin `0xAARRGGBB` or ambiguous 8-digit hex).
5. **Miuix visual constraints.**
   - `Card` uses `16px` radius and clips children (`overflow_hidden()`) so nested
     list items and press washes never bleed outside rounded corners.
   - `Slider` follows the HyperOS thick-capsule track aesthetic.
   - All built-in icon names are exported from Rust (`Icons::names()`) so TSX
     never duplicates the icon list.
6. **Keep `themes/default.json` generated.** Regenerate via
   `NSH_MIUIX_WRITE=1 cargo test --test integration tokens` whenever tokens change.

## Verified NSH 0.12.0 Toolchain & API Rules

1. **`nsh-base` with `default-features = false`**: All core UI primitives
   (`Button`, `Input`, `Switch`, `Checkbox`, `Radio`, `RadioGroup`, `Tabs`,
   `Slider`, `Progress`, `Select`, `Dialog`, `Sheet`, `Menu`, `Toast`, etc.)
   are built into `nsh-base` without default features; disabling defaults only
   omits heavy optional subsystems (`editor`, `highlight`, `plot`, `rich-editor`,
   `term`).
2. **`nsh-testing` in `[dev-dependencies]`**: Keep `default-features = false`
   (do NOT enable `features = ["bundle"]` for pure Rust `Headless` tests;
   `bundle` pulls in `rolldown` and hits an upstream `rolldown_resolver` /
   `oxc_resolver` MSRV conflict under `rust-version = "1.97"`).
3. **`Headless::set_environment` signature**: In `nsh-testing 0.12.0`, call
   `app.set_environment("step description", |env| { ... })` (2 arguments: step
   label `&str` + mutating closure).
4. **TSX `Signal` & `<Input>` bindings**: In NSH TSX, read a signal by calling
   it (`sig()`, never `sig.get()`); pass reactive JSX expressions directly
   (`class={cond ? a : b}`, `value={sig()}`) rather than wrapper closures;
   `<Input>` reports edits via `onChange={(e) => ...}` (`{ value: string }`),
   not `onChangeText`.
5. **TSX `tsconfig.json`**: Every TSX app directory (such as `gallery/`) must
   include a `tsconfig.json` extending `./.nsh/tsconfig.json` for `nsh check`.
6. **AccessibilityRole enum names**: Heading role is `AccessibilityRole::Header`
   (not `Heading`), and progress bar role is `AccessibilityRole::Progressbar`
   (lowercase `b`).
7. **Reactive `nsh_base` part styles**: Builder methods like `.track_style(|s| ...)`
   and `.thumb_style(|s| ...)` on `nsh_base::Switch`/`Slider` evaluate once.
   For styles that react to `ThemeScope` or dark-mode switches, bind via
   `root.__element().__props_mut().track_style = Prop::from(IntoReactive::<Style>::into_reactive(move || ...))`.
8. **`nsh_core::element::input` signatures**: Import `nsh_core::element::input`
   (not in `prelude`); `.placeholder_color(...)` takes `Hsla` (select light/dark
   via `dark()`), `.value()` / `.placeholder()` / `.default_value()` take `String`,
   and `.on_change(move |v: &str| ...)` requires explicit `&str` annotation.
9. **`nsh_base::RadioGroup` disabled propagation**: `nsh_base::radio_group()`
   has no `.disabled(...)` method; propagate group-level `disabled` to each
   child `nsh_base::radio()` through component context.
10. **Never place a component's own `Slot` directly as a child of a nested
    `#[component]`**: In `nsh-core 0.12.0`, when a component places its own
    `Prop<Option<Slot>>` (`props.start_action.place(...)`) as a **direct**
    `.child(...)` of a nested component (e.g. `base_button()`), `nsh-core`
    partitions slot nodes among the nested component's children and attempts to
    insert the slot into the nested component, emitting
    `warn js the component has no slot 'startAction'`. Always wrap the row
    contents in a plain `view().child(props.start_action.place(...))` before
    passing it to `.child(...)` of `base_button()` / `base_switch()` / etc.
11. **Split `#[native_module]` registrations (`nsh-macros 0.12.0`)**: Write each
    `r.assets(...)`, `r.register::<T>()`, and `r.module::<M>()` as an
    independent semicolon statement in `src/lib.rs` so `nsh-macros 0.12.0`
    (`__nsh_native_module_split`) can split compilation cleanly.
12. **Verified NSH 0.12.0 Motion, `Spring`, `Presence` & `LayoutTransition` APIs**:
    - **State transitions (`Styled`)**: `.transition_all()` /
      `.transition_colors()` / `.transition_transform()` paired with
      `.duration(move || if reduce_motion() { 0.0_f32 } else { ms })` and
      `.ease_bezier(x1, y1, x2, y2)`. Always declare the resting transform step
      (e.g. `.scale(1.0)` or `.scale_x(1.0)`) so NSH interpolates transform
      lists of matching shape without jumping.
    - **Physics springs (`nsh_core::element::{AnimatedValue, animated_value, Spring}`)**:
      `Spring::new(response_ms).damping_ratio(ratio)` (matches Miuix
      `folmeSpringByResponse`) and
      `Spring::from_stiffness(k).damping_ratio(ratio)` (matches Miuix
      `folmeSpring`). Drive via `val.spring(1.0, spring)` on enter and
      `val.timing(0.0, exit_ms, Easing::Bezier(...))` on exit, deriving channels
      with `val.interpolate(&[0.0, 1.0], &[from, to])` and `a.mul(&b)` and
      binding via `.bind_opacity(&v)`, `.bind_scale(&s)`, `.bind_translate_y(&y)`.
    - **Overlay enter/exit (`Presence` + `ModalAnimation::None`)**: Mount
      overlays inside `when(presence.mounted, ...)` on `base_dialog().animation(ModalAnimation::None)`
      so `AnimatedValue` owns both spring enter and smooth exit before
      unmounting (with a `set_timeout` fallback).
    - **Sliding tab indicator (`follow` + `LayoutTransition`)**: Track the
      selected tab's `ElementRef` in context and mount an `absolute` indicator
      with `.follow(target)` and
      `.follow_transition(move || (!reduce_motion()).then_some(LayoutTransition::spring(Spring::new(260.0).damping_ratio(0.88))))`.
    - **Anchored OS4 popups (`GlassTransformPopup`)**: `DropdownMenu`, `DropdownPreference`,
      and `SpinnerPreference` (Popup mode) share the unified native `GlassTransformPopup`
      clip-bounds growth morph + element-own `Styled::blur(px(r))` driver (never `popup_starting_class`
      string hacks or top-layer `backdrop_blur` veil ghosting).
    - **Reactive `font_weight`**: `Styled::font_weight` takes a static
      `FontWeight` (not a closure); switch weight reactively via
      `.font_weight(FontWeight::NORMAL).style_when(cond, move |s| s.font_weight(bold(t)))`.
    - **NEVER put `pointer_events(PointerEvents::None)` inside `.style_when(...)`**:
      In `nsh-core 0.12.0`, `style_when` sets CSS `class_props.pointer_events`, which
      cascades `node.class_pointer = PointerEvents::None` onto reusable child subtrees
      (such as TSX `props.children` inside `TabPane`/`Presence`). If the wrapper unmounts
      on the same tick that the condition clears, `class_pointer` remains permanently
      poisoned on remounted children — freezing ALL clicks and scrolling! ALWAYS bind
      direct `.pointer_events(move || if cond() { PointerEvents::None } else { PointerEvents::Auto })`
      so only the wrapper's own `props.pointer_events` toggles with zero child cascade.
    - **Always put `.inset_0()` on full-window `overlay()` hosts**: A bare `overlay()`
      containing only `.absolute()` children resolves its backdrop scrim to `0×0` px,
      breaking outside-click dismissal.
13. **NSH 0.10.0 Theme & Packaging Rules**:
    - **`release.yml` macOS ad-hoc signing (`#6154`)**: From `nsh 0.10.0`,
      `nsh package --target macos` no longer writes an ad-hoc signature unless
      `--sign` is explicitly passed; pass `--sign -` on native macOS hosts, while
      Linux-hosted `release.yml` cross-builds omit `--sign` and apply ad-hoc
      signing via `rcodesign` in `ShintoKosei/apple-cross-action` (`@v3.0.1`).
    - **`nsh-base 0.10.0` theme `calc()` & `font-*` parsing (`#5167`, `#5169`)**:
      Numeric tokens natively support `min()`/`max()`/`clamp()` and parse
      `font-weight-*` as numbers, while other `font-*` keys (such as `font-size`)
      remain reserved as font-family tokens (`name.starts_with("font-") && !name.starts_with("font-weight-")`).
14. **NSH 0.11 Toolchain, Packaging & Input Rules**:
    - **Exact lockstep `nsh-*` versions (`#6723`)**: All `nsh-*` crates
      (`nsh-core`, `nsh-base`, `nsh-engine`, `nsh-testing`, `nsh-macros`) must
      pin matching lockstep versions (e.g., `0.12.0`) across `Cargo.toml`
      dependencies, dev-dependencies, and the installed `nsh` CLI.
    - **`release.yml` Android default `targetSdk 36` (`#6854`)**: From `nsh 0.11.0`,
      `nsh package --target android` defaults to `targetSdk 36`; keep
      `platforms;android-36` and `build-tools;36.*` installed in
      `.github/workflows/release.yml`.
    - **Windows `Input` `autoCorrect` enabled by default (`#7387`)**: From
      `nsh 0.11.0`, Windows `Input` enables `autoCorrect` by default; disable
      auto-correct on technical/non-prose fields (such as HEX color codes or
      masked password inputs) where supported while leaving prose inputs default.
    - **CI & Release runner topology (`ubuntu-24.04` macOS cross-compilation)**:
      CI macOS checks (`ci.yml`) and Release macOS `aarch64` / `x86_64` signed
      UDIF `.dmg` builds (`release.yml`) now cross-compile on `ubuntu-24.04` via
      `ShintoKosei/apple-cross-action` (`@v3.0.1`), Apple CLT `MacOSX.sdk` (`14.0`), and
      `rcodesign`; `ios` remains the sole `macos-latest` job (`iPhoneOS.sdk` /
      `xcrun actool` `Assets.car` requirement).

15. **NSH 0.12 Rules**:
    - **iOS opaque RGB app icon (`#8985`)**: iOS app icon assets must be opaque RGB (no alpha channel).
    - **TypeScript 7.1.2 in `nsh check` (`#8765`)**: `nsh check` runs with TypeScript 7.1.2.
    - **Forwarded slot `onOpenChange` (`#8968`)**: Forwarded slots properly propagate `onOpenChange`.
    - **Tooltips require pointer move (`#8615`)**: Tooltips trigger only after a pointer move event.

## Verification Commands

- Routine single-track verification (default):
  - Scenario A (Rust `src/` internals only): `cargo test --lib <test>` or `cargo test --test integration <test>` (no `nsh` commands)
  - Scenario B (`gallery/` TSX only): `nsh test --filter "<test>"` or `tsc --noEmit` (no `cargo` commands)
  - Scenario C (Public Rust `Props`/`Event` + `gallery/` TSX): `nsh test --filter "<test>"` only (skip `nsh check`, `nsh build`, and root `cargo test`)
- Pre-release full gate regression (only when releasing or explicitly requested):
  - Rust crate (at repo root): `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
  - Showcase app (in `gallery/`): `nsh check`, `nsh test`
  - Docs site (in `docs/`): `bun run docs:build`

## Automated Release Workflow (Version Bump → Concise Changelog → GPG Push → CI Monitoring)

Whenever the user asks to cut or publish a release (e.g., "发版 `v0.1.4`" / "release `0.1.4`"), execute this end-to-end SOP autonomously without waiting for intermediate prompts:

### 1. Pre-Flight & Immutable Tag Protection
- **Sync `main` first**: Run `git status -sb` and `git pull --rebase origin main` so local `main` includes any merged Dependabot/CI commits before editing.
- **Protect published tags**: Query GitHub Releases (`/repos/ShintoKosei/nsh-miuix/releases`) and `https://crates.io/api/v1/crates/nsh-miuix/<X.Y.Z>`. **NEVER** force-push or delete a tag that is already published on GitHub Releases or `crates.io`.
- **Prevent GitHub Actions HTTP `500` on re-tagging**: If re-spinning an **unpublished** tag whose previous `release.yml` run is still `in_progress`, `queued`, or `waiting` for deployment approval, you **MUST** first cancel and delete that old workflow run via the GitHub REST API (acquire token in-memory via `git credential fill` for `host=github.com`, routing `curl.exe` through `git config --get http.proxy` if set) **before** force-updating the tag. Never leave orphaned `waiting` deployments pointing to overwritten tags.

### 2. Synchronized Version Bump (`X.Y.Z`)
Update the version across all tracked manifests, fallbacks, and E2E assertions:
1. `Cargo.toml` (`[package] version = "X.Y.Z"`) and `Cargo.lock` (refresh via `cargo check` or `cargo update -p nsh-miuix`).
2. `gallery/nsh.json` (`"version": "X.Y.Z"`) and `gallery/nsh.lock` (`nsh-miuix` entry; refreshed automatically by `cd gallery && nsh check`).
3. `gallery/pages/SettingsPage.tsx` (`appInfo().version ?? "X.Y.Z"` fallback).
4. `gallery/pages/subpages/FeatureSubpages.tsx` (`AboutSubpage` `appInfo().version ?? "X.Y.Z"` fallback).
5. `gallery/App.nav-routes.test.tsx` (and grep `gallery/*.test.tsx` for the previous `text:v...` assertion, updating it to `text:vX.Y.Z`).

### 3. Concise One-Line-Per-Item `CHANGELOG.md` Rule (Strict Brevity)
Prepend `## [vX.Y.Z] - YYYY-MM-DD` at the top of `CHANGELOG.md` (note: `.github/workflows/release.yml` automatically extracts this exact section as the GitHub Release body):
- **Strictly 1 flat bullet line per change item**: Summarize each user-facing fix, feature, or pipeline improvement in **one concise sentence on a single line**.
- **FORBIDDEN**: Multi-paragraph explanations, nested sub-bullets, file/line dumps, or verbose implementation essays.
- **Template**:
  ```markdown
  ## [vX.Y.Z] - YYYY-MM-DD

  [English](#en-vXYZ) · [简体中文](#zh-vXYZ)

  ---

  <a id="en-vXYZ"></a>

  ### 🌍 English

  - Short one-line summary of change 1.
  - Short one-line summary of change 2.

  ---

  <a id="zh-vXYZ"></a>

  ### 🇨🇳 简体中文

  - 变更 1 的单行简明概括。
  - 变更 2 的单行简明概括。
  ```

### 4. Full Pre-Release Local Gates
Run and pass every gate with **0 warnings / 0 errors** before committing:
1. `cargo fmt --all -- --check`
2. `cargo clippy --all-targets -- -D warnings`
3. `cargo test` (65+ tests in single-binary `tests/integration.rs`)
4. `cargo package --locked --no-verify --allow-dirty --list` (verify `.cargo/`, `.github/`, `deny.toml` stay excluded and package size stays well under 10 MB)
5. `cd gallery && nsh check && nsh test` (4 parallel `App.*.test.tsx` suites, 10/10 pass)
6. `cd docs && bun run docs:build`

### 5. GPG-Signed Commit, Annotated Tag & Push
All release commits and tags **MUST** be GPG-signed (`-S` / `-s`, key `EEB138998E062E73A2ACB4E08526CFFFFF7F8526`):
1. Stage tracked release files and commit with Conventional Commit title:
   `git commit -S -m "chore(release): bump version to vX.Y.Z"`
2. Verify signature (`git log -1 --show-signature`), then push `main` first:
   `git push origin main`
3. Create and push GPG-signed annotated tag `vX.Y.Z`:
   `git tag -s vX.Y.Z -m "Release vX.Y.Z"`
   `git push origin vX.Y.Z`

### 6. CI / Docs / Release Pipeline Monitoring & Final Handoff
- Poll GitHub Actions via REST API (`curl.exe` + `git config --get http.proxy` + in-memory `git credential fill` token; `gh` CLI is not installed on this machine):
  1. Confirm `CI` (`ci.yml`) and `Build VitePress Docs & Web Demo` (`docs.yml`) reach `completed / success`.
  2. Monitor `Transparent Multi-Platform Release` (`release.yml`) until all 10 platform build jobs (`windows` x64/arm64, `linux` x64/arm64, `macos` aarch64/x86_64, `ios`, `android` 4 signed APKs, `web`) succeed and the final `publish` job enters **`waiting`** (pending `environment: release` manual approval).
- Report back concisely with:
  - Direct **1-click GitHub Release & `crates.io` OIDC approval URL** (`https://github.com/ShintoKosei/nsh-miuix/actions/runs/<run_id>`).
  - Live Web Demo URL (`https://nsh-miuix.8526.nl/demo/`) and commit/tag SHAs.
