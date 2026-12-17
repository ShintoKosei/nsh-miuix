//! `ProgressIndicator`: Miuix linear, circular, and infinite-orbiting-dot
//! progress indicators aligned 1:1 with `compose-miuix-ui/miuix`
//! `miuix-ui/.../basic/ProgressIndicator.kt`:
//! - **Determinate & Looping Linear**: pure GPU compositor `translateX` capsule slide inside a
//!   fixed-width clipped pill track (zero Taffy layout reflows, zero `ScaleX` cap squishing).
//! - **Indeterminate Linear**: single blue capsule bar (`45%` width) sweeping smoothly across
//!   the track in a `1250ms` continuous native GPU keyframe loop (`ProgressIndicator.kt:355-387`).
//! - **Determinate Circular**: throttled frame-interpolated arc redraw (`delta > 0.006`) gated on `PageActiveContext`.
//! - **Indeterminate Circular**: continuous `1000ms` 360° native GPU rotation.
//! - **`InfiniteProgressIndicator`**: compact `20px` diameter, bold `2.4px` dark-gray outer
//!   ring (`#787878` light / `#969696` dark) + proportioned `4px` inner circular dot orbiting
//!   continuously 360° along the inner track (`800ms` linear infinite loop, `ProgressIndicator.kt:303-350`).

use nsh_core::{
    SvgPaint,
    canvas::LineCap,
    element::{Keyframe, KeyframeTiming, Painter, animated_value},
    geometry::Radians,
    prelude::*,
    time::{Instant, now},
};

use crate::{
    foundation::motion::{self, EASE_STANDARD, FrameDriver, PageActiveContext, TimingChannel},
    theme::{
        semantic::{ON_SURFACE_VARIANT_ACTIONS, PRIMARY, RADIUS_FULL, SECONDARY_CONTAINER},
        theme,
    },
    tokens,
};

tokens! {
    /// Linear progress track height (`6px`, exact `ProgressIndicatorDefaults.DefaultLinearProgressIndicatorHeight`).
    PROGRESS_HEIGHT: Length = "progress-height" => |t| t.px(6.0),
    /// Circular progress indicator diameter (`30px`, exact `DefaultCircularProgressIndicatorSize`).
    PROGRESS_CIRCULAR_SIZE: Length = "progress-circular-size" => |t| t.px(30.0),
    /// Infinite orbiting-dot progress diameter (`20px`, exact `DefaultInfiniteProgressIndicatorSize`).
    PROGRESS_INFINITE_SIZE: Length = "progress-infinite-size" => |t| t.px(20.0),
    /// Progress track background (`secondary-container`, exact `ProgressIndicatorDefaults`).
    PROGRESS_TRACK: Color = "progress-track" => |t| t.color(SECONDARY_CONTAINER),
    /// Active progress fill (`primary`).
    PROGRESS_INDICATOR: Color = "progress-indicator" => |t| t.color(PRIMARY),
    /// Infinite orbiting-dot default color (crisp dark gray matching `Color.Gray` in `ProgressIndicator.kt:308`).
    PROGRESS_INFINITE_COLOR: Color = "progress-infinite-color" => |t| t.color(ON_SURFACE_VARIANT_ACTIONS),
}

/// Visual form of [`ProgressIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ProgressVariant {
    /// Horizontal capsule bar (`0..=100`, or indeterminate 1250ms single-bar sweep).
    #[default]
    Linear,
    /// Circular ring with rounded-cap arc (`0..=100`, or rotating indeterminate arc).
    Circular,
    /// Miuix `InfiniteProgressIndicator`: compact 20px bold dark-gray ring with 800ms orbiting dot.
    Infinite,
}

nsh_core::static_reactive!(ProgressVariant: ProgressVariant);

/// The props of [`ProgressIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressIndicatorProps {
    /// Progress percentage (`0.0` to `100.0`).
    #[prop(default)]
    pub value: Prop<f32>,
    /// Visual style (`"linear"`, `"circular"`, or `"infinite"`).
    #[prop(default)]
    pub variant: Prop<ProgressVariant>,
    /// Indeterminate progress state (ignored for `"infinite"` which is always indeterminate).
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// Symmetrical `0 -> 100 -> 0` reverse loop (`1000ms` per leg, `FastOutSlowIn`,
    /// `RepeatMode.Reverse`), driven natively inside Rust with `PageActiveContext` gating.
    #[prop(default)]
    pub looping: Prop<bool>,
    /// Accessible label describing what is loading.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Drives a determinate `0.0..=1.0` progress signal shared by both Linear and Circular variants:
