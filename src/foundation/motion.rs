//! Miuix / HyperOS native physical motion tokens and controllers built on
//! NSH 0.8.1's `AnimatedValue`, `Spring`, `KeyframeTiming`, and `LayoutTransition`.
//!
//! All spring parameters (`dampingRatio`, `stiffness`, `response`) and easing
//! curves are aligned 1:1 with official `compose-miuix-ui/miuix` Kotlin sources
//! (`MiuixEasing.kt`, `GlassMotion.kt`, `NavDriver.kt`, `PressFeedback.kt`,
//! `TopAppBar.kt`, `TextField.kt`, `Switch.kt`, `Slider.kt`, `NumberPicker.kt`,
//! `DialogMotion.kt`, `SheetMotion.kt`, `ListPopupLayout.kt`, `Tooltip.kt`,
//! `Snackbar.kt`).
//!
//! Every helper honors `reduce_motion()`, collapsing animations cleanly when
//! the user prefers reduced motion.

use std::{f32::consts::TAU, rc::Rc, time::Duration};

use nsh_core::{
    element::{
        AnimatedValue, Keyframe, KeyframeTiming, LayoutTransition, Spawned, Spring,
        StyleRefinement, animated_value,
    },
    prelude::*,
};

use crate::theme::{Theme, seeds::DURATION};

/// Reactive page-active context provided by `NavStack` and `TabPane`.
/// Infinite animation loops (`BgEffectSurface`, `ProgressIndicator`, spinning `Icon`)
/// read this context so off-screen or covered pages immediately suspend their
/// `FrameDriver` / `next_frame()` loops with zero background GPU/CPU work.
#[derive(Clone, Copy)]
pub(crate) struct PageActiveContext(pub Memo<bool>);

/// Reactive context provided by [`crate::NavStack`] indicating that an enclosing
/// navigation stack is actively pushing, popping, or being swiped/back-dragged.
/// Android `TopAppBar` reads this to temporarily swap offscreen `backdrop_blur`
/// sampling for a lightweight `SURFACE` gradient during the ~300ms transition.
#[derive(Clone, Copy)]
pub(crate) struct NavTransitioningContext(pub Memo<bool>);

/// Miuix `FastOutSlowInEasing` (`cubic-bezier(0.4, 0, 0.2, 1)`).
pub const EASE_STANDARD: Easing = Easing::Bezier(0.4, 0.0, 0.2, 1.0);
/// Smooth deceleration curve approximating Miuix `DecelerateEasing(1.5)` via cubic-Bezier.
///
/// Engine boundary (`nsh-core 0.8.1`): `Easing` does not support custom polynomial/trig closures,
/// so `DecelerateEasing`, `AccelerateEasing`, and `SinOutEasing` use matched cubic-Bezier curves.
pub const EASE_DECELERATE: Easing = Easing::Bezier(0.16, 1.0, 0.3, 1.0);
/// Smooth acceleration curve approximating Miuix `AccelerateEasing(1.5)` for glass dim exit.
pub const EASE_ACCELERATE: Easing = Easing::Bezier(0.4, 0.0, 1.0, 1.0);
/// Gentle sine-out curve approximating Miuix `SinOutEasing` (`sin(t * π / 2)`).
pub const EASE_SIN_OUT: Easing = Easing::Bezier(0.37, 0.0, 0.63, 1.0);
/// Navigation content tint easing (`GlassMotion.navContent`: `CubicBezier(0.33, 0, 0.67, 1)`).
pub const EASE_NAV_CONTENT: Easing = Easing::Bezier(0.33, 0.0, 0.67, 1.0);
/// Android AOSP `FastOutExtraSlowIn` curve (`CrossActivityTransition.kt`: `CubicBezier(0.05, 0.7, 0.1, 1.0)`).
pub const EASE_FAST_OUT_EXTRA_SLOW_IN: Easing = Easing::Bezier(0.05, 0.7, 0.1, 1.0);

/// Converts Miuix `folmeSpring(dampingRatio, responseSeconds)` (`MiuixEasing.kt:19-27`)
/// to an exact NSH physics [`Spring`] (`ω = 2π / r`, `k = ω²`, `c = 2·d·ω`).
#[inline]
pub fn folme_spring(damping_ratio: f32, response_sec: f32) -> Spring {
    Spring::new(response_sec * 1000.0).damping_ratio(damping_ratio)
}

/// Converts Compose `spring(dampingRatio, stiffness)` to an exact NSH physics [`Spring`].
#[inline]
pub fn compose_spring(damping_ratio: f32, stiffness: f32) -> Spring {
    Spring::from_stiffness(stiffness).damping_ratio(damping_ratio)
}

/// Centralized Miuix / HyperOS OS4 spring and duration tokens (1:1 with `.reference/miuix`).
pub struct MotionTokens;

impl MotionTokens {
    // ── 1. Page Transitions & Responsive Navigation Shell ────────────────────

    /// Secondary subpage Push/Pop slide & parallax spring (`NavDriver.kt` / `NavSettleEasing`:
    /// critically damped `d=0.96, r=0.34s`, crisp zero-bounce arrival).
    pub fn nav_push() -> Spring {
        folme_spring(0.96, 0.34)
    }

    /// Secondary subpage Pop exit spring (`d=0.98, r=0.30s`).
    pub fn nav_pop() -> Spring {
        folme_spring(0.98, 0.30)
    }

    /// Top-level 5-Tab switch spring (`PagerGestureUtils.kt:84`: `d=0.90, k=322.2`).
    pub fn tab_page() -> Spring {
        compose_spring(0.90, 322.2)
    }

    /// `NavigationRail` collapse/expand spring (`NavigationRail.kt:197`: `folmeSpring(1.0, 0.35)`).
    pub fn rail_expand() -> Spring {
        folme_spring(1.0, 0.35)
    }

