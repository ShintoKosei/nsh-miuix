//! Native physical page transition containers (`NavStack`, `TabDeck`, `TabPane`)
//! built on `Presence`, `AnimatedValue`, and `Spring` — replacing bare conditional
//! rendering cuts with simultaneous dual-layer Push/Pop slide + parallax + scrim
//! (`NavTransitions.kt`) and smooth directional Tab crossfade (`PagerGestureUtils.kt`).

use std::{
    cell::RefCell,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use nsh_core::{
    BackPhase, BackProgressEvent, TouchEvent, TouchPhase,
    element::{
        AnimatedValue, Animation, ClaimRequest, ResponderEvent, Timing, TouchClaim, animated_value,
    },
    prelude::*,
    time::{Instant, now},
};

static NEXT_BACK_TOKEN: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static BACK_HANDLER_STACK: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

/// Pushes a LIFO back-handler ownership token for the current `when(...)` owner scope and pops it
/// on cleanup so Android 14+ predictive `on_back_progress` only drives the topmost active layer.
pub(crate) fn claim_back_handler_scope() -> u64 {
    let token = NEXT_BACK_TOKEN.fetch_add(1, Ordering::Relaxed);
    BACK_HANDLER_STACK.with(|s| s.borrow_mut().push(token));
    cleanup(move || {
        BACK_HANDLER_STACK.with(|s| {
            let mut list = s.borrow_mut();
            if let Some(pos) = list.iter().rposition(|&t| t == token) {
                list.remove(pos);
            }
        });
    });
    token
}

#[inline]
fn is_top_back_handler(token: u64) -> bool {
    BACK_HANDLER_STACK.with(|s| s.borrow().last().copied() == Some(token))
}

use crate::{
    components::{
        scaffold::PagerProgressContext,
        scroll_area::{ScrollActivityContext, overscroll_damped},
    },
    foundation::motion::{
        EASE_DECELERATE, EASE_FAST_OUT_EXTRA_SLOW_IN, MotionTokens, NavTransitioningContext,
        PageActiveContext, compose_spring,
    },
    theme::{provide_gated_scale, semantic::SURFACE, theme},
};

/// Context provided by [`NavStack`] indicating whether its `base` layer is uncovered and active.
#[derive(Clone, Copy)]
struct NavStackBaseActive(Memo<bool>);

/// Official `NavTransitions.kt` transition presets selectable in `Theme Settings`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NavTransitionStyle {
    /// Miuix default horizontal slide (`+100% -> 0`, base parallax `-25%`, leading 24px corner clip).
    #[default]
    Miuix,
    /// Android AOSP compact horizontal shift (`±96dp`, 450ms `FastOutExtraSlowIn`) + `83ms` wall-clock fade + 32px clip (exact `CrossActivityTransition.kt:110-195`: zero dim, zero blur).
    Aosp,
    /// Expansion zoom morph (`0.85 -> 1.0`, rounded 28px -> 0px corner morph, smooth fade).
    Expansion,
}

nsh_core::static_reactive!(NavTransitionStyle: NavTransitionStyle);

/// The props of [`NavStack`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavStackProps {
    /// Whether a pushed secondary page is currently active (`false` = base page only).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Active navigation transition preset (`"miuix"`, `"aosp"`, or `"expansion"`).
    #[prop(default)]
    pub transition_style: Prop<NavTransitionStyle>,
    /// Clips the entering/exiting top scene with rounded corners during transitions (`true` default).
    #[prop(default = true)]
    pub enable_corner_clip: Prop<bool>,
    /// Dims the covered base scene behind the pushed page (`true` default).
    #[prop(default = true)]
    pub enable_dim: Prop<bool>,
    /// Blocks pointer input on non-target / transitioning scenes during Push/Pop transitions (`false` default).
    #[prop(default)]
    pub block_input_during_transition: Prop<bool>,
    /// Enables full-screen Left→Right mouse/touch Swipe Back to interactively pop the pushed page (`false` default).
    #[prop(default)]
    pub enable_swipe_back: Prop<bool>,
    /// Intercepts Android system back press while `open` is `true` to pop this layer (`true` default).
    #[prop(default = true)]
    pub close_on_back: Prop<bool>,
    /// Follows Android 14+ predictive back gesture progress (`on_back_progress`) with live
    /// parallax and corner-clip preview (`true` default).
    #[prop(default = true)]
    pub enable_predictive_back: Prop<bool>,
    /// Persistent primary page rendered underneath the pushed stack (preserves scroll & state).
    pub base: Prop<Option<Slot>>,
    /// Secondary page content pushed over `base` (kept alive through Pop exit via `Presence`).
    pub children: Prop<Children>,
}

/// Events emitted by [`NavStack`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavStackEvent {
    /// Emitted immediately when an interactive Swipe Back gesture commits a Pop.
    SwipeBack,
    /// Emitted once the Pop slide-out spring completes and the pushed layer unmounts.
    ExitComplete,
}