/// - When `looping` is enabled (and not `indeterminate`), drives a symmetrical `0 -> 1 -> 0`
///   `FastOutSlowIn` reverse loop (`1000ms` per leg, exact `ProgressIndicatorSection.kt:30-37`)
///   on a `PageActiveContext`-gated native `FrameDriver` (zero wakeups when hidden/covered).
/// - High-frequency streaming updates (`dt < 90ms`, `|delta| <= 0.08`) or `100 -> 0` loop wraps
///   (`target < prev - 0.50`) update synchronously with zero lag (no coroutine cancellation freeze).
/// - Low-frequency discrete jumps smoothly tween over `220ms` `EaseOut` via `TimingChannel`.
fn track_determinate_progress(
    value: Prop<f32>,
    indeterminate: Prop<bool>,
    looping: Prop<bool>,
) -> Signal<f32> {
    let init_val = if looping.get_untracked() && !indeterminate.get_untracked() {
        0.0_f32
    } else {
        (value.get_untracked() / 100.0_f32).clamp(0.0, 1.0)
    };
    let display_frac = signal(init_val);
    let last_emitted = stored(init_val);
    let frac_ch = stored(TimingChannel::settled(init_val));
    let frac_driver = FrameDriver::new();
    let loop_driver = FrameDriver::new();
    let loop_ms = stored(0.0_f32);
    let page_active = use_context::<PageActiveContext>();
    let is_looping = computed(move || looping.get() && !indeterminate.get());
    let run_loop = computed(move || is_looping.get() && page_active.is_none_or(|c| c.0.get()));
    let val_memo = computed(move || (value.get() / 100.0_f32).clamp(0.0, 1.0));
    let first_val = stored(true);
    let last_val = stored(init_val);
    let last_at = stored(None::<Instant>);

    effect(move || {
        let active = run_loop.get();
        let reduced = reduce_motion();
        untracked(|| {
            if !active {
                loop_driver.stop();
                return;
            }
            frac_driver.stop();
            if reduced {
                loop_driver.stop();
                let _ = last_emitted.try_with(|v| *v = 0.5);
                let _ = display_frac.try_set(0.5);
                return;
            }
            loop_driver.start(move |dt| {
                let Some(elapsed) = loop_ms.try_with(|ms| {
                    *ms = (*ms + dt * 1000.0) % 2000.0;
                    *ms
                }) else {
                    return false;
                };
                let raw_t = if elapsed <= 1000.0 {
                    elapsed / 1000.0
                } else {
                    (2000.0 - elapsed) / 1000.0
                };
                let eased = motion::eval_easing(EASE_STANDARD, raw_t).clamp(0.0, 1.0);
                // Throttle circular canvas updates to > 0.014 delta (preserving 0/1 endpoints).
                let prev = last_emitted.try_with(|v| *v).unwrap_or(-1.0);
                let at_edge = eased <= 0.001 || eased >= 0.999;
                if (eased - prev).abs() > 0.014 || (at_edge && (eased - prev).abs() > 0.0005) {
                    let _ = last_emitted.try_with(|v| *v = eased);
                    display_frac.try_set(eased)
                } else {
                    true
                }
            });
        });
    });

    effect(move || {
        let target = val_memo.get();
        if is_looping.get() {
            return;
        }
        untracked(|| {
            if first_val.get() {
                first_val.replace(false);
                last_val.replace(target);
                last_emitted.replace(target);
                display_frac.set(target);
                let _ = frac_ch.try_with(|c| c.snap(target));
                return;
            }
            let prev = last_val.get();
            let delta = target - prev;
            let cur_time = now();
            let dt_ms = last_at.get().map_or(f32::INFINITY, |t0| {
                cur_time.saturating_duration_since(t0).as_secs_f32() * 1000.0
            });
            last_val.replace(target);
            last_at.replace(Some(cur_time));

            let streaming = dt_ms < 90.0 && delta.abs() > 0.0 && delta.abs() <= 0.08;
            let wrap_reset = target < prev - 0.50;
            if reduce_motion() || indeterminate.get_untracked() || streaming || wrap_reset {
                frac_driver.stop();
                let _ = frac_ch.try_with(|c| c.snap(target));
                last_emitted.replace(target);
                display_frac.set(target);
            } else {
                let _ = frac_ch.try_with(|c| c.start(target, 220.0, 0.0, Easing::EaseOut));
                frac_driver.start(move |dt| {
                    let Some((v, active)) = frac_ch.try_with(|c| {
                        let moving = c.step(dt);
                        (c.value, moving)
                    }) else {
                        return false;
                    };
                    let clamped = v.clamp(0.0, 1.0);
                    let prev_emitted = last_emitted.try_with(|p| *p).unwrap_or(-1.0);
                    if (!active || (clamped - prev_emitted).abs() > 0.014)
                        && !display_frac.try_set(clamped)
                    {
                        return false;
                    }
                    if !active || (clamped - prev_emitted).abs() > 0.014 {
                        let _ = last_emitted.try_with(|p| *p = clamped);
                    }
                    active
                });
            }
        });
    });

    display_frac
}

