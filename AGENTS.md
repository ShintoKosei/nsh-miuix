# Working on `nsh-miuix`

`nsh-miuix` is a Miuix / HyperOS-style component library for Native Shell (NSH),
implemented once in Rust as an `nshm` native module (`#[native_module("nsh-miuix")]`)
for both TSX and Rust apps.

## nsh-miuix Animation Migration Protocol (Supreme Rule)

You are responsible for migrating Compose Miuix (`.reference/miuix`) animations and
interactions 1:1 to Native Shell Rust (`nsh-core 0.9.0`).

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
Verify against the locked `nsh-core 0.9.0` source and `src/foundation/motion.rs`:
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
   - **Scenario A (Rust `src/` internal logic only, no public `Props`/`Event` signature change)**: run ONLY 1 root command: `cargo test --lib <unit_test_name>` or `cargo test --test <single_file> <test_name>`. **FORBIDDEN** in the same turn: `nsh check`, `nsh build`, or `nsh test`.
   - **Scenario B (`gallery/` TSX only, no `src/` Rust edits)**: run ONLY `nsh test --filter "<test_name>"` inside `gallery/` (or `tsc --noEmit` for pure type checks). **FORBIDDEN**: any `cargo` command.
   - **Scenario C (Changed public Rust `Props`/`Event` AND updated `gallery/` TSX together)**: run ONLY `nsh test --filter "<test_name>"` inside `gallery/` (it incrementally compiles Rust in the single `.nsh/rust` track and executes the target TSX test, skipping non-incremental `nsh check`/`nsh build` and duplicate root `cargo test`).
2. **No Live Windows Launches / Screenshot Polling by Default**:
   - Unless the user **explicitly requests** screenshots or a live Windows check, **NEVER** start `nsh run --target windows`, `nsh dev`, or poll `desktop_list_windows`. Live visual/interactive acceptance is performed locally by the user; the agent verifies through Headless tests.
3. **Routine Edits — Targeted Incremental Verification** (Full 6-Gate Suite only on explicit pre-release request):
   - Add `cargo test --test tokens` only when tokens change; skip redundant 8-binary `cargo check --all-targets` and unfiltered full `cargo test` during routine work.
   - **Full 6-Gate Suite** (`cargo fmt --check`, `cargo check --all-targets`, `cargo test`; `gallery/`: `nsh check`, `nsh build`, `nsh test -v`): execute **ONLY** when the user explicitly requests a pre-release full regression ("发版前全量回归 / Pre-release full gate").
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
   `NSH_MIUIX_WRITE=1 cargo test --test tokens` whenever tokens change.

## Verified NSH 0.9.0 Toolchain & API Rules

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
3. **`Headless::set_environment` signature**: In `nsh-testing 0.9.0`, call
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
    `#[component]`**: In `nsh-core 0.9.0`, when a component places its own
    `Prop<Option<Slot>>` (`props.start_action.place(...)`) as a **direct**
    `.child(...)` of a nested component (e.g. `base_button()`), `nsh-core`
    partitions slot nodes among the nested component's children and attempts to
    insert the slot into the nested component, emitting
    `warn js the component has no slot 'startAction'`. Always wrap the row
    contents in a plain `view().child(props.start_action.place(...))` before
    passing it to `.child(...)` of `base_button()` / `base_switch()` / etc.
11. **Split `#[native_module]` registrations (`nsh-macros 0.9.0`)**: Write each
    `r.assets(...)`, `r.register::<T>()`, and `r.module::<M>()` as an
    independent semicolon statement in `src/lib.rs` so `nsh-macros 0.9.0`
    (`__nsh_native_module_split`) can split compilation cleanly.
12. **Verified NSH 0.9.0 Motion, `Spring`, `Presence` & `LayoutTransition` APIs**:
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
      In `nsh-core 0.9.0`, `style_when` sets CSS `class_props.pointer_events`, which
      cascades `node.class_pointer = PointerEvents::None` onto reusable child subtrees
      (such as TSX `props.children` inside `TabPane`/`Presence`). If the wrapper unmounts
      on the same tick that the condition clears, `class_pointer` remains permanently
      poisoned on remounted children — freezing ALL clicks and scrolling! ALWAYS bind
      direct `.pointer_events(move || if cond() { PointerEvents::None } else { PointerEvents::Auto })`
      so only the wrapper's own `props.pointer_events` toggles with zero child cascade.
    - **Always put `.inset_0()` on full-window `overlay()` hosts**: A bare `overlay()`
      containing only `.absolute()` children resolves its backdrop scrim to `0×0` px,
      breaking outside-click dismissal.

## Verification Commands

- Routine single-track verification (default):
  - Scenario A (Rust `src/` internals only): `cargo test --lib <test>` or `cargo test --test <file> <test>` (no `nsh` commands)
  - Scenario B (`gallery/` TSX only): `nsh test --filter "<test>"` or `tsc --noEmit` (no `cargo` commands)
  - Scenario C (Public Rust `Props`/`Event` + `gallery/` TSX): `nsh test --filter "<test>"` only (skip `nsh check`, `nsh build`, and root `cargo test`)
- Pre-release full 6-gate regression (only when explicitly requested):
  - Rust crate (at repo root): `cargo fmt --check`, `cargo check --all-targets`, `cargo test`
  - Showcase app (in `gallery/`): `nsh check`, `nsh build`, `nsh test -v`