/// Dual-layer native Push/Pop navigation stack aligned 1:1 with `compose-miuix-ui/miuix`
/// `NavTransitions.kt` (`Miuix`, `AOSP` / `CrossActivityTransition.kt`, and `Expansion` /
/// `NavExpandTransition.kt`), supporting live `Enable Corner Clip`, `Enable Dim`,
/// `Block Input During Transition`, and interactive full-screen Left→Right `Enable Swipe Back`.
#[component]
pub fn NavStack(props: NavStackProps, cx: Scope<NavStackEvent>) -> impl IntoElement {
    let t = theme();
    let open = props.open;
    let style_prop = props.transition_style;
    let corner_clip_prop = props.enable_corner_clip;
    let dim_prop = props.enable_dim;
    let block_input_prop = props.block_input_during_transition;
    let swipe_back_prop = props.enable_swipe_back;
    let close_on_back_prop = props.close_on_back;
    let predictive_back_prop = props.enable_predictive_back;
    let width = stored(960.0_f32);

    let initial_open = open.get_untracked();
    let initial_style = style_prop.get_untracked();
    let initial_dim = dim_prop.get_untracked();
    let mounted = signal(initial_open);
    let closing = signal(false);
    let transitioning = signal(false);
    let swiping = signal(false);
    let swipe_progress = signal(0.0_f32);
    let swipe_locked_out = stored(false);
    let swipe_last_move_at = stored(None::<Instant>);
    let active_style = signal(initial_style);
    let generation = stored(0_u64);

    let sub_tx = animated_value(0.0);
    let sub_scale = animated_value(1.0);
    let sub_alpha = animated_value(1.0);
    let base_tx = animated_value(if initial_open {
        match initial_style {
            NavTransitionStyle::Miuix => -240.0,
            NavTransitionStyle::Aosp => -96.0,
            NavTransitionStyle::Expansion => 0.0,
        }
    } else {
        0.0
    });
    let base_scale = animated_value(
        if initial_open && initial_style == NavTransitionStyle::Expansion {
            0.96
        } else {
            1.0
        },
    );
    let base_alpha = animated_value(
        if initial_open && initial_style == NavTransitionStyle::Miuix {
            0.90
        } else {
            1.0
        },
    );
    let scrim_alpha = animated_value(if initial_open && initial_dim {
        match initial_style {
            NavTransitionStyle::Miuix => 0.32,
            NavTransitionStyle::Aosp => 0.0,
            NavTransitionStyle::Expansion => 0.36,
        }
    } else {
        0.0
    });

    // Live reactive `Enable Dim` update while a subpage is open.
    effect(move || {
        let dim = dim_prop.get();
        let style = active_style.get();
        if mounted.get_untracked() && !closing.get_untracked() && !swiping.get_untracked() {
            let target = if dim {
                match style {
                    NavTransitionStyle::Miuix => 0.32,
                    NavTransitionStyle::Aosp => 0.0,
                    NavTransitionStyle::Expansion => 0.36,
                }
            } else {
                0.0
            };
            scrim_alpha.set(target);
        }
    });

    let apply_swipe_frame = move |p: f32| {
        let p = p.clamp(0.0, 1.0);
        let w = width.get().max(320.0);
        let style = active_style.get_untracked();
        let dim = dim_prop.get_untracked();
        match style {
            NavTransitionStyle::Miuix => {
                sub_tx.set(w * p);
                sub_scale.set(1.0);
                sub_alpha.set(1.0);
                base_tx.set(-w * 0.25 * (1.0 - p));
                base_scale.set(1.0);
                scrim_alpha.set(if dim { 0.32 * (1.0 - p) } else { 0.0 });
            }
            NavTransitionStyle::Aosp => {
                sub_tx.set(w * 0.12 * p);
                sub_scale.set(1.0 - 0.10 * p);
                sub_alpha.set(1.0);
                base_tx.set(-96.0 * (1.0 - p));
                base_scale.set(1.0);
                scrim_alpha.set(if dim { 0.20 * (1.0 - p) } else { 0.0 });
            }
            NavTransitionStyle::Expansion => {
                sub_tx.set(w * 0.06 * p);
                sub_scale.set(1.0 - 0.15 * p);
                sub_alpha.set(1.0 - 0.25 * p);
                base_tx.set(0.0);
                base_scale.set(0.96 + 0.04 * p);
                scrim_alpha.set(if dim { 0.36 * (1.0 - p) } else { 0.0 });
            }
        }
    };

    let finish_swipe = move |vx: f32, cancelled: bool| {
        if !untracked(|| swiping.try_get()).unwrap_or(false) {
            return;
        }
        let w = width.get().max(320.0);
        let p = swipe_progress.get_untracked();
        let style = active_style.get_untracked();
        let dim = dim_prop.get_untracked();
        swiping.set(false);
        swipe_progress.set(0.0);

        let vel_frac = vx / w;
        let commit = !cancelled
            && ((vel_frac >= 1.0 || vx >= 450.0) || (vel_frac > -1.0 && vx > -450.0 && p >= 0.35));

        let token = generation.get().wrapping_add(1);
        generation.replace(token);
        let settle_spring = compose_spring(1.0, 146.0);
        let settle_ms = settle_spring.settle_ms().clamp(260.0, 560.0) as u64;

        if commit {
            closing.set(true);
            transitioning.set(true);
            cx.emit(NavStackEvent::SwipeBack);

            if reduce_motion() {
                sub_tx.set(match style {
                    NavTransitionStyle::Miuix => w,
                    NavTransitionStyle::Aosp => 96.0,
                    NavTransitionStyle::Expansion => 0.0,
                });
                sub_scale.set(1.0);
                sub_alpha.set(0.0);
                base_tx.set(0.0);
                base_scale.set(1.0);
                base_alpha.set(1.0);
                scrim_alpha.set(0.0);
                closing.set(false);
                transitioning.set(false);
                mounted.set(false);
                cx.emit(NavStackEvent::ExitComplete);
                return;
            }

            let end = match style {
                NavTransitionStyle::Miuix => {
                    let end = sub_tx.spring(w, settle_spring);
                    let _ = base_tx.spring(0.0, settle_spring);
                    let _ = base_scale.spring(1.0, settle_spring);
                    let _ = base_alpha.spring(1.0, settle_spring);
                    let _ = scrim_alpha.spring(0.0, settle_spring);
                    end
                }
                NavTransitionStyle::Aosp => {
                    let end = sub_scale.spring(0.90, settle_spring);
                    let _ = sub_tx.spring(w * 0.16, settle_spring);
                    let _ = sub_alpha.timing(0.0, 150.0, EASE_DECELERATE);
                    let _ = base_tx.spring(0.0, settle_spring);
                    let _ = base_scale.spring(1.0, settle_spring);
                    let _ = scrim_alpha.spring(0.0, settle_spring);
                    end
                }
                NavTransitionStyle::Expansion => {
                    let end = sub_scale.spring(0.85, settle_spring);
                    let _ = sub_tx.spring(0.0, settle_spring);
                    let _ = sub_alpha.timing(0.0, 180.0, EASE_DECELERATE);
                    let _ = base_tx.spring(0.0, settle_spring);
                    let _ = base_scale.spring(1.0, settle_spring);
                    let _ = scrim_alpha.spring(0.0, settle_spring);
                    end
                }
            };

            let finish = move || {
                if generation.try_with(|v| *v) == Some(token)
                    && untracked(|| closing.try_get()).unwrap_or(false)
                {
                    let _ = closing.try_set(false);
                    let _ = transitioning.try_set(false);
                    let _ = mounted.try_set(false);
                    cx.emit(NavStackEvent::ExitComplete);
                }
            };
            let finish_spawn = finish;
            spawn(async move {
                if end.await {
                    finish_spawn();
                }
            });
            set_timeout(Duration::from_millis(settle_ms + 32), finish);
        } else {
            // Cancel: spring smoothly back to settled open geometry.
            let target_scrim = if dim {
                match style {
                    NavTransitionStyle::Miuix => 0.32,
                    NavTransitionStyle::Aosp => 0.0,
                    NavTransitionStyle::Expansion => 0.36,
                }
            } else {
                0.0
            };
            let target_base_tx = match style {
                NavTransitionStyle::Miuix => -w * 0.25,
                NavTransitionStyle::Aosp => -96.0,
                NavTransitionStyle::Expansion => 0.0,
            };
            let target_base_scale = if style == NavTransitionStyle::Expansion {
                0.96
            } else {
                1.0
            };
            if reduce_motion() {
                sub_tx.set(0.0);
                sub_scale.set(1.0);
                sub_alpha.set(1.0);
                base_tx.set(target_base_tx);
                base_scale.set(target_base_scale);
                scrim_alpha.set(target_scrim);
                transitioning.set(false);
            } else {
                let _ = sub_tx.spring(0.0, settle_spring);
                let _ = sub_scale.spring(1.0, settle_spring);
                let _ = sub_alpha.spring(1.0, settle_spring);
                let _ = base_tx.spring(target_base_tx, settle_spring);
                let _ = base_scale.spring(target_base_scale, settle_spring);
                let _ = scrim_alpha.spring(target_scrim, settle_spring);
                set_timeout(Duration::from_millis(settle_ms + 24), move || {
                    if generation.try_with(|v| *v) == Some(token)
                        && !untracked(|| closing.try_get()).unwrap_or(false)
                        && !untracked(|| swiping.try_get()).unwrap_or(false)
                    {
                        let _ = transitioning.try_set(false);
                    }
                });
            }
        }
    };

    let open_memo = computed(move || open.get());
    effect(move || {
        let is_open = open_memo.get();
        let animate = !reduce_motion();
        let w = width.get().max(320.0);
        let dim = dim_prop.get_untracked();
        untracked(|| {
            if is_open {
                let was_mounted = mounted.get_untracked();
                let was_closing = closing.get_untracked();
                if was_mounted && !was_closing {
                    return;
                }
                let style = style_prop.get_untracked();
                active_style.set(style);
                let token = generation.get().wrapping_add(1);
                generation.replace(token);

                let target_scrim = if dim {
                    match style {
                        NavTransitionStyle::Miuix => 0.32,
                        // Exact `CrossActivityTransition.kt:131,169`: programmatic AOSP has `scrim = { 0f }`.
                        NavTransitionStyle::Aosp => 0.0,
                        NavTransitionStyle::Expansion => 0.36,
                    }
                } else {
                    0.0
                };
                let target_base_tx = match style {
                    NavTransitionStyle::Miuix => -w * 0.25,
                    NavTransitionStyle::Aosp => -96.0,
                    NavTransitionStyle::Expansion => 0.0,
                };
                let target_base_scale = if style == NavTransitionStyle::Expansion {
                    0.96
                } else {
                    1.0
                };
                let target_base_alpha = if style == NavTransitionStyle::Miuix {
                    0.90
                } else {
                    1.0
                };

                if was_closing {
                    closing.set(false);
                } else {
                    if animate {
                        match style {
                            NavTransitionStyle::Miuix => {
                                sub_tx.set(w);
                                sub_scale.set(1.0);
                                sub_alpha.set(1.0);
                            }
                            NavTransitionStyle::Aosp => {
                                sub_tx.set(96.0);
                                sub_scale.set(1.0);
                                sub_alpha.set(0.0);
                            }
                            NavTransitionStyle::Expansion => {
                                sub_tx.set(0.0);
                                sub_scale.set(0.85);
                                sub_alpha.set(0.0);
                            }
                        }
                    } else {
                        sub_tx.set(0.0);
                        sub_scale.set(1.0);
                        sub_alpha.set(1.0);
                    }
                    mounted.set(true);
                }

                if animate {
                    transitioning.set(true);
                    let settle_ms: u64 = match style {
                        NavTransitionStyle::Miuix => {
                            let s = MotionTokens::nav_push();
                            let _ = sub_tx.spring(0.0, s);
                            let _ = sub_scale.spring(1.0, s);
                            let _ = sub_alpha.spring(1.0, s);
                            let _ = base_tx.spring(target_base_tx, s);
                            let _ = base_scale.spring(1.0, s);
                            let _ = base_alpha.spring(target_base_alpha, s);
                            let _ = scrim_alpha.spring(target_scrim, s);
                            s.settle_ms().clamp(260.0, 520.0) as u64
                        }
                        NavTransitionStyle::Aosp => {
                            // Exact `CrossActivityTransition.kt:110-157`: 450ms slide + 83ms linear alpha offset 50ms, zero blur/dim.
                            let _ = sub_tx.timing(0.0, 450.0, EASE_FAST_OUT_EXTRA_SLOW_IN);
                            sub_scale.set(1.0);
                            let _ = Animation::sequence([
                                Animation::delay(50.0),
                                Animation::timing(
                                    &sub_alpha,
                                    1.0,
                                    Timing::new(83.0, Easing::Linear),
                                ),
                            ])
                            .start();
                            let _ =
                                base_tx.timing(target_base_tx, 450.0, EASE_FAST_OUT_EXTRA_SLOW_IN);
                            base_scale.set(1.0);
                            base_alpha.set(1.0);
                            scrim_alpha.set(0.0);
                            450
                        }
                        NavTransitionStyle::Expansion => {
                            let s = MotionTokens::nav_push();
                            sub_tx.set(0.0);
                            let _ = sub_scale.spring(1.0, s);
                            let _ = sub_alpha.timing(1.0, 180.0, EASE_DECELERATE);
                            base_tx.set(0.0);
                            let _ = base_scale.spring(target_base_scale, s);
                            base_alpha.set(1.0);
                            let _ = scrim_alpha.spring(target_scrim, s);
                            s.settle_ms().clamp(280.0, 520.0) as u64
                        }
                    };
                    set_timeout(Duration::from_millis(settle_ms + 24), move || {
                        if generation.try_with(|v| *v) == Some(token)
                            && !untracked(|| closing.try_get()).unwrap_or(false)
                            && !untracked(|| swiping.try_get()).unwrap_or(false)
                        {
                            let _ = transitioning.try_set(false);
                        }
                    });
                } else {
                    transitioning.set(false);
                    sub_tx.set(0.0);
                    sub_scale.set(1.0);
                    sub_alpha.set(1.0);
                    base_tx.set(target_base_tx);
                    base_scale.set(target_base_scale);
                    base_alpha.set(target_base_alpha);
                    scrim_alpha.set(target_scrim);
                }
            } else if mounted.get_untracked() && !closing.get_untracked() {
                let style = active_style.get_untracked();
                let token = generation.get().wrapping_add(1);
                generation.replace(token);
                if !animate {
                    sub_tx.set(match style {
                        NavTransitionStyle::Miuix => w,
                        NavTransitionStyle::Aosp => 96.0,
                        NavTransitionStyle::Expansion => 0.0,
                    });
                    sub_scale.set(1.0);
                    sub_alpha.set(0.0);
                    base_tx.set(0.0);
                    base_scale.set(1.0);
                    base_alpha.set(1.0);
                    scrim_alpha.set(0.0);
                    transitioning.set(false);
                    mounted.set(false);
                    cx.emit(NavStackEvent::ExitComplete);
                    return;
                }
                closing.set(true);
                transitioning.set(true);

                let (end, settle_ms) = match style {
                    NavTransitionStyle::Miuix => {
                        let s = MotionTokens::nav_pop();
                        let end = sub_tx.spring(w, s);
                        let _ = base_tx.spring(0.0, s);
                        let _ = base_scale.spring(1.0, s);
                        let _ = base_alpha.spring(1.0, s);
                        let _ = scrim_alpha.spring(0.0, s);
                        (end, s.settle_ms().clamp(220.0, 520.0) as u64)
                    }
                    NavTransitionStyle::Aosp => {
                        // Exact `CrossActivityTransition.kt:160-195`: 450ms slide + 83ms linear alpha offset 35ms, zero blur/dim.
                        let end = sub_tx.timing(96.0, 450.0, EASE_FAST_OUT_EXTRA_SLOW_IN);
                        let _ = Animation::sequence([
                            Animation::delay(35.0),
                            Animation::timing(&sub_alpha, 0.0, Timing::new(83.0, Easing::Linear)),
                        ])
                        .start();
                        let _ = base_tx.timing(0.0, 450.0, EASE_FAST_OUT_EXTRA_SLOW_IN);
                        base_scale.set(1.0);
                        base_alpha.set(1.0);
                        scrim_alpha.set(0.0);
                        (end, 450)
                    }
                    NavTransitionStyle::Expansion => {
                        let s = MotionTokens::nav_pop();
                        let end = sub_scale.spring(0.85, s);
                        let _ = sub_alpha.timing(0.0, 200.0, EASE_DECELERATE);
                        let _ = base_tx.spring(0.0, s);
                        let _ = base_scale.spring(1.0, s);
                        let _ = base_alpha.spring(1.0, s);
                        let _ = scrim_alpha.spring(0.0, s);
                        (end, s.settle_ms().clamp(240.0, 520.0) as u64)
                    }
                };

                let finish = move || {
                    if generation.try_with(|v| *v) == Some(token)
                        && untracked(|| closing.try_get()).unwrap_or(false)
                    {
                        let _ = closing.try_set(false);
                        let _ = transitioning.try_set(false);
                        let _ = mounted.try_set(false);
                        cx.emit(NavStackEvent::ExitComplete);
                    }
                };
                let finish_spawn = finish;
                spawn(async move {
                    if end.await {
                        finish_spawn();
                    }
                });
                set_timeout(Duration::from_millis(settle_ms + 32), finish);
            }
        });
    });

    let parent_active = use_context::<PageActiveContext>();
    let parent_nav_tx = use_context::<NavTransitioningContext>();
    let nav_base_active = computed(move || {
        (!mounted.get() || closing.get() || swiping.get())
            && parent_active.is_none_or(|p| p.0.get())
    });
    let nav_top_active =
        computed(move || open.get() && !closing.get() && parent_active.is_none_or(|p| p.0.get()));
    let nav_transitioning = computed(move || {
        transitioning.get()
            || swiping.get()
            || closing.get()
            || parent_nav_tx.is_some_and(|p| p.0.get())
    });
    // Dormancy gate for the completely obscured base page: keeps the Rust/TSX tree and
    // scroll offsets 100% alive while flipping Android `View.isShown()` to `false` so every
    // covered `Backdrop` short-circuits in `onPreDraw` with zero display-list re-recording.
    // Restores immediately on frame 0 of closing, SwipeBack, or predictive back.
    let is_fully_covered = computed(move || {
        open.get() && mounted.get() && !transitioning.get() && !swiping.get() && !closing.get()
    });
    provide_context(NavStackBaseActive(nav_base_active));
    provide_context(PageActiveContext(nav_base_active));
    provide_context(NavTransitioningContext(nav_transitioning));

    let edge_shadow = vec![BoxShadow {
        offset_x: px(-8.0),
        offset_y: px(0.0),
        blur: px(28.0),
        spread: px(0.0),
        color: rgba(0x00000024).into(),
        inset: false,
    }];

    view()
        .relative()
        .w_full()
        .h_full()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .overflow_hidden()
        .on_layout(move |bounds: &Bounds<Points>| {
            let w = bounds.size.width.0.max(160.0);
            let prev = width.get();
            if (w - prev).abs() > 1.0 {
                width.replace(w);
                if open.get_untracked()
                    && !closing.get_untracked()
                    && active_style.get_untracked() == NavTransitionStyle::Miuix
                {
                    base_tx.set(-w * 0.25);
                }
            }
        })
        // Base layer (stays mounted underneath at full opacity 1.0 — exact `NavTransitions.kt`;
        // dimming is owned exclusively by the sibling scrim overlay so Direct2D `backdrop_blur`
        // inside the base page's `TopAppBar` never splits a translucent opacity group!).
        .child(
            view()
                .test_id("nav-stack-base")
                .w_full()
                .h_full()
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .flex_col()
                .origin_center()
                .pointer_events(move || {
                    if block_input_prop.get() && (transitioning.get() || swiping.get()) {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    }
                })
                .style_when(move || is_fully_covered.get(), |s| s.hidden())
                .bind_translate_x(&base_tx)
                .bind_scale(&base_scale)
                .child(props.base.place(|s| s)),
        )
        // Parallax dimming veil over the covered base page (`Enable Dim`)
        .child(when(
            move || mounted.get(),
            move || {
                view()
                    .test_id("nav-stack-scrim")
                    .absolute()
                    .inset_0()
                    .bg(AdaptiveColor::from(rgba(0x000000ff)))
                    .pointer_events(PointerEvents::None)
                    .bind_opacity(&scrim_alpha)
            },
        ))
        // Top pushed subpage layer kept alive via Presence until Pop finishes
        .child(when(
            move || mounted.get(),
            move || {
                provide_context(PageActiveContext(nav_top_active));
                view()
                    .test_id("subpage-container")
                    .absolute()
                    .inset_0()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .overflow_hidden()
                    .origin_center()
                    .bg(move || t.color(SURFACE))
                    .shadow(edge_shadow.clone())
                    .style_when(
                        move || {
                            (transitioning.get() || swiping.get())
                                && corner_clip_prop.get()
                                && active_style.get() == NavTransitionStyle::Miuix
                        },
                        |s| s.rounded_l(px(24.0)),
                    )
                    .style_when(
                        move || {
                            (transitioning.get() || swiping.get())
                                && corner_clip_prop.get()
                                && active_style.get() == NavTransitionStyle::Aosp
                        },
                        |s| s.rounded(px(32.0)),
                    )
                    .style_when(
                        move || {
                            (transitioning.get() || swiping.get())
                                && corner_clip_prop.get()
                                && active_style.get() == NavTransitionStyle::Expansion
                        },
                        |s| s.rounded(px(28.0)),
                    )
                    .pointer_events(move || {
                        if closing.get() {
                            PointerEvents::None
                        } else {
                            PointerEvents::Auto
                        }
                    })
                    .on_touch(move |ev: &TouchEvent| {
                        if ev.phase == TouchPhase::Start {
                            swipe_locked_out.replace(false);
                        }
                    })
                    .claim_touches(TouchClaim::on_move().ask(move |req: &ClaimRequest| {
                        if !swipe_back_prop.get_untracked()
                            || !open.get_untracked()
                            || closing.get_untracked()
                            || swipe_locked_out.get()
                        {
                            return;
                        }
                        let dx = req.event.gesture.delta.x.0;
                        let dy = req.event.gesture.delta.y.0;
                        if dy.abs() > 10.0 && dy.abs() >= dx.abs() {
                            swipe_locked_out.replace(true);
                            return;
                        }
                        if dx < -10.0 && dx.abs() > dy.abs() {
                            swipe_locked_out.replace(true);
                            return;
                        }
                        if dx > 10.0 && dx > dy.abs() {
                            req.claim();
                        }
                    }))
                    .keep_touches(true)
                    .on_responder_grant(move |_: &ResponderEvent| {
                        generation.replace(generation.get().wrapping_add(1));
                        closing.set(false);
                        swiping.set(true);
                        transitioning.set(true);
                        swipe_progress.set(0.0);
                        swipe_last_move_at.replace(Some(now()));
                    })
                    .on_responder_move(move |ev: &ResponderEvent| {
                        if !swiping.get_untracked() {
                            return;
                        }
                        swipe_last_move_at.replace(Some(now()));
                        let w = width.get().max(320.0);
                        let p = (ev.gesture.delta.x.0 / w).clamp(0.0, 1.0);
                        swipe_progress.set(p);
                        apply_swipe_frame(p);
                    })
                    .on_responder_release(move |ev: &ResponderEvent| {
                        // Zero stale velocity when pointer paused still (>80ms) before lifting.
                        let stale = swipe_last_move_at.get().is_some_and(|t| {
                            now().saturating_duration_since(t) > Duration::from_millis(80)
                        });
                        let vx = if stale { 0.0 } else { ev.gesture.vx };
                        finish_swipe(vx, false);
                    })
                    .on_responder_terminate(move |_: &ResponderEvent| {
                        finish_swipe(0.0, true);
                    })
                    .bind_translate_x(&sub_tx)
                    .bind_scale(&sub_scale)
                    .bind_opacity(&sub_alpha)
                    .child(
                        view()
                            .w_full()
                            .h_full()
                            .flex_1()
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .flex_col()
                            .pointer_events(move || {
                                if closing.get() {
                                    PointerEvents::None
                                } else {
                                    PointerEvents::Auto
                                }
                            })
                            .child(props.children),
                    )
            },
        ))
        // Full-screen transparent input shield (`NavDisplay.kt`: `blockInputDuringTransition`):
        // blocks ALL hits on both covered and exiting scenes (immune to child `PointerEvents::Auto`).
        .child(when(
            move || block_input_prop.get() && transitioning.get() && !swiping.get(),
            move || {
                view()
                    .test_id("nav-stack-input-shield")
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::Auto)
            },
        ))
        // Dynamic Android system back & Android 14+ predictive back scope: registered ONLY while
        // this pushed layer is open and not closing, so nested stacks unwind strictly LIFO and
        // returning to root leaves zero listeners so the platform can exit cleanly.
        .child(when(
            move || open.get() && !closing.get() && close_on_back_prop.get(),
            move || {
                let back_token = claim_back_handler_scope();
                on_back_press(move || {
                    if !open.get_untracked() || closing.get_untracked() {
                        return false;
                    }
                    if swiping.get_untracked() {
                        finish_swipe(9999.0, false);
                    } else {
                        cx.emit(NavStackEvent::SwipeBack);
                    }
                    true
                });
                when(
                    move || predictive_back_prop.get(),
                    move || {
                        on_back_progress(move |ev: &BackProgressEvent| {
                            if !open.get_untracked() || closing.get_untracked() {
                                return;
                            }
                            if !is_top_back_handler(back_token) {
                                if ev.phase == BackPhase::Cancel && swiping.get_untracked() {
                                    finish_swipe(0.0, true);
                                }
                                return;
                            }
                            match ev.phase {
                                BackPhase::Start => {
                                    generation.replace(generation.get().wrapping_add(1));
                                    closing.set(false);
                                    swiping.set(true);
                                    transitioning.set(true);
                                    let p = ev.progress.0.clamp(0.0, 1.0);
                                    swipe_progress.set(p);
                                    apply_swipe_frame(p);
                                }
                                BackPhase::Move => {
                                    if !swiping.get_untracked() {
                                        generation.replace(generation.get().wrapping_add(1));
                                        closing.set(false);
                                        swiping.set(true);
                                        transitioning.set(true);
                                    }
                                    let p = ev.progress.0.clamp(0.0, 1.0);
                                    swipe_progress.set(p);
                                    apply_swipe_frame(p);
                                }
                                BackPhase::Cancel => {
                                    finish_swipe(0.0, true);
                                }
                                BackPhase::End => {}
                                _ => {}
                            }
                        });
                        None::<View>
                    },
                )
            },
        ))
}

