# Component Conventions (`nsh-miuix`)

## Architectural Rules

1. **One Rust implementation for TSX and Rust.** Every component lives in `src/components/<name>.rs`, is re-exported from `src/lib.rs`, and is registered as a standalone statement inside `#[native_module("nsh-miuix")]` (enabling `nsh-macros 0.10.1` per-component split registration and automatic `.d.ts` generation).
2. **Wrap `nsh-base` for accessible behavior.** Interactive controls wrap their `nsh_base` counterpart (`button`, `switch`, `checkbox`, `radio_group`/`radio`, `tabs`/`tab`, `slider`, `select`, `dialog`, `sheet`, `toast`, `scrollbar`, `tooltip`, `popover`) and `nsh_core::element::input` for keyboard navigation, focus management, Escape/outside-press dismissal, and ARIA/UIA roles.
3. **Zero hardcoded color literals.** All colors, radii, spacing, and typography sizes resolve reactively through `crate::theme::theme()` tokens declared via `tokens!`.
4. **Portal `ThemeScope` inheritance.** Overlays (`Dialog`, `BottomSheet`, `DropdownMenu`, `DropdownPreference`, `SpinnerPreference`) capture the enclosing scope via `capture_scope()` and re-provide it inside their portal so subtree light/dark overrides, Monet palettes, and density scale stay synchronized.
5. **Single source of truth for icons.** All 580 variable symbol outlines live in Rust (`src/foundation/symbol_data.rs`) and export to TSX via `Icons.names()` and `Icons.category(name)`.

## Critical NSH 0.10 Engineering Safeguards

- **Never put `pointer_events` inside `.style_when(...)`**: Setting `pointer_events(PointerEvents::None)` inside `style_when` mutates CSS `class_props.pointer_events`, which cascades `class_pointer` down onto reusable child subtrees. Always bind direct `.pointer_events(move || if cond() { PointerEvents::None } else { PointerEvents::Auto })` on the wrapper view itself.
- **Always put `.inset_0()` on full-window `overlay()` hosts**: A bare `overlay()` containing only `.absolute()` children collapses its hit box to `0×0`, breaking outside-click dismissal.
- **Wrap nested component `Slot` placements**: Wrap `props.start_action.place(...)` in a plain `view().child(...)` before passing it as a `.child(...)` of a nested `#[component]` (`base_button()`, `base_switch()`) so slot partitioning never warns.

## Miuix Visual & Interaction Guidelines

- **Grouped Cards (`Card`)**: `16px` corner radius (`radius-lg`) with `overflow_hidden()` so nested preference rows and press washes never bleed outside rounded corners.
- **Preferences Family**: `SwitchPreference`, `CheckboxPreference`, and `RadioButtonPreference` treat the entire row as a single accessible hit target; `disabled` blocks presses across the full row.
- **HyperOS Controls**:
  - `Switch`: plump capsule (`49×28px`) with white circular thumb and spring press bloom.
  - `Slider`: thick capsule rail (`28px` height) with `primary` active fill and magnetic `keyPoints`.
  - `TextField`: soft borderless fill (`secondary-container`) transitioning to a `primary` focus border (or `error` on validation failure).
- **Motion & Accessibility**: Press feedback honors `reduce_motion()`; decorative elements (`HorizontalDivider`) are hidden from screen readers (`accessible(false)`, `accessibility_elements_hidden(true)`).

## Headless-First Verification Workflow

All geometry `Bounds`, mid-flight spring trajectories (`t = 40ms / 80ms / 150ms`), gesture arbitration (`HorizontalControlLock`), 7-state lifecycles (`Initial / Enter / Exit / Reverse / Rapid Toggle / Interrupted / Unmount`), and idle zero-wake checks (`Headless::work_counts()`) are verified in milliseconds using `nsh_testing::Headless` + `Clock::manual()`:

```sh
# Fast targeted single-test iteration (< 2s)
cargo test --test motion final_polish_

# Full release verification gates
cargo fmt --check
cargo check --all-targets
cargo test
cd gallery && nsh check && nsh build && nsh test -v
```