    /// `GlassNavigationRail` collapse X flight spring (`GlassNavigationRail.kt`: `spring(0.80, 200.0)`).
    pub fn rail_panel_x_collapse() -> Spring {
        compose_spring(0.80, 200.0)
    }

    /// `GlassNavigationRail` expand height spring (`GlassNavigationRail.kt`: `spring(0.83, 220.0)`).
    pub fn rail_panel_h_expand() -> Spring {
        compose_spring(0.83, 220.0)
    }

    /// `GlassNavigationRail` collapse height spring (`GlassNavigationRail.kt`: `spring(0.97, 462.25)`).
    pub fn rail_panel_h_collapse() -> Spring {
        compose_spring(0.97, 462.25)
    }

    /// `GlassNavigationRail` staggered primary row spring (`GlassNavigationRail.kt`: `d = 0.97`,
    /// `f = (expanded ? 26.75 : 21.5) / (1 + 0.03 * i)`, `k = f²`).
    pub fn rail_row_stagger(index: u32, expanded: bool) -> Spring {
        let base = if expanded { 26.75_f32 } else { 21.5_f32 };
        let f = base / (1.0 + 0.03 * (index.min(8) as f32));
        compose_spring(0.97, f * f)
    }

    /// `GlassNavigationBar` responsive show/hide spring (`GlassMotion.kt:81`: `folmeSpring(1.0, 0.30)`).
    pub fn nav_bar_show_hide() -> Spring {
        folme_spring(1.0, 0.30)
    }

    // ── 2. Liquid Capsule Indicators (`GlassNavigationBar` / `Rail` / `TabRow`) ─

    /// Liquid capsule indicator leading edge (`GlassMotion.kt:53`: `folmeSpring(0.70, 0.40)`).
    pub fn glass_indicator_lead() -> Spring {
        folme_spring(0.70, 0.40)
    }

    /// Liquid capsule indicator trailing edge (`GlassMotion.kt:54`: `folmeSpring(0.75, 0.50)`).
    pub fn glass_indicator_trail() -> Spring {
        folme_spring(0.75, 0.50)
    }

    /// Same-tab drag follow spring (`GlassMotion.kt:navDragFollow`: `folmeSpring(1.0, 0.15)`).
    pub fn nav_drag_follow() -> Spring {
        folme_spring(1.0, 0.15)
    }

    /// Liquid indicator slide `LayoutTransition` for `View::follow`.
    pub fn nav_indicator_transition() -> LayoutTransition {
        LayoutTransition::spring(folme_spring(0.78, 0.36))
    }

    /// `TabRow` sliding pill `LayoutTransition` (`TabRow.kt` + OS4 liquid response).
    pub fn tab_indicator_transition() -> LayoutTransition {
        LayoutTransition::spring(folme_spring(0.82, 0.32))
    }

    /// Liquid pill press bloom (`GlassMotion.kt:pressDown` `folmeSpring(0.99, 0.15)`).
    pub fn glass_press_down() -> Spring {
        folme_spring(0.99, 0.15)
    }

    /// Liquid pill release rebound (`GlassMotion.kt:pressUp` `folmeSpring(0.99, 0.30)`).
    pub fn glass_press_up() -> Spring {
        folme_spring(0.99, 0.30)
    }

    // ── 3. TopAppBar & GlassTopAppBar ────────────────────────────────────────

    /// Damped scroll-wheel follower (`folmeSpring(1.0, 0.14)` smooths discrete Windows wheel ticks).
    pub fn top_bar_scroll_follow() -> Spring {
        folme_spring(1.0, 0.14)
    }

    /// Half-collapsed settle snap (`TopAppBar.kt:269`: `spring(1.0, 2500.0)`).
    pub fn top_bar_snap() -> Spring {
        compose_spring(1.0, 2500.0)
    }

    /// Small title enter spring past 1/3 collapse (`TopAppBar.kt:755`: `folmeSpring(1.0, 0.30)`).
    pub fn top_bar_small_title_show() -> Spring {
        folme_spring(1.0, 0.30)
    }

    /// Small title exit spring below 1/3 collapse (`TopAppBar.kt:756`: `folmeSpring(1.0, 0.15)`).
    pub fn top_bar_small_title_hide() -> Spring {
        folme_spring(1.0, 0.15)
    }

    // ── 4. TextField, SearchBar & Collapsible ────────────────────────────────

    /// `TextField` floating label & focus border (`TextField.kt:413`: `spring(1.0, 1500.0)`).
    pub fn text_field() -> Spring {
        compose_spring(1.0, 1500.0)
    }

    /// `SearchBar` Cancel slide & input contraction (`SearchBar.kt:105` / `GlassSearchOverlay.kt`).
    pub fn search_bar() -> Spring {
        folme_spring(0.96, 0.32)
    }

    /// `Collapsible` expand/collapse (`SwitchSection.kt:91`: `spring(1.0, 400.0)`).
    pub fn collapsible() -> Spring {
        compose_spring(1.0, 400.0)
    }

    // ── 5. Controls & PressFeedback ──────────────────────────────────────────

    /// `PressFeedback.Sink` (`PressFeedback.kt:119`: `spring(0.80, 600.0)`).
    pub fn press_sink() -> Spring {
        compose_spring(0.80, 600.0)
    }

    /// `PressFeedback.Tilt` (`PressFeedback.kt:168`: `spring(0.60, 400.0)`).
    pub fn press_tilt() -> Spring {
        compose_spring(0.60, 400.0)
    }

    /// `MiuixIndication` touch highlight down (`MiuixIndication.kt:31`: `folmeSpring(0.99, 0.15)`).
    pub fn indication_down() -> Spring {
        folme_spring(0.99, 0.15)
    }

    /// `MiuixIndication` touch highlight release (`MiuixIndication.kt:32`: `folmeSpring(0.99, 0.30)`).
    pub fn indication_up() -> Spring {
        folme_spring(0.99, 0.30)
    }

