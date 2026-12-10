# Physics Motion & Blur

Every transition in `nsh-miuix` is centralized in `src/foundation/motion.rs` and matches upstream `compose-miuix-ui/miuix` spring physics, real optical blur, and scroll dynamics 1:1.

## Closed-Form Folme & Compose Springs

Upstream Miuix expresses springs in two forms, both converted analytically to native NSH `Spring` parameters with full mid-flight velocity preservation on interruption:

- **Folme spring (`folme_spring(damping_ratio, response_sec)`)**:
  `ω = 2π / r`, `k = ω²`, `c = 2 · d · ω` — mapped directly to `Spring::new(response_sec * 1000.0).damping_ratio(damping_ratio)`.
- **Compose spring (`compose_spring(damping_ratio, stiffness)`)**:
  Mapped directly to `Spring::from_stiffness(stiffness).damping_ratio(damping_ratio)`.

### Core `MotionTokens` Reference

| Interaction | Upstream Spec | Helper |
| :--- | :--- | :--- |
| `NavStack` Push / Pop | `folme(0.96, 0.34)` / `folme(0.98, 0.30)` | `nav_push()`, `nav_pop()` |
| `TabDeck` Horizontal Pager | `spring(0.90, 322.2)` | `tab_page()` |
| `GlassNavigationBar` Liquid Pill | Lead `folme(0.70, 0.40)` · Trail `folme(0.75, 0.50)` | `glass_indicator_lead()`, `glass_indicator_trail()` |
| `Switch` Thumb / Press Bloom | `folme(0.60, 0.346)` / `spring(0.60, 987.0)` | `switch_thumb()`, `switch_thumb_scale()` |
| `Slider` Drag / Magnetic Settle | `spring(0.90, 1755.0)` / `spring(0.96, 322.0)` | `slider_drag()`, `slider_settle()` |
| `Card` Sink / Tilt Press | `spring(0.80, 600.0)` / `spring(0.60, 400.0)` | `press_sink()`, `press_tilt()` |
| `GlassDropdownPopup` Arc Open/Close | `folme(0.80, 0.35)` / `folme(0.80, 0.22)` | `popup_arc_open()`, `popup_arc_close()` |
| `GlassTransformPopup` Control Morph | `folme(0.80, 0.40)` / `folme(0.80, 0.28)` | `popup_transform_open()`, `popup_transform_close()` |
| `OverScroll` Elastic Return | `spring(1.0, 246.74)` (`T = 0.4s`) | `overscroll_return()` |

## Real Element-Own Gaussian Blur

Anchored OS4 popups (`DropdownMenu`, `DropdownPreference`, and `SpinnerPreference` Popup mode) share one unified native `GlassTransformPopup` implementation:

- Bounds and corner-radius grow continuously out of the triggering control (`clip bounds` morph, never a rigid uniform box scale).
- Element content applies real Direct2D / GPU element-own Gaussian blur (`Styled::blur(px(r))`) driven only during the `200ms–350ms` transition window and removed completely at rest (zero idle overhead, zero transparent `backdrop_blur` veil ghosting).
- Exiting portals stay mounted via `Presence` until the exit animation settles before unmounting.

## `ScrollArea` Dynamics & Zero-Bridge `ScrollSync`

- **Dynamic `SlideAndFade` Scrollbar**: Thin idle track widens smoothly on hover/drag and fades out cleanly when stationary; hidden automatically when content fits the viewport.
- **Elastic `OverScroll` & Desktop Gesture Scroll**: Vertical boundary damping (`overscroll_damped`) with smooth desktop mouse-wheel gliding and optional pointer drag-to-scroll + momentum fling (`ThemeScope.enableGestureScroll`).
- **Zero-Bridge `ScrollSync`**: Wraps a `TopAppBar` and sibling `ScrollArea` so scroll offsets couple directly inside Rust on the UI thread without re-rendering TSX.

## Reduced Motion & Zero-Wake Background Suspension

- Every helper inspects `reduce_motion()`, collapsing spring travel cleanly when the OS requests reduced motion.
- Continuous effects (`BgEffectSurface`, `ProgressIndicator`, spinning `Icon`) subscribe to `PageActiveContext` provided by `NavStack` and `TabPane`, immediately suspending their frame drivers whenever a tab or route moves off-screen.