/// Shared gesture-lock counter provided by [`TabDeck`] so horizontal inner controls
/// (`Slider`, `RangeSlider`, `ColorPalette`, `ColorPicker`, `TabRow`, `NumberPicker`,
/// `Switch`, `Scrollbar`) retain horizontal touch ownership without `TabDeck`'s capture
/// handler stealing their gesture.
#[derive(Clone, Copy)]
pub(crate) struct HorizontalControlLock(Stored<u32>);

impl HorizontalControlLock {
    pub(crate) fn new() -> Self {
        Self(stored(0))
    }

    pub(crate) fn acquire(self) {
        let _ = self.0.try_with(|n| *n = n.saturating_add(1));
    }

    pub(crate) fn release(self) {
        let _ = self.0.try_with(|n| *n = n.saturating_sub(1));
    }

    pub(crate) fn clear(self) {
        let _ = self.0.try_with(|n| *n = 0);
    }

    pub(crate) fn is_locked(self) -> bool {
        self.0.try_with(|n| *n > 0).unwrap_or(false)
    }
}

/// Per-control RAII guard for [`HorizontalControlLock`]: balances acquire/release across
/// touch start/end/cancel and component cleanup.
#[derive(Clone, Copy)]
pub(crate) struct HorizontalLockGuard {
    lock: Option<HorizontalControlLock>,
    held: Stored<bool>,
}