    /// `MiuixIndication` hover highlight enter (`MiuixIndication.kt:42`: `folmeSpring(1.0, 0.6)`).
    pub fn hover_enter() -> Spring {
        folme_spring(1.0, 0.6)
    }

    /// `MiuixIndication` hover highlight exit (`MiuixIndication.kt:43`: `folmeSpring(0.96, 0.2)`).
    pub fn hover_exit() -> Spring {
        folme_spring(0.96, 0.2)
    }

    /// `OverScroll.kt` vertical elastic return spring (critically damped `T = 0.4s`, `k = (2π/0.4)² ≈ 246.74`).
    pub fn overscroll_return() -> Spring {
        compose_spring(1.0, 246.74)
    }

    /// `OverScroll.kt` high-velocity return spring (`T = 0.55s`, `k ≈ 130.51`).
    pub fn overscroll_return_fast() -> Spring {
        compose_spring(1.0, 130.51)
    }

    /// `Switch` thumb travel (`Switch.kt:104`: `folmeSpring(0.60, 0.346)` with damped overshoot).
    pub fn switch_thumb() -> Spring {
        folme_spring(0.60, 0.346)
    }

    /// `Switch` thumb press scale (`Switch.kt:143`: `spring(0.60, 987.0)`).
    pub fn switch_thumb_scale() -> Spring {
        compose_spring(0.60, 987.0)
    }

    /// `Switch` track color (`Switch.kt:152`: `spring(0.99, 438.6)`).
    pub fn switch_track_color() -> Spring {
        compose_spring(0.99, 438.6)
    }

    /// `Checkbox` circle press bounce (`Checkbox.kt:70`: `spring(0.99, 986.96)`).
    pub fn checkbox_bounce() -> Spring {
        compose_spring(0.99, 986.96)
    }

    /// `Checkbox` mark pop spring.
    pub fn checkbox_mark() -> Spring {
        compose_spring(0.72, 620.0)
    }

    /// `Slider` continuous drag follow (`Slider.kt:133`: `spring(0.90, 1755.0)`).
    pub fn slider_drag() -> Spring {
        compose_spring(0.90, 1755.0)
    }

    /// `Slider` tap / discrete step / keyPoint magnetic snap (`Slider.kt:138`: `spring(0.96, 322.0)`).
    pub fn slider_settle() -> Spring {
        compose_spring(0.96, 322.0)
    }

    /// `Slider` thumb press scale (`Slider.kt:142`: `spring(0.60, 987.0)`).
    pub fn slider_thumb_scale() -> Spring {
        compose_spring(0.60, 987.0)
    }

    /// `NumberPicker` wheel settle snap (`NumberPicker.kt:216`: `spring(1.0, 400.0)`).
    pub fn wheel_snap() -> Spring {
        compose_spring(1.0, 400.0)
    }

    // ── 6. Overlays (Popup, Dialog, BottomSheet, Tooltip, Snackbar) ──────────

    /// `GlassMotion.default` (`GlassMotion.kt:85`: `folmeSpring(0.95, 0.35)` — anchor blur/fade & secondary).
    pub fn glass_default() -> Spring {
        folme_spring(0.95, 0.35)
    }

    /// `GlassDropdownPopup` enter arc size (`GlassMotion.kt:305`: `folmeSpring(0.80, 0.35)`).
    pub fn popup_arc_open() -> Spring {
        folme_spring(0.80, 0.35)
    }

    /// `GlassDropdownPopup` exit arc size (`GlassMotion.kt:306`: `folmeSpring(0.80, 0.22)`).
    pub fn popup_arc_close() -> Spring {
        folme_spring(0.80, 0.22)
    }

    /// `GlassTransformPopup` control-morph open (`GlassMotion.kt:225`: `folmeSpring(0.80, 0.40)`).
    pub fn popup_transform_open() -> Spring {
        folme_spring(0.80, 0.40)
    }

    /// `GlassTransformPopup` control-morph close (`GlassMotion.kt:226`: `folmeSpring(0.80, 0.28)`).
    pub fn popup_transform_close() -> Spring {
        folme_spring(0.80, 0.28)
    }

    /// `ListPopup` / `GlassPopup` enter (`ListPopupLayout.kt:111` / `GlassPopup.kt:233`: `folmeSpring(0.82, 0.33)`).
    pub fn popup_enter() -> Spring {
        folme_spring(0.82, 0.33)
    }

    /// `GlassPopup` exit (`GlassMotion.kt`: `folmeSpring(0.95, 0.20)`).
    pub fn popup_exit() -> Spring {
        folme_spring(0.95, 0.20)
    }

    /// `GlassTransformPopup` anchor closing rebound (`GlassTransformPopup.kt:801`: `folmeSpring(0.80, 0.28)`).
    pub fn popup_anchor_rebound() -> Spring {
        folme_spring(0.80, 0.28)
    }

    /// `GlassSecondaryPopup` in-place cascading submenu enter (`folmeSpring(0.95, 0.35)`).
    pub fn submenu_enter() -> Spring {
        folme_spring(0.95, 0.35)
    }

    /// `GlassSecondaryPopup` in-place cascading submenu exit (`folmeSpring(0.95, 0.20)`).
    pub fn submenu_exit() -> Spring {
        folme_spring(0.95, 0.20)
    }

    /// `CascadingPopupDefaults.arrowSpring` enter (`GlassIconDropdownMenu.kt`: `folmeSpring(0.95, 0.20)`).
    pub fn submenu_arrow_enter() -> Spring {
        folme_spring(0.95, 0.20)
    }

    /// `CascadingPopupDefaults.arrowSpring` exit (`GlassIconDropdownMenu.kt`: `folmeSpring(0.95, 0.30)`).
    pub fn submenu_arrow_exit() -> Spring {
        folme_spring(0.95, 0.30)
    }

