//! `Slider` and `VerticalSlider`: HyperOS / Miuix thick-capsule sliders built on
//! `nsh_base::slider` for full keyboard/a11y parity, layered with native GPU
//! `AnimatedValue` fill & enclosed thumb physics aligned 1:1 with `Slider.kt`:
//! - Continuous drag follow: `spring(0.90, 1755.0)` (zero-lag 1:1 response).
//! - Track tap, discrete `steps`, keyboard step, and magnetic `keyPoints` capture:
//!   `spring(0.96, 322.0)` smooth glide (zero abrupt tick jumping).
//! - Thumb press bloom (`1.0 <-> 1.127`, `spring(0.60, 987.0)`).

use nsh_base::{SliderValue, slider as base_slider};
use nsh_core::{
    TouchEvent, TouchPhase,
    element::{Style, StyleRefinement, animated_value},
    geometry::Axis,
    prelude::*,
};

use crate::{
    components::nav_transition::HorizontalLockGuard,
    foundation::{
        haptics::SliderHapticTracker,
        motion::{FrameDriver, MotionTokens, SpringChannel, SpringSpec},
        size::hit_slop,
    },
    theme::{
        semantic::{
            DISABLED_ON_PRIMARY, DISABLED_PRIMARY_SLIDER, DISABLED_SECONDARY, ON_PRIMARY, PRIMARY,
            RADIUS_FULL, SLIDER_BACKGROUND, SLIDER_KEY_POINT, SLIDER_KEY_POINT_FOREGROUND,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// Thick HyperOS capsule track height (`28px`, exact `compose-miuix-ui/miuix` `SliderDefaults.MinHeight`).
    SLIDER_HEIGHT: Length = "slider-height" => |t| t.px(28.0),
    /// Inactive capsule track background (`slider-background`).
    SLIDER_TRACK: Color = "slider-track" => |t| t.color(SLIDER_BACKGROUND),
    /// Disabled inactive capsule track background (`disabled-secondary`).
    SLIDER_TRACK_DISABLED: Color = "slider-track-disabled" => |t| t.color(DISABLED_SECONDARY),
    /// Active filled capsule segment (`primary`).
    SLIDER_ACTIVE: Color = "slider-active" => |t| t.color(PRIMARY),
    /// Disabled active segment (`disabled-primary-slider`).
    SLIDER_ACTIVE_DISABLED: Color = "slider-active-disabled" => |t| t.color(DISABLED_PRIMARY_SLIDER),
    /// Enclosed circular thumb knob fill (`on-primary`, white dot inside the blue capsule).
    SLIDER_THUMB: Color = "slider-thumb" => |t| t.color(ON_PRIMARY),
    /// Disabled thumb knob fill (`disabled-on-primary`).
    SLIDER_THUMB_DISABLED: Color = "slider-thumb-disabled" => |t| t.color(DISABLED_ON_PRIMARY),
    /// Inner thumb knob diameter (`20px`, surrounded by `4px` active ring inside the `28px` capsule).
    SLIDER_THUMB_SIZE: Length = "slider-thumb-size" => |t| t.px(20.0),
}

/// Computes discrete step tick values when `steps > 0`.
pub fn step_key_points(min: f64, max: f64, steps: u32) -> Vec<f64> {
    if steps == 0 || max <= min {
        return Vec::new();
    }
    let span = max - min;
    (0..=steps)
        .map(|i| min + (f64::from(i) / f64::from(steps)) * span)
        .collect()
}

/// Snaps `value` to discrete `steps` when `steps > 0`, otherwise applies
/// continuous magnetic attraction to `key_points` only inside `threshold`
/// (or strictly when `snap_only` is `true`).
pub fn snap_slider_value(
    value: f64,
    min: f64,
    max: f64,
    steps: u32,
    key_points: &[f64],
    snap_only: bool,
    threshold: f64,
) -> f64 {
    let clamped = value.clamp(min, max);
    if steps > 0 && max > min {
        let step_size = (max - min) / f64::from(steps);
        let idx = ((clamped - min) / step_size).round();
        return (min + idx * step_size).clamp(min, max);
    }
    snap_to_key_points(clamped, min, max, key_points, snap_only, threshold)
}

/// Snaps `value` to the nearest point in `key_points` when `snap_only` is `true`
/// or when within `threshold` (fraction of `max - min`).
pub fn snap_to_key_points(
    value: f64,
    min: f64,
    max: f64,
    key_points: &[f64],
    snap_only: bool,
    threshold: f64,
) -> f64 {
    if key_points.is_empty() {
        return value.clamp(min, max);
    }
    let span = (max - min).abs().max(1e-6);
    let mut best = key_points[0];
    let mut best_dist = (best - value).abs();
    for &pt in &key_points[1..] {
        let d = (pt - value).abs();
        if d < best_dist {
            best_dist = d;
            best = pt;
        }
    }
    if snap_only || (best_dist / span) <= threshold.max(0.0) {
        best.clamp(min, max)
    } else {
        value.clamp(min, max)
    }
}

/// Unified damped-momentum slider spring (`MotionTokens::slider_settle()`, `spring(0.96, 322)`),
/// giving continuous, discrete, and magnetic sliders identical smooth momentum tracking.
pub(crate) fn choose_slider_spring(
    _prev_frac: f32,
    _next_frac: f32,
    _steps: u32,
    _snapped_to_key_point: bool,
) -> Spring {
    MotionTokens::slider_settle()
}

/// The props of [`Slider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    /// Controlled numeric value. Omit to let the slider manage its own value from `defaultValue`.
    pub value: Prop<Option<f64>>,
    /// Initial value when uncontrolled (`0.0` by default).
    #[prop(default)]
    pub default_value: Prop<f64>,
    /// Minimum bound (`0.0` by default).
    #[prop(default)]
    pub min: Prop<f64>,
    /// Maximum bound (`100.0` by default).
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Continuous step increment (`1.0` by default; overridden when `steps > 0`).
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// Number of discrete intervals (`0` = continuous). When `> 0`, snaps strictly to `steps + 1` ticks.
    #[prop(default)]
    pub steps: Prop<u32>,
    /// Shows tick dots at step positions when `steps > 0` (or at custom `keyPoints`).
    #[prop(default)]
    pub show_key_points: Prop<bool>,
    /// Optional custom key-point values drawn as subtle tick dots with magnetic snapping.
    #[prop(default)]
    pub key_points: Prop<Vec<f64>>,
    /// When `true` and `keyPoints` is non-empty, strictly snaps to the nearest key point.
    #[prop(default)]
    pub snap_only: Prop<bool>,
    /// Magnetic snap threshold as a fraction of total range (`0.025` = 2.5% by default).
    #[prop(default = 0.025)]
    pub magnet_threshold: Prop<f64>,
    /// Disables dragging, presses, and keyboard adjustments.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible name for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Slider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    /// Emitted continuously as the value changes.
    #[args(value)]
    Change(f64),
    /// Emitted once when the interaction finishes.
    #[args(value)]
    ChangeEnd(f64),
}

/// HyperOS / Miuix thick-capsule horizontal slider with native spring-interpolated
/// fill, magnetic keyPoint snap glide, and thumb press bloom.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let t = theme();
    let disabled = props.disabled;
    let internal = signal(props.default_value.get_untracked());
    let min = props.min;
    let max = props.max;
    let step = props.step;
    let steps = props.steps;
    let show_key_points = props.show_key_points;
    let key_points = props.key_points;
    let snap_only = props.snap_only;
    let magnet_threshold = props.magnet_threshold;

    let current_val = move || props.value.get().unwrap_or_else(|| internal.get());
    let frac_memo = computed(move || {
        let lo = min.get();
        let span = (max.get() - lo).max(1e-6);
        ((current_val() - lo) / span).clamp(0.0, 1.0) as f32
    });

    let track_w = signal(0.0_f32);
    let init_frac = frac_memo.get_untracked();
    let display_frac = signal(init_frac);
    let frac_ch = stored(SpringChannel::settled(init_frac).with_threshold(0.0005));
    let frac_driver = FrameDriver::new();
    // Keeps native GPU spring observability intact for tap/step/magnet jumps.
    let visual_frac = animated_value(init_frac);
    let thumb_scale = animated_value(1.0);
    let hovered_thumb = signal(false);
    let active_drag = signal(false);
    let last_frac = stored(init_frac);
    let last_magnet_snap = stored(false);
    let init_kps = key_points.get_untracked();
    let haptic_tracker = stored(SliderHapticTracker::new(
        props
            .value
            .get_untracked()
            .unwrap_or_else(|| props.default_value.get_untracked()),
        min.get_untracked(),
        max.get_untracked(),
        steps.get_untracked(),
        &init_kps,
    ));

    // Desktop hover / press / drag inner-dot bloom (`Slider.kt:142`: `1.0 <-> 1.127`, `spring(0.60, 987)`).
    let thumb_bloom =
        computed(move || !disabled.get() && (hovered_thumb.get() || active_drag.get()));
    let first_bloom = stored(true);
    effect(move || {
        let on = thumb_bloom.get();
        if first_bloom.get() {
            first_bloom.replace(false);
            return;
        }
        let target = if on { 1.127 } else { 1.0 };
        untracked(|| {
            if reduce_motion() {
                thumb_scale.set(target);
            } else {
                let _ = thumb_scale.spring(target, MotionTokens::slider_thumb_scale());
            }
        });
    });

    // Smooth single-source-of-truth tracking of `display_frac` so the active capsule width
    // `2*R + t * (W - 2*R)` and concentric white thumb center `R + t * (W - 2*R)` stay
    // locked to exact initial value on first layout (zero 0->init fly-in, zero ScaleX distortion).
    let first = stored(true);
    effect(move || {
        let next = frac_memo.get();
        untracked(|| {
            if first.get() {
                first.replace(false);
                display_frac.set(next);
                let _ = frac_ch.try_with(|c| c.snap(next));
                return;
            }
            let prev = last_frac.get();
            last_frac.replace(next);
            let snapped = last_magnet_snap.get();
            last_magnet_snap.replace(false);
            let laid_out = track_w.get_untracked() > 1.0;
            if !laid_out || reduce_motion() {
                frac_driver.stop();
                let _ = frac_ch.try_with(|c| c.snap(next));
                display_frac.set(next);
                visual_frac.set(next);
            } else {
                let s = choose_slider_spring(prev, next, steps.get_untracked(), snapped);
                let _ = visual_frac.spring(next, s);
                let spec = SpringSpec::folme(0.96, 0.35);
                let _ = frac_ch.try_with(|c| c.set_target(next, spec));
                frac_driver.start(move |dt| {
                    let Some((v, active)) = frac_ch.try_with(|c| {
                        let moving = c.step(dt);
                        (c.value, moving)
                    }) else {
                        return false;
                    };
                    if !display_frac.try_set(v.clamp(0.0, 1.0)) {
                        return false;
                    }
                    active
                });
            }
        });
    });

    let effective_step = move || {
        let s = steps.get();
        if s > 0 && max.get() > min.get() {
            (max.get() - min.get()) / f64::from(s)
        } else {
            step.get()
        }
    };

    let apply_snap = move |raw: f64| -> (f64, bool) {
        let pts = key_points.get_untracked();
        let snapped = snap_slider_value(
            raw,
            min.get_untracked(),
            max.get_untracked(),
            steps.get_untracked(),
            &pts,
            snap_only.get_untracked(),
            magnet_threshold.get_untracked(),
        );
        let hit_kp = !pts.is_empty() && (snapped - raw).abs() > 1e-4;
        (snapped, hit_kp)
    };

    // Keep `nsh_base::slider` transparent so it owns hit-testing, keyboard arrows, & a11y
    // while our native `AnimatedValue` visual layer renders smooth GPU spring motion above it.
    let mut inner = base_slider()
        .value(move || Some(SliderValue::Single(current_val())))
        .default_value(move || SliderValue::Single(props.default_value.get()))
        .min(min)
        .max(max)
        .step(effective_step)
        .disabled(disabled)
        .accessibility_label(props.accessibility_label)
        .on_change(move |v: &SliderValue| {
            let (s, hit_kp) = apply_snap(v.start());
            last_magnet_snap.replace(hit_kp);
            if !disabled.get_untracked() {
                active_drag.set(true);
                let pts = key_points.get_untracked();
                let _ = haptic_tracker.try_with(|tr| {
                    tr.on_user_value(
                        s,
                        min.get_untracked(),
                        max.get_untracked(),
                        steps.get_untracked(),
                        &pts,
                        hit_kp,
                    );
                });
            }
            if props.value.get_untracked().is_none() {
                internal.set(s);
            }
            cx.emit(SliderEvent::Change(s));
        })
        .on_change_end(move |v: &SliderValue| {
            let (s, hit_kp) = apply_snap(v.start());
            last_magnet_snap.replace(hit_kp);
            active_drag.set(false);
            if props.value.get_untracked().is_none() {
                internal.set(s);
            }
            cx.emit(SliderEvent::ChangeEnd(s));
        })
        .w_full()
        .h_full()
        .px(move || t.length(SLIDER_HEIGHT) * 0.5);

    {
        let parts = inner.__element().__props_mut();
        parts.track_style = Prop::from(IntoReactive::<Style>::into_reactive(move || {
            let h = t.length(SLIDER_HEIGHT);
            Style::from(StyleRefinement::default().w_full().h(h).justify_center())
        }));
        parts.indicator_style = Prop::from(IntoReactive::<Style>::into_reactive(move || {
            let h = t.length(SLIDER_HEIGHT);
            Style::from(
                StyleRefinement::default()
                    .w_full()
                    .h(h)
                    .bg(AdaptiveColor::TRANSPARENT),
            )
        }));
        parts.range_style = Prop::from(IntoReactive::<Style>::into_reactive(|| {
            Style::from(
                StyleRefinement::default()
                    .h_full()
                    .bg(AdaptiveColor::TRANSPARENT),
            )
        }));
        parts.thumb_style = Prop::from(IntoReactive::<Style>::into_reactive(move || {
            let h = t.length(SLIDER_HEIGHT);
            Style::from(
                StyleRefinement::default()
                    .w(h)
                    .h(h)
                    .bg(AdaptiveColor::TRANSPARENT),
            )
        }));
    }

    let active_fill = move || {
        if disabled.get() {
            t.color(SLIDER_ACTIVE_DISABLED)
        } else {
            t.color(SLIDER_ACTIVE)
        }
    };
    let thumb_knob = move || {
        if disabled.get() {
            t.color(SLIDER_THUMB_DISABLED)
        } else {
            t.color(SLIDER_THUMB)
        }
    };

    let key_point_layer = dynamic(move || {
        let custom = key_points.get();
        let lo = min.get();
        let hi = max.get();
        let pts = if !custom.is_empty() {
            custom
        } else if show_key_points.get() && steps.get() > 0 {
            step_key_points(lo, hi, steps.get())
        } else {
            return None;
        };
        let span = (hi - lo).max(1e-6);
        let cur = current_val();
        let mut layer = view()
            .absolute()
            .top(px(0.0))
            .bottom(px(0.0))
            .left(move || t.length(SLIDER_HEIGHT) * 0.5)
            .right(move || t.length(SLIDER_HEIGHT) * 0.5)
            .pointer_events(PointerEvents::None);
        for p in pts {
            let frac = ((p - lo) / span).clamp(0.0, 1.0) as f32;
            let active = p <= cur;
            layer = layer.child(
                view()
                    .absolute()
                    .top(relative(0.5))
                    .left(relative(frac))
                    .translate_x(relative(-0.5))
                    .translate_y(relative(-0.5))
                    .w(px(6.0))
                    .h(px(6.0))
                    .rounded(move || t.length(RADIUS_FULL))
                    .bg(move || {
                        if active {
                            t.color(SLIDER_KEY_POINT_FOREGROUND)
                        } else {
                            t.color(SLIDER_KEY_POINT)
                        }
                    }),
            );
        }
        Some(layer)
    });

    // Undistorted rounded capsule fill (`w = 2*R + t * (W - 2*R)`) + strictly concentric white thumb
    // (`center_x = R + t * (W - 2*R)`): exact on frame 0 and across all `0%..100%` values.
    let visual_layer = view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .child(
            view()
                .test_id("slider-active-fill")
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .bottom(px(0.0))
                .w(move || {
                    let h_px = f32::from(t.length(SLIDER_HEIGHT));
                    let w = track_w.get();
                    let frac = display_frac.get();
                    if w > 1.0 {
                        let uw = (w - h_px).max(0.0);
                        Length::from(px((h_px + frac * uw).min(w)))
                    } else {
                        Length::from(relative(frac))
                    }
                })
                .rounded(move || t.length(RADIUS_FULL))
                .bg(active_fill),
        )
        .child(
            view()
                .test_id("slider-thumb")
                .absolute()
                .top(px(0.0))
                .w(move || t.length(SLIDER_HEIGHT))
                .h(move || t.length(SLIDER_HEIGHT))
                .left(move || {
                    let h_px = f32::from(t.length(SLIDER_HEIGHT));
                    let w = track_w.get();
                    let frac = display_frac.get();
                    if w > 1.0 {
                        let uw = (w - h_px).max(0.0);
                        Length::from(px(frac * uw))
                    } else {
                        Length::from(px(0.0))
                    }
                })
                .items_center()
                .justify_center()
                .child(
                    view()
                        .w(move || t.length(SLIDER_THUMB_SIZE))
                        .h(move || t.length(SLIDER_THUMB_SIZE))
                        .rounded(move || t.length(RADIUS_FULL))
                        .bg(thumb_knob)
                        .origin_center()
                        .bind_scale(&thumb_scale),
                ),
        );

    let hlock = HorizontalLockGuard::new();

    view()
        .test_id("slider-track")
        .relative()
        .w_full()
        .h(move || t.length(SLIDER_HEIGHT))
        .rounded(move || t.length(RADIUS_FULL))
        .overflow_hidden()
        .hit_slop(move || hit_slop(t, t.length(SLIDER_HEIGHT)))
        .on_touch(move |ev: &TouchEvent| {
            hlock.on_touch(ev.phase, !disabled.get_untracked());
            if ev.phase == TouchPhase::Cancel {
                active_drag.set(false);
            }
        })
        .bg(move || {
            if disabled.get() {
                t.color(SLIDER_TRACK_DISABLED)
            } else {
                t.color(SLIDER_TRACK)
            }
        })
        .on_mouse_move(move |ev: &MouseEvent| {
            let h_px = f32::from(t.length(SLIDER_HEIGHT));
            let r = h_px * 0.5;
            let uw = (track_w.get_untracked() - h_px).max(1.0);
            let cx = r + display_frac.get_untracked() * uw;
            let dx = ev.position.x.0 - cx;
            let dy = ev.position.y.0 - r;
            let hit = !disabled.get_untracked() && (dx * dx + dy * dy).sqrt() <= 17.1;
            if hovered_thumb.get_untracked() != hit {
                hovered_thumb.set(hit);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered_thumb.set(false))
        .on_press_down(move |_: &PressEvent| {
            if !disabled.get_untracked() {
                active_drag.set(true);
            }
        })
        .on_press_up(move |_: &PressEvent| active_drag.set(false))
        .on_layout(move |bounds: &Bounds<Points>| {
            let w = bounds.size.width.0;
            if w > 1.0 && (w - track_w.get_untracked()).abs() > 0.5 {
                let first_layout = track_w.get_untracked() <= 1.0;
                track_w.set(w);
                if first_layout {
                    let cur = frac_memo.get_untracked();
                    frac_driver.stop();
                    let _ = frac_ch.try_with(|c| c.snap(cur));
                    display_frac.set(cur);
                    visual_frac.set(cur);
                }
            }
        })
        .child(visual_layer)
        .child(key_point_layer)
        .child(inner)
}

/// The props of [`VerticalSlider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VerticalSliderProps {
    /// Controlled numeric value. Omit for uncontrolled mode.
    pub value: Prop<Option<f64>>,
    /// Initial value when uncontrolled (`50.0` by default).
    #[prop(default = 50.0)]
    pub default_value: Prop<f64>,
    /// Minimum bound (`0.0` by default).
    #[prop(default)]
    pub min: Prop<f64>,
    /// Maximum bound (`100.0` by default).
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Continuous step increment (`1.0` by default; overridden when `steps > 0`).
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// Number of discrete intervals (`0` = continuous).
    #[prop(default)]
    pub steps: Prop<u32>,
    /// Shows tick dots at step positions when `steps > 0`.
    #[prop(default)]
    pub show_key_points: Prop<bool>,
    /// Optional custom key-point values with magnetic snapping.
    #[prop(default)]
    pub key_points: Prop<Vec<f64>>,
    /// Strictly snap to `keyPoints` when `true`.
    #[prop(default)]
    pub snap_only: Prop<bool>,
    /// Magnetic snap threshold as a fraction of range (`0.025` by default).
    #[prop(default = 0.025)]
    pub magnet_threshold: Prop<f64>,
    /// Track height in points (`180` by default).
    #[prop(default = 180.0)]
    pub height: Prop<f32>,
    /// Disables dragging and keyboard adjustments.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible label for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// HyperOS / Miuix thick-capsule vertical slider (`28px` wide) with native GPU
/// spring interpolation on drag, tap, discrete steps, and magnetic keyPoints.
#[component]
pub fn VerticalSlider(props: VerticalSliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let t = theme();
    let disabled = props.disabled;
    let internal = signal(props.default_value.get_untracked());
    let min = props.min;
    let max = props.max;
    let step = props.step;
    let steps = props.steps;
    let show_key_points = props.show_key_points;
    let key_points = props.key_points;
    let snap_only = props.snap_only;
    let magnet_threshold = props.magnet_threshold;

    let current_val = move || props.value.get().unwrap_or_else(|| internal.get());
    let frac_memo = computed(move || {
        let lo = min.get();
        let span = (max.get() - lo).max(1e-6);
        ((current_val() - lo) / span).clamp(0.0, 1.0) as f32
    });

    let track_h_sig = signal(0.0_f32);
    let init_frac = frac_memo.get_untracked();
    let display_frac = signal(init_frac);
    let frac_ch = stored(SpringChannel::settled(init_frac).with_threshold(0.0005));
    let frac_driver = FrameDriver::new();
    let visual_frac = animated_value(init_frac);
    let thumb_scale = animated_value(1.0);
    let hovered_thumb = signal(false);
    let active_drag = signal(false);
    let last_frac = stored(init_frac);
    let last_magnet_snap = stored(false);
    let init_kps = key_points.get_untracked();
    let haptic_tracker = stored(SliderHapticTracker::new(
        props
            .value
            .get_untracked()
            .unwrap_or_else(|| props.default_value.get_untracked()),
        min.get_untracked(),
        max.get_untracked(),
        steps.get_untracked(),
        &init_kps,
    ));

    let thumb_bloom =
        computed(move || !disabled.get() && (hovered_thumb.get() || active_drag.get()));
    let first_bloom = stored(true);
    effect(move || {
        let on = thumb_bloom.get();
        if first_bloom.get() {
            first_bloom.replace(false);
            return;
        }
        let target = if on { 1.127 } else { 1.0 };
        untracked(|| {
            if reduce_motion() {
                thumb_scale.set(target);
            } else {
                let _ = thumb_scale.spring(target, MotionTokens::slider_thumb_scale());
            }
        });
    });

    let first = stored(true);
    effect(move || {
        let next = frac_memo.get();
        untracked(|| {
            if first.get() {
                first.replace(false);
                display_frac.set(next);
                let _ = frac_ch.try_with(|c| c.snap(next));
                return;
            }
            let prev = last_frac.get();
            last_frac.replace(next);
            let snapped = last_magnet_snap.get();
            last_magnet_snap.replace(false);
            let laid_out = track_h_sig.get_untracked() > 1.0;
            if !laid_out || reduce_motion() {
                frac_driver.stop();
                let _ = frac_ch.try_with(|c| c.snap(next));
                display_frac.set(next);
                visual_frac.set(next);
            } else {
                let s = choose_slider_spring(prev, next, steps.get_untracked(), snapped);
                let _ = visual_frac.spring(next, s);
                let spec = SpringSpec::folme(0.96, 0.35);
                let _ = frac_ch.try_with(|c| c.set_target(next, spec));
                frac_driver.start(move |dt| {
                    let Some((v, active)) = frac_ch.try_with(|c| {
                        let moving = c.step(dt);
                        (c.value, moving)
                    }) else {
                        return false;
                    };
                    if !display_frac.try_set(v.clamp(0.0, 1.0)) {
                        return false;
                    }
                    active
                });
            }
        });
    });

    let effective_step = move || {
        let s = steps.get();
        if s > 0 && max.get() > min.get() {
            (max.get() - min.get()) / f64::from(s)
        } else {
            step.get()
        }
    };

    let apply_snap = move |raw: f64| -> (f64, bool) {
        let pts = key_points.get_untracked();
        let snapped = snap_slider_value(
            raw,
            min.get_untracked(),
            max.get_untracked(),
            steps.get_untracked(),
            &pts,
            snap_only.get_untracked(),
            magnet_threshold.get_untracked(),
        );
        let hit_kp = !pts.is_empty() && (snapped - raw).abs() > 1e-4;
        (snapped, hit_kp)
    };

    let mut inner = base_slider()
        .axis(Axis::Vertical)
        .value(move || Some(SliderValue::Single(current_val())))
        .default_value(move || SliderValue::Single(props.default_value.get()))
        .min(min)
        .max(max)
        .step(effective_step)
        .disabled(disabled)
        .accessibility_label(props.accessibility_label)
        .on_change(move |v: &SliderValue| {
            let (s, hit_kp) = apply_snap(v.start());
            last_magnet_snap.replace(hit_kp);
            if !disabled.get_untracked() {
                active_drag.set(true);
                let pts = key_points.get_untracked();
                let _ = haptic_tracker.try_with(|tr| {
                    tr.on_user_value(
                        s,
                        min.get_untracked(),
                        max.get_untracked(),
                        steps.get_untracked(),
                        &pts,
                        hit_kp,
                    );
                });
            }
            if props.value.get_untracked().is_none() {
                internal.set(s);
            }
            cx.emit(SliderEvent::Change(s));
        })
        .on_change_end(move |v: &SliderValue| {
            let (s, hit_kp) = apply_snap(v.start());
            last_magnet_snap.replace(hit_kp);
            active_drag.set(false);
            if props.value.get_untracked().is_none() {
                internal.set(s);
            }
            cx.emit(SliderEvent::ChangeEnd(s));
        })
        .w_full()
        .h_full()
        .py(move || t.length(SLIDER_HEIGHT) * 0.5);

    {
        let parts = inner.__element().__props_mut();
        parts.track_style = Prop::from(IntoReactive::<Style>::into_reactive(move || {
            let w = t.length(SLIDER_HEIGHT);
            Style::from(StyleRefinement::default().w(w).h_full().items_center())
        }));
        parts.indicator_style = Prop::from(IntoReactive::<Style>::into_reactive(move || {
            let w = t.length(SLIDER_HEIGHT);
            Style::from(
                StyleRefinement::default()
                    .w(w)
                    .h_full()
                    .bg(AdaptiveColor::TRANSPARENT),
            )
        }));
        parts.range_style = Prop::from(IntoReactive::<Style>::into_reactive(|| {
            Style::from(
                StyleRefinement::default()
                    .w_full()
                    .bg(AdaptiveColor::TRANSPARENT),
            )
        }));
        parts.thumb_style = Prop::from(IntoReactive::<Style>::into_reactive(move || {
            let w = t.length(SLIDER_HEIGHT);
            Style::from(
                StyleRefinement::default()
                    .w(w)
                    .h(w)
                    .bg(AdaptiveColor::TRANSPARENT),
            )
        }));
    }

    let active_fill = move || {
        if disabled.get() {
            t.color(SLIDER_ACTIVE_DISABLED)
        } else {
            t.color(SLIDER_ACTIVE)
        }
    };
    let thumb_knob = move || {
        if disabled.get() {
            t.color(SLIDER_THUMB_DISABLED)
        } else {
            t.color(SLIDER_THUMB)
        }
    };

    let key_point_layer = dynamic(move || {
        let custom = key_points.get();
        let lo = min.get();
        let hi = max.get();
        let pts = if !custom.is_empty() {
            custom
        } else if show_key_points.get() && steps.get() > 0 {
            step_key_points(lo, hi, steps.get())
        } else {
            return None;
        };
        let span = (hi - lo).max(1e-6);
        let cur = current_val();
        let mut layer = view()
            .absolute()
            .left(px(0.0))
            .right(px(0.0))
            .top(move || t.length(SLIDER_HEIGHT) * 0.5)
            .bottom(move || t.length(SLIDER_HEIGHT) * 0.5)
            .pointer_events(PointerEvents::None);
        for p in pts {
            let frac = 1.0_f32 - ((p - lo) / span).clamp(0.0, 1.0) as f32;
            let active = p <= cur;
            layer = layer.child(
                view()
                    .absolute()
                    .left(relative(0.5))
                    .top(relative(frac))
                    .translate_x(relative(-0.5))
                    .translate_y(relative(-0.5))
                    .w(px(6.0))
                    .h(px(6.0))
                    .rounded(move || t.length(RADIUS_FULL))
                    .bg(move || {
                        if active {
                            t.color(SLIDER_KEY_POINT_FOREGROUND)
                        } else {
                            t.color(SLIDER_KEY_POINT)
                        }
                    }),
            );
        }
        Some(layer)
    });

    let visual_layer = view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .child(
            view()
                .absolute()
                .left(px(0.0))
                .right(px(0.0))
                .bottom(px(0.0))
                .h(move || {
                    let w_px = f32::from(t.length(SLIDER_HEIGHT));
                    let total_h = track_h_sig.get();
                    let eff_h = if total_h > 1.0 {
                        total_h
                    } else {
                        props.height.get().max(80.0)
                    };
                    let uh = (eff_h - w_px).max(0.0);
                    px((w_px + display_frac.get() * uh).min(eff_h))
                })
                .rounded(move || t.length(RADIUS_FULL))
                .bg(active_fill),
        )
        .child(
            view()
                .absolute()
                .left(px(0.0))
                .bottom(move || {
                    let w_px = f32::from(t.length(SLIDER_HEIGHT));
                    let total_h = track_h_sig.get();
                    let eff_h = if total_h > 1.0 {
                        total_h
                    } else {
                        props.height.get().max(80.0)
                    };
                    let uh = (eff_h - w_px).max(0.0);
                    px(display_frac.get() * uh)
                })
                .w(move || t.length(SLIDER_HEIGHT))
                .h(move || t.length(SLIDER_HEIGHT))
                .items_center()
                .justify_center()
                .child(
                    view()
                        .w(move || t.length(SLIDER_THUMB_SIZE))
                        .h(move || t.length(SLIDER_THUMB_SIZE))
                        .rounded(move || t.length(RADIUS_FULL))
                        .bg(thumb_knob)
                        .origin_center()
                        .bind_scale(&thumb_scale),
                ),
        );

    view()
        .relative()
        .w(move || t.length(SLIDER_HEIGHT))
        .h(move || px(props.height.get().max(80.0)))
        .rounded(move || t.length(RADIUS_FULL))
        .overflow_hidden()
        .hit_slop(move || hit_slop(t, t.length(SLIDER_HEIGHT)))
        .on_touch(move |ev: &TouchEvent| {
            if ev.phase == TouchPhase::Cancel {
                active_drag.set(false);
            }
        })
        .bg(move || {
            if disabled.get() {
                t.color(SLIDER_TRACK_DISABLED)
            } else {
                t.color(SLIDER_TRACK)
            }
        })
        .on_mouse_move(move |ev: &MouseEvent| {
            let w_px = f32::from(t.length(SLIDER_HEIGHT));
            let r = w_px * 0.5;
            let uh = (track_h_sig.get_untracked() - w_px).max(1.0);
            let cy = r + (1.0 - display_frac.get_untracked()) * uh;
            let dx = ev.position.x.0 - r;
            let dy = ev.position.y.0 - cy;
            let hit = !disabled.get_untracked() && (dx * dx + dy * dy).sqrt() <= 17.1;
            if hovered_thumb.get_untracked() != hit {
                hovered_thumb.set(hit);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered_thumb.set(false))
        .on_press_down(move |_: &PressEvent| {
            if !disabled.get_untracked() {
                active_drag.set(true);
            }
        })
        .on_press_up(move |_: &PressEvent| active_drag.set(false))
        .on_layout(move |bounds: &Bounds<Points>| {
            let h_val = bounds.size.height.0;
            if h_val > 1.0 && (h_val - track_h_sig.get_untracked()).abs() > 0.5 {
                let first_layout = track_h_sig.get_untracked() <= 1.0;
                track_h_sig.set(h_val);
                if first_layout {
                    let cur = frac_memo.get_untracked();
                    frac_driver.stop();
                    let _ = frac_ch.try_with(|c| c.snap(cur));
                    display_frac.set(cur);
                    visual_frac.set(cur);
                }
            }
        })
        .child(visual_layer)
        .child(key_point_layer)
        .child(inner)
}