impl HorizontalLockGuard {
    pub(crate) fn new() -> Self {
        let lock = use_context::<HorizontalControlLock>();
        let held = stored(false);
        if let Some(l) = lock {
            cleanup(move || {
                if held.try_with(|h| std::mem::replace(h, false)) == Some(true) {
                    l.release();
                }
            });
        }
        Self { lock, held }
    }

    pub(crate) fn hold(self) {
        if let Some(l) = self.lock
            && self.held.try_with(|h| std::mem::replace(h, true)) == Some(false)
        {
            l.acquire();
        }
    }

    pub(crate) fn release(self) {
        if let Some(l) = self.lock
            && self.held.try_with(|h| std::mem::replace(h, false)) == Some(true)
        {
            l.release();
        }
    }

    pub(crate) fn on_touch(self, phase: TouchPhase, can_lock: bool) {
        match phase {
            TouchPhase::Start if can_lock => self.hold(),
            TouchPhase::End | TouchPhase::Cancel => self.release(),
            _ => {}
        }
    }
}

/// Horizontal pager gesture arbitration mode (`PagerGestureUtils.kt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PagerGestureMode {
    /// Native pager arbitration: yields while a child `ScrollArea` is actively scrolling or rebounding.
    #[default]
    Default,
    /// Cross-axis gesture mode: immediately takes over horizontal page swipes even during vertical scroll/overscroll.
    CrossAxis,
}