    /// Shared-anchor morph preview card enter (`folmeSpring(0.84, 0.34)`).
    pub fn morph_enter() -> Spring {
        folme_spring(0.84, 0.34)
    }

    /// Shared-anchor morph preview card exit back to anchor (`folmeSpring(0.88, 0.28)`).
    pub fn morph_exit() -> Spring {
        folme_spring(0.88, 0.28)
    }

    /// `Dialog` bottom-attached enter (`DialogMotion.kt:76`: `folmeSpring(0.82, 0.30)`).
    pub fn dialog_enter() -> Spring {
        folme_spring(0.82, 0.30)
    }

    /// `Dialog` centered large-screen enter (`DialogMotion.kt:77`: `folmeSpring(0.80, 0.30)`).
    pub fn dialog_enter_centered() -> Spring {
        folme_spring(0.80, 0.30)
    }

    /// OS4 `GlassDialog` bottom-attached enter (`DialogMotion.kt:78`: `folmeSpring(0.84, 0.30)`).
    pub fn dialog_glass_enter_bottom() -> Spring {
        folme_spring(0.84, 0.30)
    }

    /// OS4 `GlassDialog` exit (`DialogMotion.kt:91`: `folmeSpring(0.97, 0.33)`).
    pub fn dialog_glass_exit() -> Spring {
        folme_spring(0.97, 0.33)
    }

    /// `BottomSheet` slide enter/exit (`SheetMotion.kt:47`: `folmeSpring(0.90, 0.38)`).
    pub fn sheet_slide() -> Spring {
        folme_spring(0.90, 0.38)
    }

    /// `Tooltip` enter scale (`Tooltip.kt:260`: `spring(0.82, 362.5)`).
    pub fn tooltip_enter() -> Spring {
        compose_spring(0.82, 362.5)
    }

    /// `Tooltip` exit scale (`Tooltip.kt:261`: `spring(1.0, 1500.0)`).
    pub fn tooltip_exit() -> Spring {
        compose_spring(1.0, 1500.0)
    }

    /// `Snackbar` enter/exit & queue layout shift (`Snackbar.kt:250`: `spring(1.0, 400.0)`).
    pub fn snackbar() -> Spring {
        compose_spring(1.0, 400.0)
    }
}

/// Returns the theme's base transition duration in ms (`0` when `reduce_motion()` is active).
pub fn duration(t: Theme) -> f32 {
    if reduce_motion() {
        0.0
    } else {
        t.number(DURATION)
    }
}

/// Fast interactive feedback duration (`120ms`, matching `MiuixIndication`).
pub fn fast_duration() -> f32 {
    if reduce_motion() { 0.0 } else { 120.0 }
}

/// Applies smooth color transitions (`FastOutSlowInEasing`) for subtle hover/state tinting.
pub fn transition_colors<E: Styled>(el: E, t: Theme) -> E {
    el.transition_colors()
        .duration(move || duration(t))
        .ease_bezier(0.4, 0.0, 0.2, 1.0)
}

/// Miuix `Dialog` enter spring (`DialogMotion.kt:52`).
pub fn dialog_spring() -> Spring {
    MotionTokens::dialog_enter()
}

/// Miuix `BottomSheet` slide spring (`SheetMotion.kt:47`).
pub fn sheet_spring() -> Spring {
    MotionTokens::sheet_slide()
}

/// Miuix `TabRow` sliding indicator spring.
pub fn tab_indicator_transition() -> LayoutTransition {
    MotionTokens::tab_indicator_transition()
}

/// Miuix `Snackbar` enter/exit spring (`Snackbar.kt:250`).
pub fn snackbar_spring() -> Spring {
    MotionTokens::snackbar()
}

/// Miuix `NumberPicker` wheel settle spring (`NumberPicker.kt:216`).
pub fn wheel_spring() -> Spring {
    MotionTokens::wheel_snap()
}

/// Starts a continuous `0° -> 360°` native UI-thread rotation loop on an `AnimatedValue`
/// while `active` is true AND the enclosing page/tab is active (`PageActiveContext`),
/// paused automatically when inactive or when `reduce_motion()` is enabled.
pub(crate) fn spin_angle(active: impl Fn() -> bool + 'static, period_ms: f32) -> AnimatedValue {
    let angle = animated_value(0.0);
    let page_active = use_context::<PageActiveContext>();
    let active = computed(move || active() && page_active.is_none_or(|c| c.0.get()));
    effect(move || {
        let on = active.get();
        let reduced = reduce_motion();
        untracked(|| {
            if on && !reduced {
                angle.set(0.0);
                let _ = angle.keyframes(
                    [Keyframe::new(0.0), Keyframe::new(360.0)],
                    KeyframeTiming::new(period_ms)
                        .easing(Easing::Linear)
                        .infinite(),
                );
            } else {
                angle.stop();
                angle.set(0.0);
            }
        });
    });
    angle
}

#[derive(Clone, Copy)]
enum ExitMode {
    Timing(f32, Easing),
    Spring(Spring),
}

/// Native mount-presence controller keeping exiting nodes mounted in the tree
/// until their `AnimatedValue` exit transition completes (`progress: 0.0 <-> 1.0`).
#[derive(Clone, Copy)]
pub(crate) struct Presence {
    /// True while open OR playing the exit animation.
    pub(crate) mounted: Signal<bool>,
    /// True only while playing the exit animation (use to disable pointer events).
    pub(crate) closing: Signal<bool>,
    /// Driven from `0.0 -> 1.0` on enter and `1.0 -> 0.0` on exit.
    pub(crate) progress: AnimatedValue,
    generation: Stored<u64>,
}