/// Miuix linear, circular, and infinite-orbiting-dot progress indicator with
/// continuous native GPU frame animations.
#[component]
pub fn ProgressIndicator(props: ProgressIndicatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let variant = props.variant;
    let value = props.value;
    let indeterminate = props.indeterminate;
    let looping = props.looping;

    match variant.get_untracked() {
        ProgressVariant::Infinite => {
            // Exact `ProgressIndicator.kt:303-350,400-406`:
            // - Default size `20dp`, bold `2.4dp` dark-gray outer ring (`Color.Gray` `#787878`/`#969696`),
            // - Inner dot diameter `4dp` (`orbitingDotSize = 2dp` radius), `1dp` inner gap,
            // - Continuous 360° orbit over `800ms` linear infinite loop.
            let orbit = motion::spin_angle(|| true, 800.0);
            let size = move || t.length(PROGRESS_INFINITE_SIZE);
            let ring_color =
                move || t.force_color(AdaptiveColor::new(rgb(0x787878), rgb(0x989898)));
            return view()
                .role(AccessibilityRole::Progressbar)
                .optional_label(props.accessibility_label)
                .relative()
                .w(size)
                .h(size)
                .items_center()
                .justify_center()
                // Static bold dark-gray outer ring (`2.4px` stroke)
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .rounded(move || t.length(RADIUS_FULL))
                        .border(px(2.4))
                        .border_color(ring_color),
                )
                // Continuous 360° rotating inner orbital dot (`4px` diameter, `1px` clearance from ring)
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .origin_center()
                        .items_center()
                        .pt(px(3.2))
                        .bind_rotate(&orbit)
                        .child(
                            view()
                                .w(px(4.0))
                                .h(px(4.0))
                                .rounded(move || t.length(RADIUS_FULL))
                                .bg(ring_color),
                        ),
                )
                .into_element();
        }
        ProgressVariant::Circular => {
            let size = move || t.length(PROGRESS_CIRCULAR_SIZE);
            let spin = motion::spin_angle(move || indeterminate.get(), 1000.0);
            let display_frac = track_determinate_progress(value, indeterminate, looping);

            return view()
                .test_id("progress-circular")
                .role(AccessibilityRole::Progressbar)
                .optional_label(props.accessibility_label)
                .accessibility_value(move || {
                    (!indeterminate.get()).then(|| {
                        let pct = display_frac.get() * 100.0;
                        nsh_core::AccessibilityValue {
                            min: Some(0.0),
                            max: Some(100.0),
                            now: Some(pct),
                            text: Some(format!("{}%", pct.round() as i32).into()),
                            ..Default::default()
                        }
                    })
                })
                .relative()
                .w(size)
                .h(size)
                .items_center()
                .justify_center()
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .rounded(move || t.length(RADIUS_FULL))
                        .border(move || {
                            px(4.0 * (f32::from(t.length(PROGRESS_CIRCULAR_SIZE)) / 30.0))
                        })
                        .border_color(move || t.color(PROGRESS_TRACK)),
                )
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .items_center()
                        .justify_center()
                        .origin_center()
                        .text_color(move || t.color(PROGRESS_INDICATOR))
                        .bind_rotate(&spin)
                        .child(
                            canvas(move || {
                                let sz = f32::from(t.length(PROGRESS_CIRCULAR_SIZE)).max(8.0);
                                let stroke = 4.0 * (sz / 30.0);
                                let c = sz * 0.5;
                                let r = (c - stroke * 0.5).max(1.0);
                                let frac = if indeterminate.get() {
                                    0.30_f32
                                } else {
                                    display_frac.get().clamp(0.0, 1.0)
                                };
                                let start = -std::f32::consts::FRAC_PI_2;
                                let sweep = (std::f32::consts::TAU * frac).max(0.002);
                                Painter::new()
                                    .stroke_style_from_view(SvgPaint::CurrentColor)
                                    .line_width(px(stroke))
                                    .line_cap(LineCap::Round)
                                    .begin_path()
                                    .arc(
                                        px(c),
                                        px(c),
                                        px(r),
                                        Radians(start),
                                        Radians(start + sweep),
                                    )
                                    .stroke()
                                    .finish()
                            })
                            .w(size)
                            .h(size),
                        ),
                )
                .into_element();
        }
        ProgressVariant::Linear => {
            let h = move || t.length(PROGRESS_HEIGHT);
            let track_w = signal(0.0_f32);
            let val_memo = computed(move || (value.get() / 100.0_f32).clamp(0.0, 1.0));

            // Pure GPU compositor `translateX` fill (`-(W - H) * (1 - frac)`):
            // Fixed `w_full()` capsule slides inside the rounded clipped track so progress updates
            // trigger ZERO Taffy layout reflows (`Box.changedAnywhere()` stays idle) and ZERO
            // `ScaleX` semicircular-cap distortion.
            let fill_tx = animated_value(0.0);

            // Single undistorted blue capsule bar (`ProgressIndicator.kt:355-387`: 45% width,
            // enters smoothly from just outside the left boundary `-bar_w -> w` over `1250ms` linear).
            let shuttle_x = animated_value(-120.0);

            let page_active = use_context::<PageActiveContext>();
            let is_indet = computed(move || indeterminate.get());
            let is_looping = computed(move || looping.get() && !is_indet.get());
            let run_loop =
                computed(move || is_looping.get() && page_active.is_none_or(|c| c.0.get()));
            let run_indet =
                computed(move || is_indet.get() && page_active.is_none_or(|c| c.0.get()));

            // Pure GPU infinite reverse loop (`0 -> 1 -> 0` over 2000ms `FastOutSlowIn`).
            effect(move || {
                let on = run_loop.get();
                let measured_w = track_w.get();
                let w = if measured_w > 1.0 { measured_w } else { 240.0 };
                let h_px = f32::from(t.length(PROGRESS_HEIGHT));
                let reduced = reduce_motion();
                let min_tx = -((w - h_px).max(0.0));
                untracked(|| {
                    if !is_looping.get_untracked() {
                        return;
                    }
                    if on && !reduced {
                        fill_tx.set(min_tx);
                        let _ = fill_tx.keyframes(
                            [
                                Keyframe::at(0.0, min_tx),
                                Keyframe::at(0.5, 0.0).ease(EASE_STANDARD),
                                Keyframe::at(1.0, min_tx).ease(EASE_STANDARD),
                            ],
                            KeyframeTiming::new(2000.0)
                                .easing(Easing::Linear)
                                .infinite(),
                        );
                    } else if on {
                        fill_tx.stop();
                        fill_tx.set(min_tx * 0.5);
                    } else {
                        fill_tx.stop();
                    }
                });
            });

            // Pure GPU determinate progress tracking (0 FrameDriver ticks, 0 layout invalidations).
            let first_det = stored(true);
            let last_val = stored(val_memo.get_untracked());
            let last_w = stored(0.0_f32);
            let last_at = stored(None::<Instant>);
            effect(move || {
                let target = val_memo.get();
                let measured_w = track_w.get();
                let h_px = f32::from(t.length(PROGRESS_HEIGHT));
                if is_indet.get() || is_looping.get() {
                    return;
                }
                let w = if measured_w > 1.0 { measured_w } else { 240.0 };
                let target_tx = -((w - h_px).max(0.0)) * (1.0 - target);
                let width_changed = (measured_w - last_w.get()).abs() > 0.5;
                last_w.replace(measured_w);
                if first_det.get() || width_changed {
                    first_det.replace(false);
                    last_val.replace(target);
                    untracked(|| {
                        fill_tx.stop();
                        fill_tx.set(target_tx);
                    });
                    return;
                }
                untracked(|| {
                    let prev = last_val.get();
                    let delta = target - prev;
                    let cur_time = now();
                    let dt_ms = last_at.get().map_or(f32::INFINITY, |t0| {
                        cur_time.saturating_duration_since(t0).as_secs_f32() * 1000.0
                    });
                    last_val.replace(target);
                    last_at.replace(Some(cur_time));

                    let streaming = dt_ms < 90.0 && delta.abs() > 0.0 && delta.abs() <= 0.08;
                    let wrap_reset = target < prev - 0.50;
                    if reduce_motion() || streaming || wrap_reset {
                        fill_tx.stop();
                        fill_tx.set(target_tx);
                    } else {
                        let _ = fill_tx.timing(target_tx, 220.0, Easing::EaseOut);
                    }
                });
            });

            effect(move || {
                let on = run_indet.get();
                let measured_w = track_w.get();
                let w = if measured_w > 1.0 { measured_w } else { 240.0 };
                let reduced = reduce_motion();
                let bar_w = (w * 0.45).max(28.0);
                untracked(|| {
                    if on && !reduced {
                        shuttle_x.set(-bar_w);
                        let _ = shuttle_x.keyframes(
                            [
                                Keyframe::at(0.0, -bar_w),
                                Keyframe::at(0.50, w * 0.28).ease(EASE_STANDARD),
                                Keyframe::at(1.0, w + 4.0).ease(EASE_STANDARD),
                            ],
                            KeyframeTiming::new(1250.0)
                                .easing(Easing::Linear)
                                .infinite(),
                        );
                    } else {
                        shuttle_x.stop();
                        shuttle_x.set(-bar_w);
                    }
                });
            });

            let bar_w_px = move || {
                let w = track_w.get();
                let eff = if w > 1.0 { w } else { 240.0 };
                px((eff * 0.45_f32).max(28.0_f32))
            };

            view()
                .test_id("progress-linear-track")
                .role(AccessibilityRole::Progressbar)
                .optional_label(props.accessibility_label)
                .accessibility_value(move || {
                    (!is_indet.get() && !is_looping.get()).then(|| {
                        let pct = val_memo.get() * 100.0;
                        nsh_core::AccessibilityValue {
                            min: Some(0.0),
                            max: Some(100.0),
                            now: Some(pct),
                            text: Some(format!("{}%", pct.round() as i32).into()),
                            ..Default::default()
                        }
                    })
                })
                .relative()
                .w_full()
                .h(h)
                .rounded(move || t.length(RADIUS_FULL))
                .overflow_hidden()
                .bg(move || t.color(PROGRESS_TRACK))
                .on_layout(move |bounds: &Bounds<Points>| {
                    let w = bounds.size.width.0;
                    if (w - track_w.get_untracked()).abs() > 1.0 && w > 1.0 {
                        track_w.set(w);
                    }
                })
                // Fixed-width GPU-translated capsule bar (0 Taffy layout reflows per frame)
                .child(when(
                    move || !is_indet.get(),
                    move || {
                        view()
                            .test_id("progress-linear-fill")
                            .absolute()
                            .inset_0()
                            .w_full()
                            .rounded(move || t.length(RADIUS_FULL))
                            .bg(move || t.color(PROGRESS_INDICATOR))
                            .bind_translate_x(&fill_tx)
                    },
                ))
                // Single indeterminate blue capsule bar sweeping smoothly left-to-right from `-bar_w`
                .child(when(
                    move || is_indet.get(),
                    move || {
                        view().absolute().inset_0().child(
                            view()
                                .test_id("progress-linear-shuttle")
                                .absolute()
                                .top(px(0.0))
                                .bottom(px(0.0))
                                .left(px(0.0))
                                .w(bar_w_px)
                                .rounded(move || t.length(RADIUS_FULL))
                                .bg(move || t.color(PROGRESS_INDICATOR))
                                .bind_translate_x(&shuttle_x),
                        )
                    },
                ))
                .into_element()
        }
    }
}