nsh_core::static_reactive!(PagerGestureMode: PagerGestureMode);

/// Events emitted by [`TabDeck`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabDeckEvent {
    /// Emitted when an interactive user horizontal swipe commits to a neighboring [`TabPane`].
    #[args(value)]
    Change(SharedString),
}

#[derive(Clone, Copy)]
struct TabDeckCtx {
    active: Prop<SharedString>,
    snap: Prop<bool>,
    opaque_surface: Prop<bool>,
    deck_w: Stored<f32>,
    /// `(value, registration_order, swipeable)`
    orders: Stored<Vec<(SharedString, i32, bool)>>,
    order_counter: Stored<i32>,
    prev_order: Stored<i32>,
    dragging: Signal<bool>,
    drag_anchor: Signal<Option<i32>>,
    drag_neighbor: Signal<Option<i32>>,
    drag_dx: Signal<f32>,
    drag_cancel_tick: Signal<u64>,
    drag_commit_pair: Stored<Option<(i32, i32)>>,
}

impl TabDeckCtx {
    fn order_of(self, val: &str) -> Option<i32> {
        self.orders.with(|list| {
            list.iter()
                .find(|(v, _, _)| v.as_str() == val)
                .map(|(_, o, _)| *o)
        })
    }

    fn swipeable_list(self) -> Vec<(SharedString, i32)> {
        self.orders.with(|list| {
            list.iter()
                .filter(|(_, _, sw)| *sw)
                .map(|(v, o, _)| (v.clone(), *o))
                .collect()
        })
    }
}