impl Presence {
    /// Spring-entered, timing-exited presence controller tracking `open`.
    pub(crate) fn new(
        open: impl Fn() -> bool + 'static,
        enter_spring: Spring,
        exit_ms: f32,
    ) -> Self {
        Self::build(
            open,
            enter_spring,
            ExitMode::Timing(exit_ms, EASE_DECELERATE),
            None,
        )
    }

    /// Spring-entered, timing-exited presence controller invoking `on_exited` once unmounted.
    pub(crate) fn with_callback(
        open: impl Fn() -> bool + 'static,
        enter_spring: Spring,
        exit_ms: f32,
        on_exited: impl Fn() + 'static,
    ) -> Self {
        Self::build(
            open,
            enter_spring,
            ExitMode::Timing(exit_ms, EASE_DECELERATE),
            Some(Rc::new(on_exited)),
        )
    }

    /// Spring-entered and spring-exited presence controller tracking `open`.
    pub(crate) fn with_springs(
        open: impl Fn() -> bool + 'static,
        enter_spring: Spring,
        exit_spring: Spring,
    ) -> Self {
        Self::build(open, enter_spring, ExitMode::Spring(exit_spring), None)
    }

    fn build(
        open: impl Fn() -> bool + 'static,
        enter_spring: Spring,
        exit_mode: ExitMode,
        on_exited: Option<Rc<dyn Fn()>>,
    ) -> Self {
        let initial = untracked(&open);
        let presence = Self {
            mounted: signal(initial),
            closing: signal(false),
            progress: animated_value(if initial { 1.0 } else { 0.0 }),
            generation: stored(0),
        };
        let open = computed(open);
        effect(move || {
            let is_open = open.get();
            let cb = on_exited.clone();
            untracked(|| presence.follow(is_open, !reduce_motion(), enter_spring, exit_mode, cb));
        });
        presence
    }

    fn follow(
        self,
        open: bool,
        animate: bool,
        enter_spring: Spring,
        exit_mode: ExitMode,
        on_exited: Option<Rc<dyn Fn()>>,
    ) {
        if open {
            let mounted = self.mounted.get_untracked();
            let closing = self.closing.get_untracked();
            if mounted && !closing {
                return;
            }
            self.next_gen();
            if closing {
                self.closing.set(false);
            } else {
                self.progress.set(if animate { 0.0 } else { 1.0 });
                self.mounted.set(true);
            }
            if animate {
                let _ = self.progress.spring(1.0, enter_spring);
            } else {
                self.progress.set(1.0);
            }
        } else if self.mounted.get_untracked() && !self.closing.get_untracked() {
            let generation = self.next_gen();
            let exit_ms = match exit_mode {
                ExitMode::Timing(ms, _) => ms,
                ExitMode::Spring(s) => s.settle_ms().clamp(140.0, 480.0),
            };
            if !animate || exit_ms <= 0.0 {
                self.progress.set(0.0);
                self.mounted.set(false);
                if let Some(cb) = on_exited {
                    cb();
                }
                return;
            }
            self.closing.set(true);
            let finish = {
                let cb = on_exited.clone();
                move || {
                    if self.generation.get() == generation && self.closing.get_untracked() {
                        self.closing.set(false);
                        self.mounted.set(false);
                        if let Some(ref f) = cb {
                            f();
                        }
                    }
                }
            };
            let end = match exit_mode {
                ExitMode::Timing(ms, easing) => self.progress.timing(0.0, ms, easing),
                ExitMode::Spring(s) => self.progress.spring(0.0, s),
            };
            let finish_spawn = finish.clone();
            spawn(async move {
                if end.await {
                    finish_spawn();
                }
            });
            set_timeout(Duration::from_millis(exit_ms as u64 + 32), finish);
        }
    }

    fn next_gen(self) -> u64 {
        let next = self.generation.get().wrapping_add(1);
        self.generation.replace(next);
        next
    }
}

/// Applies the exact anchor-corner `TransformOrigin` matching `(placement, align)`
/// (`ListPopupLayout.kt:150`: popup scales out of the corner touching its anchor).
pub(crate) fn apply_popup_origin(
    s: StyleRefinement,
    placement: Placement,
    align: Align,
) -> StyleRefinement {
    match (placement, align) {
        (Placement::Bottom, Align::Start) => s.origin_top_left(),
        (Placement::Bottom, Align::Center) => s.origin_top(),
        (Placement::Bottom, Align::End) => s.origin_top_right(),
        (Placement::Top, Align::Start) => s.origin_bottom_left(),
        (Placement::Top, Align::Center) => s.origin_bottom(),
        (Placement::Top, Align::End) => s.origin_bottom_right(),
        (Placement::Left, _) => s.origin_right(),
        (Placement::Right, _) => s.origin_left(),
    }
}

/// Typed `StyleRefinement` for popup/tooltip starting & ending hidden states (replaces legacy
/// `popup_starting_class` strings; anchors scaling & arc trajectory to the exact trigger corner).
pub(crate) fn popup_hidden_style(
    s: StyleRefinement,
    placement: Placement,
    align: Align,
    start_scale: f32,
) -> StyleRefinement {
    if reduce_motion() {
        return s;
    }
    let s = apply_popup_origin(s.opacity(0.0_f32).scale(start_scale), placement, align);
    let s = match align {
        Align::End => s.translate_x(px(12.0)),
        Align::Start => s.translate_x(px(-12.0)),
        Align::Center => s,
    };
    match placement {
        Placement::Bottom => s.translate_y(px(-10.0)),
        Placement::Top => s.translate_y(px(10.0)),
        Placement::Right => s.translate_x(px(-10.0)),
        Placement::Left => s.translate_x(px(10.0)),
    }
}