/// The props of [`TabDeck`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabDeckProps {
    /// Currently active tab value matching one child [`TabPane`]'s `value`.
    pub active: Prop<SharedString>,
    /// When `true` (e.g. expanded desktop glass sidebar, `AppContent.kt:252-254`),
    /// snaps directly between pages with zero fade/slide. When `false`, runs the
    /// full-width `HorizontalPager` spring slide (`PagerNavigationSpringSpec`).
    #[prop(default)]
    pub snap: Prop<bool>,
    /// Mirrors `enablePageUserScroll` (`AppContent.kt`) for horizontal pager interactions.
    #[prop(default = true)]
    pub user_scroll: Prop<bool>,
    /// Gesture arbitration mode (`"default"` yields to active vertical scroll; `"crossAxis"` takes over horizontally).
    #[prop(default)]
    pub gesture_mode: Prop<PagerGestureMode>,
    /// Renders an opaque `SURFACE` fill behind each [`TabPane`] (`false` default: transparent so
    /// embedded `TabDeck`s blend into `<Card>` backgrounds; enable on full-screen root pagers).
    #[prop(default)]
    pub opaque_surface: Prop<bool>,
    /// Child [`TabPane`] views.
    pub children: Prop<Children>,
}

/// Top-level tab page deck aligned 1:1 with `compose-miuix-ui/miuix` `AppContent.kt`
/// `HorizontalPager`: interactive mouse/touch horizontal dragging with `Default` vs
/// `Cross-Axis` gesture arbitration, live `PagerProgressContext` pill coupling, and
/// full-width directional spring slide (`spring(0.90, 322.2)`).
#[component]
pub fn TabDeck(props: TabDeckProps, cx: Scope<TabDeckEvent>) -> impl IntoElement {
    let deck_w = stored(960.0_f32);
    let user_scroll = props.user_scroll;
    let gesture_mode = props.gesture_mode;
    let pager_progress = use_context::<PagerProgressContext>();
    let scroll_activity = ScrollActivityContext::new();
    provide_context(scroll_activity);
    let horiz_lock = use_context::<HorizontalControlLock>().unwrap_or_else(|| {
        let created = HorizontalControlLock::new();
        provide_context(created);
        created
    });

    let dragging = signal(false);
    let drag_anchor = signal(None::<i32>);
    let drag_neighbor = signal(None::<i32>);
    let drag_dx = signal(0.0_f32);
    let drag_cancel_tick = signal(0_u64);
    let drag_commit_pair = stored(None::<(i32, i32)>);

    let ctx = TabDeckCtx {
        active: props.active,
        snap: props.snap,
        opaque_surface: props.opaque_surface,
        deck_w,
        orders: stored(Vec::new()),
        order_counter: stored(0),
        prev_order: stored(0),
        dragging,
        drag_anchor,
        drag_neighbor,
        drag_dx,
        drag_cancel_tick,
        drag_commit_pair,
    };
    provide_context(ctx);

    let locked_out = stored(false);
    let active_drag_idx = stored(None::<usize>);
    let pager_last_move_at = stored(None::<Instant>);

    let finish_drag = move |vx: f32, cancelled: bool| {
        if !untracked(|| dragging.try_get()).unwrap_or(false) {
            return;
        }
        let dx = drag_dx.get_untracked();
        let w = deck_w.get().max(320.0);
        let swipeable = ctx.swipeable_list();
        let idx = active_drag_idx.get();
        active_drag_idx.replace(None);

        let commit = if cancelled {
            None
        } else if let Some(cur_idx) = idx {
            if cur_idx > 0 && (vx >= 400.0 || (vx > -400.0 && dx >= w * 0.5)) {
                Some(swipeable[cur_idx - 1].clone())
            } else if cur_idx + 1 < swipeable.len()
                && (vx <= -400.0 || (vx < 400.0 && dx <= -w * 0.5))
            {
                Some(swipeable[cur_idx + 1].clone())
            } else {
                None
            }
        } else {
            None
        };

        let anchor_ord = drag_anchor.get_untracked();
        dragging.set(false);
        if let Some(p) = pager_progress {
            let _ = p.progress.try_set(None);
        }

        if let Some((target_val, target_ord)) = commit {
            if let Some(a_ord) = anchor_ord {
                drag_commit_pair.replace(Some((a_ord, target_ord)));
                spawn(async move {
                    let _ = next_frame().await;
                    let _ = drag_commit_pair.try_with(|pair| {
                        if *pair == Some((a_ord, target_ord)) {
                            *pair = None;
                        }
                    });
                });
            }
            // Ensure target pane is mounted even on quick flicks with small displacement.
            drag_neighbor.set(Some(target_ord));
            cx.emit(TabDeckEvent::Change(target_val));
        } else {
            if let Some(p) = pager_progress {
                let next_tick = p.cancelled_tick.get_untracked().wrapping_add(1);
                let _ = p.cancelled_tick.try_set(next_tick);
            }
            drag_cancel_tick.set(drag_cancel_tick.get_untracked().wrapping_add(1));
        }
    };

    view()
        .test_id("tab-deck")
        .relative()
        .w_full()
        .h_full()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .overflow_hidden()
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 1.0 {
                deck_w.replace(b.size.width.0);
            }
        })
        .on_touch(move |ev: &TouchEvent| match ev.phase {
            TouchPhase::Start => {
                locked_out.replace(false);
            }
            TouchPhase::End | TouchPhase::Cancel => {
                horiz_lock.clear();
            }
            _ => {}
        })
        .claim_touches(
            TouchClaim::on_move()
                .capture()
                .ask(move |req: &ClaimRequest| {
                    if !user_scroll.get_untracked() || locked_out.get() || horiz_lock.is_locked() {
                        return;
                    }
                    let active_val = ctx.active.get_untracked();
                    let swipeable = ctx.swipeable_list();
                    if swipeable.len() <= 1
                        || !swipeable
                            .iter()
                            .any(|(v, _)| v.as_str() == active_val.as_str())
                    {
                        return;
                    }
                    let dx = req.event.gesture.delta.x.0;
                    let dy = req.event.gesture.delta.y.0;
                    if dy.abs() > 12.0 && dy.abs() >= dx.abs() {
                        locked_out.replace(true);
                        return;
                    }
                    if dx.abs() > 12.0 && dx.abs() > dy.abs() * 1.2 {
                        if gesture_mode.get_untracked() == PagerGestureMode::Default
                            && scroll_activity.is_blocking_pager()
                        {
                            locked_out.replace(true);
                            return;
                        }
                        req.claim();
                    }
                }),
        )
        .keep_touches(true)
        .on_responder_grant(move |_: &ResponderEvent| {
            let active_val = ctx.active.get_untracked();
            let swipeable = ctx.swipeable_list();
            let Some(pos) = swipeable
                .iter()
                .position(|(v, _)| v.as_str() == active_val.as_str())
            else {
                return;
            };
            active_drag_idx.replace(Some(pos));
            pager_last_move_at.replace(Some(now()));
            drag_anchor.set(Some(swipeable[pos].1));
            drag_neighbor.set(None);
            drag_dx.set(0.0);
            dragging.set(true);
            if let Some(p) = pager_progress {
                let _ = p.progress.try_set(Some(pos as f32));
            }
        })
        .on_responder_move(move |ev: &ResponderEvent| {
            if !dragging.get_untracked() {
                return;
            }
            pager_last_move_at.replace(Some(now()));
            let Some(cur_idx) = active_drag_idx.get() else {
                return;
            };
            let swipeable = ctx.swipeable_list();
            if cur_idx >= swipeable.len() {
                return;
            }
            let w = deck_w.get().max(320.0);
            let raw_dx = ev.gesture.delta.x.0;
            let (effective_dx, neighbor) = if raw_dx > 0.0 {
                if cur_idx > 0 {
                    (raw_dx.clamp(0.0, w), Some(swipeable[cur_idx - 1].1))
                } else {
                    (overscroll_damped(raw_dx, w).clamp(0.0, w * 0.33), None)
                }
            } else if raw_dx < 0.0 {
                if cur_idx + 1 < swipeable.len() {
                    (raw_dx.clamp(-w, 0.0), Some(swipeable[cur_idx + 1].1))
                } else {
                    (overscroll_damped(raw_dx, w).clamp(-w * 0.33, 0.0), None)
                }
            } else {
                (0.0, None)
            };
            drag_neighbor.set(neighbor);
            drag_dx.set(effective_dx);
            if let Some(p) = pager_progress {
                let max_idx = (swipeable.len().saturating_sub(1)) as f32;
                let live_pos = (cur_idx as f32 - effective_dx / w).clamp(0.0, max_idx);
                let _ = p.progress.try_set(Some(live_pos));
            }
        })
        .on_responder_release(move |ev: &ResponderEvent| {
            let stale = pager_last_move_at
                .get()
                .is_some_and(|t| now().saturating_duration_since(t) > Duration::from_millis(80));
            let vx = if stale { 0.0 } else { ev.gesture.vx };
            finish_drag(vx, false);
        })
        .on_responder_terminate(move |_: &ResponderEvent| {
            finish_drag(0.0, true);
        })
        .child(props.children)
}