/// Typed `StyleRefinement` applying corner `TransformOrigin` + native `ease_spring` curve onto a popup panel.
pub(crate) fn popup_motion_style(
    s: StyleRefinement,
    placement: Placement,
    align: Align,
    spring: Spring,
) -> StyleRefinement {
    let base = apply_popup_origin(s, placement, align);
    if reduce_motion() {
        base
    } else {
        base.transition_all().ease_spring(spring)
    }
}

// ── Frame-Driven Exact Physics & Real Element-Own Blur Engine ────────────────
//
// `nsh-core 0.8.1`'s UI-thread `AnimatedValue` cannot drive `Styled::blur`,
// `w/h/left/top`, `rounded`, or coupled aspect-ratio equations (e.g.
// `GlassDropdownPopup` quadratic height `h = w * lerp(0.20, endH/endW, p)`).
// `FrameDriver` steps exact closed-form damped harmonic oscillators (`SpringChannel`)
// and cubic-Bezier timers (`TimingChannel`) via self-terminating `next_frame()`
// tasks: 60/120fps on live Windows, deterministic under `Clock::manual` in
// `Headless`, seamless velocity preservation on mid-flight interruption, auto-cancel
// on component unmount, and 0 wakeups / 0 Direct2D offscreen layers at rest.

/// Exact Skia `SkBlurMask::ConvertRadiusToSigma` mapping (`radius -> D2D sigma`)
/// matching Compose `BlurEffect(radius)` optical spread on Windows Direct2D.
#[inline]
pub(crate) fn compose_blur_to_d2d_sigma(compose_radius_pt: f32) -> f32 {
    if compose_radius_pt <= 0.05 {
        0.0
    } else {
        compose_radius_pt * 0.57735
    }
}

/// Applies real element-own Direct2D Gaussian blur (`Styled::blur`) when `sigma_pt > 0.08`,
/// omitting the filter completely at rest so `nsh-platform-windows` bypasses `ID2D1CommandList`.
#[inline]
pub(crate) fn apply_element_blur(s: StyleRefinement, sigma_pt: f32) -> StyleRefinement {
    if sigma_pt > 0.08 {
        s.blur(px(sigma_pt))
    } else {
        s
    }
}

/// Evaluates a unit cubic-Bezier curve `(x1, y1, x2, y2)` at normalized time `t in 0..=1`.
pub(crate) fn eval_cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let sample_x = |u: f32| {
        let inv = 1.0 - u;
        3.0 * inv * inv * u * x1 + 3.0 * inv * u * u * x2 + u * u * u
    };
    let sample_dx = |u: f32| {
        let inv = 1.0 - u;
        3.0 * inv * inv * x1 + 6.0 * inv * u * (x2 - x1) + 3.0 * u * u * (1.0 - x2)
    };
    let sample_y = |u: f32| {
        let inv = 1.0 - u;
        3.0 * inv * inv * u * y1 + 3.0 * inv * u * u * y2 + u * u * u
    };
    let mut u = t;
    for _ in 0..6 {
        let err = sample_x(u) - t;
        if err.abs() < 1e-6 {
            return sample_y(u);
        }
        let dx = sample_dx(u);
        if dx.abs() < 1e-6 {
            break;
        }
        u = (u - err / dx).clamp(0.0, 1.0);
    }
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..12 {
        let mid = 0.5 * (lo + hi);
        let x = sample_x(mid);
        if (x - t).abs() < 1e-6 {
            return sample_y(mid);
        }
        if x < t {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    sample_y(0.5 * (lo + hi))
}

/// Evaluates an `nsh_core::prelude::Easing` curve at normalized time `t in 0..=1`.
pub(crate) fn eval_easing(easing: Easing, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    match easing {
        Easing::Linear => t,
        Easing::EaseIn => eval_cubic_bezier(0.42, 0.0, 1.0, 1.0, t),
        Easing::EaseOut => eval_cubic_bezier(0.0, 0.0, 0.58, 1.0, t),
        Easing::EaseInOut => eval_cubic_bezier(0.42, 0.0, 0.58, 1.0, t),
        Easing::Bezier(x1, y1, x2, y2) => eval_cubic_bezier(x1, y1, x2, y2, t),
        _ => t,
    }
}

/// Physical spring specification (`damping_ratio`, `stiffness`) matching Compose / Folme springs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringSpec {
    /// Damping ratio (`1.0` critical, `< 1.0` underdamped, `> 1.0` overdamped).
    pub damping_ratio: f32,
    /// Spring stiffness `k = (2π / response)²`.
    pub stiffness: f32,
}

impl SpringSpec {
    /// Exact `folmeSpring(dampingRatio, responseSec)` (`MiuixEasing.kt:19-27`): `k = (2π / r)²`.
    #[inline]
    pub fn folme(damping_ratio: f32, response_sec: f32) -> Self {
        let omega = TAU / response_sec.max(0.001);
        Self {
            damping_ratio: damping_ratio.max(0.05),
            stiffness: omega * omega,
        }
    }

    /// Exact Compose `spring(dampingRatio, stiffness)`.
    #[inline]
    pub const fn compose(damping_ratio: f32, stiffness: f32) -> Self {
        Self {
            damping_ratio,
            stiffness,
        }
    }
}

/// 1D closed-form damped harmonic oscillator preserving exact `(value, velocity)`
/// across arbitrary mid-flight retargets, reversals, and variable refresh rates.
#[derive(Debug, Clone, Copy)]
pub struct SpringChannel {
    /// Current position.
    pub value: f32,
    /// Current instantaneous velocity (units/sec).
    pub velocity: f32,
    /// Target resting position.
    pub target: f32,
    /// Active spring physics specification.
    pub spec: SpringSpec,
    /// Displacement threshold for settling.
    pub threshold: f32,
    /// True while actively stepping toward `target`.
    pub active: bool,
}