/// The props of [`TabPane`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabPaneProps {
    /// Unique identifier matching [`TabDeck::active`].
    pub value: Prop<SharedString>,
    /// Whether horizontal user-scroll pager swipes can enter/leave this pane (`true` default).
    #[prop(default = true)]
    pub swipeable: Prop<bool>,
    /// Page content rendered while active or playing the horizontal pager exit slide.
    pub children: Prop<Children>,
}

/// Single tab page inside a [`TabDeck`] that slides full-width via `HorizontalPager`
/// spring physics (`PagerNavigationSpringSpec`, `opacity = 1.0`) or snaps instantaneously
/// when `TabDeck::snap` is active.
#[component]
pub fn TabPane(props: TabPaneProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let deck = use_context::<TabDeckCtx>();
    let my_order = deck
        .map(|d| {
            let idx = d.order_counter.get();
            d.order_counter.replace(idx + 1);
            idx
        })
        .unwrap_or(0);
    let value = props.value;
    let swipeable = props.swipeable.get_untracked();
    if let Some(d) = deck {
        let val = value.get_untracked();
        d.orders.with(|list| {
            list.push((val, my_order, swipeable));
        });
    }
    let is_active = computed(move || deck.is_some_and(|d| d.active.get() == value.get()));

    let initial_active = is_active.get_untracked();
    if initial_active && let Some(d) = deck {
        d.prev_order.replace(my_order);
    }

    let prev_active = stored(initial_active);
    let mounted = signal(initial_active);
    let closing = signal(false);
    let sliding = signal(false);
    let generation = stored(0_u64);
    let tx: AnimatedValue = animated_value(0.0);

    // Provide `PageActiveContext` directly on `TabPane` (zero wrapper component so JS children
    // project directly!), intersecting with `NavStackBaseActive` when hosted inside `NavStack::base`.
    let nav_base_active = use_context::<NavStackBaseActive>();
    let parent_active = use_context::<PageActiveContext>();
    let parent_nav_tx = use_context::<NavTransitioningContext>();
    let pane_active = computed(move || {
        let host_active = if let Some(base) = nav_base_active {
            base.0.get()
        } else {
            parent_active.is_none_or(|p| p.0.get())
        };
        is_active.get() && !closing.get() && host_active
    });
    // Merge horizontal pager drag / spring flight into `NavTransitioningContext` so Android
    // `TopAppBar` suspends offscreen blur while two tabs are simultaneously on screen.
    let pane_transitioning = computed(move || {
        deck.is_some_and(|d| d.dragging.get())
            || closing.get()
            || sliding.get()
            || parent_nav_tx.is_some_and(|p| p.0.get())
    });
    provide_context(PageActiveContext(pane_active));
    provide_context(NavTransitioningContext(pane_transitioning));
    // Gate `ScaleContext` directly on `TabPane`'s owner (zero wrapper component so JS children
    // project directly): covered/inactive panes freeze scale during Global Scale spring flight
    // and sync once upon settle.
    provide_gated_scale(move || {
        (is_active.get() || closing.get()) && nav_base_active.is_none_or(|b| b.0.get())
    });

    // Live finger tracking during interactive `TabDeck` horizontal swipe.
    if let Some(d) = deck {
        effect(move || {
            let is_dragging = d.dragging.get();
            let anchor = d.drag_anchor.get();
            let neighbor = d.drag_neighbor.get();
            let dx = d.drag_dx.get();
            if !is_dragging {
                return;
            }
            let w = d.deck_w.get().max(320.0);
            untracked(|| {
                if anchor == Some(my_order) {
                    generation.replace(generation.get().wrapping_add(1));
                    closing.set(false);
                    sliding.set(false);
                    if !mounted.get_untracked() {
                        mounted.set(true);
                    }
                    tx.set(dx);
                } else if neighbor == Some(my_order) {
                    let a = anchor.unwrap_or(my_order);
                    let side = if my_order > a { 1.0_f32 } else { -1.0_f32 };
                    generation.replace(generation.get().wrapping_add(1));
                    closing.set(false);
                    sliding.set(false);
                    if !mounted.get_untracked() {
                        mounted.set(true);
                    }
                    tx.set(side * w + dx);
                } else if !is_active.get_untracked() && mounted.get_untracked() {
                    closing.set(false);
                    sliding.set(false);
                    mounted.set(false);
                }
            });
        });

        let last_cancel = stored(0_u64);
        effect(move || {
            let tick = d.drag_cancel_tick.get();
            if tick == last_cancel.get() {
                return;
            }
            last_cancel.replace(tick);
            let w = d.deck_w.get().max(320.0);
            untracked(|| {
                let spring = MotionTokens::tab_page();
                if is_active.get_untracked() {
                    if reduce_motion() {
                        sliding.set(false);
                        tx.set(0.0);
                    } else {
                        let token = generation.get().wrapping_add(1);
                        generation.replace(token);
                        sliding.set(true);
                        let end = tx.spring(0.0, spring);
                        let finish = move || {
                            if generation.try_with(|v| *v) == Some(token) {
                                let _ = sliding.try_set(false);
                            }
                        };
                        let finish_spawn = finish;
                        spawn(async move {
                            if end.await {
                                finish_spawn();
                            }
                        });
                        let settle_ms = spring.settle_ms().clamp(200.0, 520.0) as u64;
                        drop(set_timeout(Duration::from_millis(settle_ms + 32), finish));
                    }
                } else if mounted.get_untracked() && !closing.get_untracked() {
                    let anchor = d.drag_anchor.get_untracked().unwrap_or(my_order);
                    let side = if my_order > anchor { 1.0_f32 } else { -1.0_f32 };
                    if reduce_motion() {
                        tx.set(side * w);
                        mounted.set(false);
                        return;
                    }
                    let token = generation.get().wrapping_add(1);
                    generation.replace(token);
                    closing.set(true);
                    let end = tx.spring(side * w, spring);
                    let finish = move || {
                        if generation.try_with(|v| *v) == Some(token)
                            && untracked(|| closing.try_get()).unwrap_or(false)
                        {
                            let _ = closing.try_set(false);
                            let _ = mounted.try_set(false);
                        }
                    };
                    let finish_spawn = finish;
                    spawn(async move {
                        if end.await {
                            finish_spawn();
                        }
                    });
                    let settle_ms = spring.settle_ms().clamp(200.0, 520.0) as u64;
                    set_timeout(Duration::from_millis(settle_ms + 32), finish);
                }
            });
        });
    }

    effect(move || {
        let active = is_active.get();
        let was = prev_active.get();
        if active == was {
            return;
        }
        prev_active.replace(active);
        let from_drag = deck
            .and_then(|d| d.drag_commit_pair.get())
            .is_some_and(|(from_o, to_o)| my_order == from_o || my_order == to_o);
        let snap = (!from_drag && deck.is_some_and(|d| d.snap.get_untracked())) || reduce_motion();
        let w = deck.map(|d| d.deck_w.get()).unwrap_or(960.0).max(320.0);
        untracked(|| {
            if active {
                // Deterministic direction from `prev_order -> my_order` (zero effect-order race).
                let dir = if let Some(d) = deck {
                    let prev_ord = d.prev_order.get();
                    let next_dir = if my_order >= prev_ord { 1 } else { -1 };
                    d.prev_order.replace(my_order);
                    next_dir
                } else {
                    1
                };
                let token = generation.get().wrapping_add(1);
                generation.replace(token);
                let was_mounted = mounted.get_untracked();
                if snap {
                    tx.set(0.0);
                    closing.set(false);
                    sliding.set(false);
                    mounted.set(true);
                } else {
                    if !was_mounted {
                        tx.set(w * dir as f32);
                        mounted.set(true);
                    }
                    closing.set(false);
                    sliding.set(true);
                    let spring = MotionTokens::tab_page();
                    let end = tx.spring(0.0, spring);
                    let finish = move || {
                        if generation.try_with(|v| *v) == Some(token) {
                            let _ = sliding.try_set(false);
                        }
                    };
                    let finish_spawn = finish;
                    spawn(async move {
                        if end.await {
                            finish_spawn();
                        }
                    });
                    let settle_ms = spring.settle_ms().clamp(200.0, 520.0) as u64;
                    drop(set_timeout(Duration::from_millis(settle_ms + 32), finish));
                }
            } else if mounted.get_untracked() && !closing.get_untracked() {
                let token = generation.get().wrapping_add(1);
                generation.replace(token);
                if snap {
                    tx.set(0.0);
                    closing.set(false);
                    sliding.set(false);
                    mounted.set(false);
                    return;
                }
                sliding.set(false);
                closing.set(true);
                let target_ord = deck
                    .and_then(|d| d.order_of(d.active.get_untracked().as_str()))
                    .unwrap_or(my_order + 1);
                let dir = if target_ord >= my_order { 1 } else { -1 };
                let spring = MotionTokens::tab_page();
                let end = tx.spring(-w * dir as f32, spring);
                let finish = move || {
                    if generation.try_with(|v| *v) == Some(token)
                        && untracked(|| closing.try_get()).unwrap_or(false)
                    {
                        let _ = closing.try_set(false);
                        let _ = mounted.try_set(false);
                    }
                };
                let finish_spawn = finish;
                spawn(async move {
                    if end.await {
                        finish_spawn();
                    }
                });
                let settle_ms = spring.settle_ms().clamp(200.0, 520.0) as u64;
                set_timeout(Duration::from_millis(settle_ms + 32), finish);
            }
        });
    });

    when(
        move || mounted.get(),
        move || {
            view()
                .test_id(&format!("tab-pane-{}", value.get_untracked()))
                .absolute()
                .inset_0()
                .w_full()
                .h_full()
                .flex_col()
                // Transparent by default so embedded TabDecks blend into `<Card>` backgrounds;
                // root pagers opt into `opaqueSurface` for Direct2D `motion_cache` bitmap caching.
                .bg(move || {
                    if deck.is_some_and(|d| d.opaque_surface.get()) {
                        t.color(SURFACE)
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                })
                .pointer_events(move || {
                    if closing.get() {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    }
                })
                .bind_translate_x(&tx)
                .child(props.children)
        },
    )
}