impl SpringChannel {
    /// Creates a settled spring channel at `initial`.
    pub fn settled(initial: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
            spec: SpringSpec::folme(0.95, 0.35),
            threshold: 0.001,
            active: false,
        }
    }

    /// Sets the displacement settle threshold.
    pub fn with_threshold(mut self, threshold: f32) -> Self {
        self.threshold = threshold.max(1e-5);
        self
    }

    /// Immediately snaps position to `value` with zero velocity.
    pub fn snap(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
        self.active = false;
    }

    /// Retargets this spring while preserving instantaneous `(value, velocity)`.
    pub fn set_target(&mut self, target: f32, spec: SpringSpec) {
        self.target = target;
        self.spec = spec;
        if (self.value - target).abs() <= self.threshold
            && self.velocity.abs() <= self.threshold * 10.0
        {
            self.value = target;
            self.velocity = 0.0;
            self.active = false;
        } else {
            self.active = true;
        }
    }

    /// Injects velocity impulse (e.g. `GlassTransformPopup` close rebound handoff).
    pub fn inject_velocity(&mut self, dv: f32, spec: SpringSpec) {
        self.velocity += dv;
        self.spec = spec;
        self.active = true;
    }

    /// Advances the oscillator analytically by `dt_sec` seconds. Returns `true` while moving.
    pub fn step(&mut self, dt_sec: f32) -> bool {
        if !self.active {
            return false;
        }
        let dt = dt_sec.clamp(0.0005, 0.050);
        let u0 = self.value - self.target;
        let v0 = self.velocity;
        let k = self.spec.stiffness.max(1.0);
        let zeta = self.spec.damping_ratio.max(0.05);
        let omega = k.sqrt();

        let (u, v) = if (zeta - 1.0).abs() < 1e-4 {
            // Critically damped
            let c1 = u0;
            let c2 = v0 + omega * u0;
            let e = (-omega * dt).exp();
            let u = (c1 + c2 * dt) * e;
            let v = (c2 - omega * (c1 + c2 * dt)) * e;
            (u, v)
        } else if zeta < 1.0 {
            // Underdamped
            let decay = zeta * omega;
            let wd = omega * (1.0 - zeta * zeta).sqrt();
            let e = (-decay * dt).exp();
            let c1 = u0;
            let c2 = (v0 + decay * u0) / wd;
            let cos = (wd * dt).cos();
            let sin = (wd * dt).sin();
            let u = e * (c1 * cos + c2 * sin);
            let v = e * ((c2 * wd - c1 * decay) * cos - (c1 * wd + c2 * decay) * sin);
            (u, v)
        } else {
            // Overdamped
            let root = omega * (zeta * zeta - 1.0).sqrt();
            let s1 = -zeta * omega + root;
            let s2 = -zeta * omega - root;
            let c1 = (v0 - s2 * u0) / (s1 - s2);
            let c2 = u0 - c1;
            let e1 = (s1 * dt).exp();
            let e2 = (s2 * dt).exp();
            let u = c1 * e1 + c2 * e2;
            let v = c1 * s1 * e1 + c2 * s2 * e2;
            (u, v)
        };

        if u.abs() <= self.threshold && v.abs() <= self.threshold * 10.0 {
            self.value = self.target;
            self.velocity = 0.0;
            self.active = false;
            false
        } else {
            self.value = self.target + u;
            self.velocity = v;
            true
        }
    }
}

/// 1D eased timer with optional delay, retargeting smoothly from its current value.
#[derive(Debug, Clone, Copy)]
pub struct TimingChannel {
    /// Current interpolated value.
    pub value: f32,
    /// Starting value of the current segment.
    pub from: f32,
    /// Destination value of the current segment.
    pub to: f32,
    /// Elapsed milliseconds since segment start (including delay).
    pub elapsed_ms: f32,
    /// Initial delay in milliseconds before interpolation begins.
    pub delay_ms: f32,
    /// Active interpolation duration in milliseconds.
    pub duration_ms: f32,
    /// Easing curve applied across `0..=1`.
    pub easing: Easing,
    /// True while still running.
    pub active: bool,
}

impl TimingChannel {
    /// Creates a settled timing channel at `initial`.
    pub fn settled(initial: f32) -> Self {
        Self {
            value: initial,
            from: initial,
            to: initial,
            elapsed_ms: 0.0,
            delay_ms: 0.0,
            duration_ms: 0.0,
            easing: Easing::Linear,
            active: false,
        }
    }

    /// Immediately snaps value and halts any running segment.
    pub fn snap(&mut self, value: f32) {
        self.value = value;
        self.from = value;
        self.to = value;
        self.elapsed_ms = 0.0;
        self.delay_ms = 0.0;
        self.duration_ms = 0.0;
        self.active = false;
    }

    /// Starts a timed ramp from the current `value` to `to`.
    pub fn start(&mut self, to: f32, duration_ms: f32, delay_ms: f32, easing: Easing) {
        if duration_ms <= 0.0 && delay_ms <= 0.0 {
            self.snap(to);
            return;
        }
        if (self.value - to).abs() < 1e-5 && delay_ms <= 0.0 {
            self.snap(to);
            return;
        }
        self.from = self.value;
        self.to = to;
        self.elapsed_ms = 0.0;
        self.delay_ms = delay_ms.max(0.0);
        self.duration_ms = duration_ms.max(0.0);
        self.easing = easing;
        self.active = true;
    }

    /// Advances the timer by `dt_sec` seconds. Returns `true` while still running.
    pub fn step(&mut self, dt_sec: f32) -> bool {
        if !self.active {
            return false;
        }
        self.elapsed_ms += dt_sec * 1000.0;
        if self.elapsed_ms < self.delay_ms {
            self.value = self.from;
            return true;
        }
        let active_ms = self.elapsed_ms - self.delay_ms;
        if self.duration_ms <= 0.0 || active_ms >= self.duration_ms {
            self.value = self.to;
            self.active = false;
            return false;
        }
        let frac = eval_easing(self.easing, active_ms / self.duration_ms);
        self.value = self.from + (self.to - self.from) * frac;
        true
    }
}

struct FrameDriverState {
    running: bool,
    generation: u64,
    task: Option<Spawned<()>>,
}

/// Self-terminating per-component `next_frame()` animation ticker with zero idle overhead,
/// superseding cancellation on rapid toggles, and disposal-safe `cleanup` cancellation on unmount.
#[derive(Clone, Copy)]
pub struct FrameDriver {
    state: Stored<FrameDriverState>,
}

impl FrameDriver {
    /// Creates an idle [`FrameDriver`] that automatically cancels on reactive owner cleanup.
    pub fn new() -> Self {
        let driver = Self {
            state: stored(FrameDriverState {
                running: false,
                generation: 0,
                task: None,
            }),
        };
        cleanup(move || {
            driver.stop();
        });
        driver
    }

    /// Starts (or replaces) the active frame loop. `on_step(dt_sec)` returns `true` to continue
    /// or `false` once all channels have settled (immediately stopping the ticker).
    pub fn start(self, mut on_step: impl FnMut(f32) -> bool + 'static) {
        let Some((prev, token)) = self.state.try_with(|st| {
            let prev = st.task.take();
            st.generation = st.generation.wrapping_add(1);
            st.running = true;
            (prev, st.generation)
        }) else {
            return;
        };
        if let Some(prev) = prev {
            prev.cancel();
        }

        let spawned = spawn(async move {
            let mut last = nsh_core::time::now();
            let mut first = true;
            loop {
                let at = next_frame().await;
                let alive = self
                    .state
                    .try_with(|st| st.generation == token)
                    .unwrap_or(false);
                if !alive {
                    break;
                }
                let raw_dt = at.saturating_duration_since(last).as_secs_f32();
                last = at;
                // Mirror `nsh-core`'s `first_frame_stall`: prevent mount layout latency from
                // eating the opening frame of a spring/morph transition.
                let dt = if first {
                    first = false;
                    if raw_dt > 0.0 {
                        raw_dt.clamp(0.001, 1.0 / 60.0)
                    } else {
                        1.0 / 60.0
                    }
                } else if raw_dt > 0.0 {
                    raw_dt.clamp(0.001, 0.050)
                } else {
                    1.0 / 60.0
                };
                let keep_going = untracked(|| on_step(dt));
                if !keep_going {
                    let _ = self.state.try_with(|st| {
                        if st.generation == token {
                            st.running = false;
                            st.task = None;
                        }
                    });
                    break;
                }
            }
        });
        let stored_ok = self.state.try_with(|st| {
            if st.generation == token && st.running {
                st.task = Some(spawned);
                true
            } else {
                false
            }
        });
        if stored_ok != Some(true) {
            // Owner disposed or superseded synchronously before storing handle.
        }
    }

    /// Stops any active frame loop immediately.
    pub fn stop(self) {
        let prev = self.state.try_with(|st| {
            st.generation = st.generation.wrapping_add(1);
            st.running = false;
            st.task.take()
        });
        if let Some(Some(prev)) = prev {
            prev.cancel();
        }
    }

    /// Returns `true` while a `next_frame()` loop is actively running.
    pub fn is_running(self) -> bool {
        self.state.try_with(|st| st.running).unwrap_or(false)
    }
}

impl Default for FrameDriver {
    fn default() -> Self {
        Self::new()
    }
}

/// Exact `GlassTransformPopup.kt:488-526` trigger value+chevron anchor controller:
/// drives `alpha (1 <-> 0)`, `shift_y (0 <-> 5px)`, and real element-own `Styled::blur`
/// (`4dp -> D2D sigma ~2.3pt`) on `folmeSpring(0.95, 0.35)` with zero `backdrop_blur` veil.
#[derive(Clone, Copy)]
pub(crate) struct AnchorBlurController {
    pub(crate) alpha: Signal<f32>,
    pub(crate) shift_y: Signal<f32>,
    pub(crate) blur_sigma: Signal<f32>,
    channel: Stored<SpringChannel>,
    driver: FrameDriver,
}

impl AnchorBlurController {
    pub(crate) fn new() -> Self {
        Self {
            alpha: signal(1.0_f32),
            shift_y: signal(0.0_f32),
            blur_sigma: signal(0.0_f32),
            channel: stored(SpringChannel::settled(1.0).with_threshold(0.002)),
            driver: FrameDriver::new(),
        }
    }

    pub(crate) fn set_hidden(self, hidden: bool) {
        let target = if hidden { 0.0_f32 } else { 1.0_f32 };
        let max_sigma = compose_blur_to_d2d_sigma(4.0);
        if reduce_motion() {
            self.driver.stop();
            self.channel.with(|ch| ch.snap(target));
            self.alpha.set(target);
            self.shift_y.set(if hidden { 5.0 } else { 0.0 });
            self.blur_sigma.set(0.0);
            return;
        }
        let spec = SpringSpec::folme(0.95, 0.35);
        if self
            .channel
            .try_with(|ch| ch.set_target(target, spec))
            .is_none()
        {
            return;
        }
        self.driver.start(move |dt| {
            let Some((val, active)) = self.channel.try_with(|ch| {
                let moving = ch.step(dt);
                (ch.value, moving)
            }) else {
                return false;
            };
            let clamped = val.clamp(0.0, 1.0);
            if !self.alpha.try_set(clamped) {
                return false;
            }
            let _ = self.shift_y.try_set((1.0 - clamped) * 5.0);
            // Element-own blur fades to exact 0.0 at rest (both fully shown and fully hidden)
            // so D2D bypasses offscreen command list when settled.
            let sigma = if active {
                (1.0 - clamped) * max_sigma
            } else {
                0.0
            };
            let _ = self.blur_sigma.try_set(sigma);
            active
        });
    }
}
