//! `RangeSlider`: HyperOS / Miuix thick-capsule dual-thumb range slider with
//! live-drag isolation, bidirectional crossover ownership swap (zero deadlock
//! or start>end inversion), discrete `steps`, and continuous magnetic
//! `keyPoints` snapping (aligned with `compose-miuix-ui/miuix`).

use nsh_core::{TouchEvent, element::animated_value, prelude::*};

use crate::{
    components::{
        nav_transition::HorizontalLockGuard,
        slider::{
            SLIDER_ACTIVE, SLIDER_ACTIVE_DISABLED, SLIDER_HEIGHT, SLIDER_THUMB_SIZE, SLIDER_TRACK,
            SLIDER_TRACK_DISABLED, snap_slider_value, step_key_points,
        },
    },
    foundation::{
        haptics::SliderHapticTracker,
        motion::{FrameDriver, MotionTokens, SpringChannel, SpringSpec},
        size::hit_slop,
    },
    theme::{
        semantic::{
            DISABLED_ON_PRIMARY, ON_PRIMARY, RADIUS_FULL, SLIDER_KEY_POINT,
            SLIDER_KEY_POINT_FOREGROUND,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// RangeSlider enclosed thumb knob fill (`on-primary`, exact `compose-miuix-ui/miuix` `Slider.kt`).
    RANGE_SLIDER_THUMB: Color = "range-slider-thumb" => |t| t.color(ON_PRIMARY),
    /// RangeSlider disabled thumb knob fill (`disabled-on-primary`).
    RANGE_SLIDER_THUMB_DISABLED: Color = "range-slider-thumb-disabled" => |t| t.color(DISABLED_ON_PRIMARY),
}

/// Computes the next `(start, end, next_dragging_start)` tuple when dragging
/// either thumb with bidirectional crossover ownership swap (1:1 with `Slider.kt`).
/// Guarantees `start <= end` on every call and never deadlocks or flips values.
pub fn push_range_with_swap(
    cur_start: f64,
    cur_end: f64,
    dragging_start: bool,
    candidate: f64,
    min: f64,
    max: f64,
) -> (f64, f64, bool) {
    let lo = min.min(max);
    let hi = max.max(min);
    let s = cur_start.clamp(lo, hi).min(cur_end.clamp(lo, hi));
    let e = cur_end.clamp(lo, hi).max(s);
    let c = candidate.clamp(lo, hi);

    if dragging_start {
        if c > e {
            // Dragged start thumb past end: hand ownership to end thumb smoothly.
            (e, c, false)
        } else {
            (c, e, true)
        }
    } else if c < s {
        // Dragged end thumb past start: hand ownership to start thumb smoothly.
        (c, s, true)
    } else {
        (s, c, false)
    }
}

/// Legacy pure helper returning `(start, end)` with guaranteed `start <= end`.
pub fn push_range(
    cur_start: f64,
    cur_end: f64,
    dragging_start: bool,
    candidate: f64,
    min: f64,
    max: f64,
) -> (f64, f64) {
    let (s, e, _) = push_range_with_swap(cur_start, cur_end, dragging_start, candidate, min, max);
    (s, e)
}

/// The props of [`RangeSlider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RangeSliderProps {
    /// Controlled range start value (omit for uncontrolled mode).
    pub start: Prop<Option<f64>>,
    /// Controlled range end value (omit for uncontrolled mode).
    pub end: Prop<Option<f64>>,
    /// Initial start value when uncontrolled (`20.0` by default).
    #[prop(default = 20.0)]
    pub default_start: Prop<f64>,
    /// Initial end value when uncontrolled (`80.0` by default).
    #[prop(default = 80.0)]
    pub default_end: Prop<f64>,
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
    /// Optional key-point values drawn as subtle tick dots with magnetic snapping.
    #[prop(default)]
    pub key_points: Prop<Vec<f64>>,
    /// Strictly snap to `keyPoints` when `true`.
    #[prop(default)]
    pub snap_only: Prop<bool>,
    /// Magnetic snap threshold as fraction of range (`0.025` by default).
    #[prop(default = 0.025)]
    pub magnet_threshold: Prop<f64>,
    /// Disables dragging, presses, and keyboard adjustments.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible name for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`RangeSlider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RangeSliderEvent {
    /// Emitted continuously as the range changes (`start`, `end`).
    #[args(start, end)]
    Change(f64, f64),
    /// Emitted once when the drag or keyboard interaction finishes (`start`, `end`).
    #[args(start, end)]
    ChangeEnd(f64, f64),
}

/// HyperOS / Miuix thick-capsule dual-thumb range slider with live-drag isolation
/// and smooth bidirectional thumb crossover.
#[component]
pub fn RangeSlider(props: RangeSliderProps, cx: Scope<RangeSliderEvent>) -> impl IntoElement {
    let t = theme();
    let disabled = props.disabled;
    let min = props.min;
    let max = props.max;
    let step = props.step;
    let steps = props.steps;
    let show_key_points = props.show_key_points;
    let key_points = props.key_points;
    let snap_only = props.snap_only;
    let magnet_threshold = props.magnet_threshold;

    // Live internal range: during an active drag, visual position and push math
    // read from `live` so async/controlled parent updates never fight or invert the thumb.
    let init_s = props
        .start
        .get_untracked()
        .unwrap_or_else(|| props.default_start.get_untracked());
    let init_e = props
        .end
        .get_untracked()
        .unwrap_or_else(|| props.default_end.get_untracked());
    let live = signal((init_s.min(init_e), init_s.max(init_e)));
    let is_dragging = signal(false);
    let track_width = stored(0.0_f64);
    let dragging_start = stored(None::<bool>);
    let last_dragged_start = stored(true);
    let init_pts = key_points.get_untracked();
    let start_haptic = stored(SliderHapticTracker::new(
        init_s.min(init_e),
        min.get_untracked(),
        max.get_untracked(),
        steps.get_untracked(),
        &init_pts,
    ));
    let end_haptic = stored(SliderHapticTracker::new(
        init_s.max(init_e),
        min.get_untracked(),
        max.get_untracked(),
        steps.get_untracked(),
        &init_pts,
    ));

    effect(move || {
        let s_prop = props.start.get();
        let e_prop = props.end.get();
        untracked(|| {
            if !is_dragging.get_untracked()
                && let (Some(s), Some(e)) = (s_prop, e_prop)
            {
                let lo = min.get_untracked();
                let hi = max.get_untracked();
                let s = s.clamp(lo, hi);
                let e = e.clamp(lo, hi);
                live.set((s.min(e), s.max(e)));
            }
        });
    });

    let current_range = move || {
        let lo = min.get();
        let hi = max.get();
        let (s, e) = if is_dragging.get() {
            live.get()
        } else {
            match (props.start.get(), props.end.get()) {
                (Some(s), Some(e)) => (s, e),
                _ => live.get(),
            }
        };
        let s = s.clamp(lo, hi);
        let e = e.clamp(lo, hi);
        (s.min(e), s.max(e))
    };

    let quantize = move |raw: f64| -> (f64, bool) {
        let lo = min.get_untracked();
        let hi = max.get_untracked();
        let st_count = steps.get_untracked();
        if st_count > 0 {
            return (
                snap_slider_value(raw, lo, hi, st_count, &[], false, 0.0),
                false,
            );
        }
        let st = step.get_untracked();
        let stepped = if st > 0.0 {
            lo + ((raw - lo) / st).round() * st
        } else {
            raw
        };
        let pts = key_points.get_untracked();
        let snapped = snap_slider_value(
            stepped,
            lo,
            hi,
            0,
            &pts,
            snap_only.get_untracked(),
            magnet_threshold.get_untracked(),
        );
        let hit_kp = !pts.is_empty() && (snapped - stepped).abs() > 1e-4;
        (snapped, hit_kp)
    };

    let x_to_value = move |x: f64| -> (f64, bool) {
        let h = f64::from(t.length(SLIDER_HEIGHT).0);
        let inset = h * 0.5;
        let usable = (track_width.get() - h).max(1.0);
        let frac = ((x - inset) / usable).clamp(0.0, 1.0);
        let lo = min.get_untracked();
        let hi = max.get_untracked();
        quantize(lo + frac * (hi - lo))
    };

    let on_grant = move |ev: &ResponderEvent| {
        if disabled.get_untracked() {
            return;
        }
        let (cur_s, cur_e) = untracked(current_range);
        let (candidate, hit_kp) = x_to_value(f64::from(ev.location.x.0));
        let d_start = (candidate - cur_s).abs();
        let d_end = (candidate - cur_e).abs();
        let pick_start = if (d_start - d_end).abs() < 1e-6 {
            last_dragged_start.get()
        } else {
            d_start < d_end
        };
        is_dragging.set(true);
        let (ns, ne, next_is_start) = push_range_with_swap(
            cur_s,
            cur_e,
            pick_start,
            candidate,
            min.get_untracked(),
            max.get_untracked(),
        );
        dragging_start.replace(Some(next_is_start));
        last_dragged_start.replace(next_is_start);
        let pts = key_points.get_untracked();
        let active_val = if next_is_start { ns } else { ne };
        let tracker = if next_is_start {
            start_haptic
        } else {
            end_haptic
        };
        let _ = tracker.try_with(|tr| {
            tr.on_user_value(
                active_val,
                min.get_untracked(),
                max.get_untracked(),
                steps.get_untracked(),
                &pts,
                hit_kp,
            );
        });
        live.set((ns, ne));
        cx.emit(RangeSliderEvent::Change(ns, ne));
    };

    let on_move = move |ev: &ResponderEvent| {
        if disabled.get_untracked() {
            return;
        }
        let Some(is_start) = dragging_start.get() else {
            return;
        };
        let (cur_s, cur_e) = live.get_untracked();
        let (candidate, hit_kp) = x_to_value(f64::from(ev.location.x.0));
        let (ns, ne, next_is_start) = push_range_with_swap(
            cur_s,
            cur_e,
            is_start,
            candidate,
            min.get_untracked(),
            max.get_untracked(),
        );
        dragging_start.replace(Some(next_is_start));
        last_dragged_start.replace(next_is_start);
        if (ns - cur_s).abs() > 1e-9 || (ne - cur_e).abs() > 1e-9 {
            let pts = key_points.get_untracked();
            let active_val = if next_is_start { ns } else { ne };
            let tracker = if next_is_start {
                start_haptic
            } else {
                end_haptic
            };
            let _ = tracker.try_with(|tr| {
                tr.on_user_value(
                    active_val,
                    min.get_untracked(),
                    max.get_untracked(),
                    steps.get_untracked(),
                    &pts,
                    hit_kp,
                );
            });
            live.set((ns, ne));
            cx.emit(RangeSliderEvent::Change(ns, ne));
        }
    };

    let on_release = move |_ev: &ResponderEvent| {
        if dragging_start.replace(None).is_some() {
            let (s, e) = live.get_untracked();
            is_dragging.set(false);
            cx.emit(RangeSliderEvent::ChangeEnd(s, e));
        }
    };

    let active_fill = move || {
        if disabled.get() {
            t.color(SLIDER_ACTIVE_DISABLED)
        } else {
            t.color(SLIDER_ACTIVE)
        }
    };
    let thumb_knob = move || {
        if disabled.get() {
            t.color(RANGE_SLIDER_THUMB_DISABLED)
        } else {
            t.color(RANGE_SLIDER_THUMB)
        }
    };

    let start_frac_memo = computed(move || {
        let lo = min.get();
        let span = (max.get() - lo).max(1e-6);
        ((current_range().0 - lo) / span).clamp(0.0, 1.0) as f32
    });
    let end_frac_memo = computed(move || {
        let lo = min.get();
        let span = (max.get() - lo).max(1e-6);
        ((current_range().1 - lo) / span).clamp(0.0, 1.0) as f32
    });

    let track_w_sig = signal(0.0_f32);
    let init_s = start_frac_memo.get_untracked();
    let init_e = end_frac_memo.get_untracked();

    let display_s = signal(init_s);
    let display_e = signal(init_e);
    let s_ch = stored(SpringChannel::settled(init_s).with_threshold(0.0005));
    let e_ch = stored(SpringChannel::settled(init_e).with_threshold(0.0005));
    let range_driver = FrameDriver::new();
    let start_thumb_scale = animated_value(1.0);
    let end_thumb_scale = animated_value(1.0);
    let hovered_start = signal(false);
    let hovered_end = signal(false);
    let last_s = stored(init_s);
    let last_e = stored(init_e);

    let first_range = stored(true);
    effect(move || {
        let ns = start_frac_memo.get();
        let ne = end_frac_memo.get();
        untracked(|| {
            if first_range.get() {
                first_range.replace(false);
                display_s.set(ns);
                display_e.set(ne);
                let _ = s_ch.try_with(|c| c.snap(ns));
                let _ = e_ch.try_with(|c| c.snap(ne));
                return;
            }
            let _ps = last_s.get();
            let _pe = last_e.get();
            last_s.replace(ns);
            last_e.replace(ne);
            let laid_out = track_w_sig.get_untracked() > 1.0;
            if !laid_out || reduce_motion() {
                range_driver.stop();
                let _ = s_ch.try_with(|c| c.snap(ns));
                let _ = e_ch.try_with(|c| c.snap(ne));
                display_s.set(ns);
                display_e.set(ne);
            } else {
                let spec = SpringSpec::folme(0.96, 0.35);
                let _ = s_ch.try_with(|c| c.set_target(ns, spec));
                let _ = e_ch.try_with(|c| c.set_target(ne, spec));
                range_driver.start(move |dt| {
                    let Some((sv, sa)) = s_ch.try_with(|c| {
                        let m = c.step(dt);
                        (c.value, m)
                    }) else {
                        return false;
                    };
                    let Some((ev, ea)) = e_ch.try_with(|c| {
                        let m = c.step(dt);
                        (c.value, m)
                    }) else {
                        return false;
                    };
                    if !display_s.try_set(sv.clamp(0.0, 1.0)) {
                        return false;
                    }
                    if !display_e.try_set(ev.clamp(0.0, 1.0)) {
                        return false;
                    }
                    sa || ea
                });
            }
        });
    });

    // Scale each inner white dot independently on desktop hover (`<= 17.1px`) or active drag
    // (`Slider.kt:142`: `1.0 <-> 1.127`, `spring(0.60, 987)`).
    let thumb_bloom_state = computed(move || {
        let dis = disabled.get();
        let dragging = is_dragging.get();
        let drag_is_start = dragging && dragging_start.get() == Some(true);
        let drag_is_end = dragging && dragging_start.get() == Some(false);
        (
            !dis && (drag_is_start || (!dragging && hovered_start.get())),
            !dis && (drag_is_end || (!dragging && hovered_end.get())),
        )
    });
    let first_range_bloom = stored(true);
    effect(move || {
        let (s_on, e_on) = thumb_bloom_state.get();
        if first_range_bloom.get() {
            first_range_bloom.replace(false);
            return;
        }
        let s_target = if s_on { 1.127 } else { 1.0 };
        let e_target = if e_on { 1.127 } else { 1.0 };
        untracked(|| {
            if reduce_motion() {
                start_thumb_scale.set(s_target);
                end_thumb_scale.set(e_target);
            } else {
                let s = MotionTokens::slider_thumb_scale();
                let _ = start_thumb_scale.spring(s_target, s);
                let _ = end_thumb_scale.spring(e_target, s);
            }
        });
    });

    // Undistorted capsule bar spanning `[s*uw .. e*uw + 2*R]` + concentric white dots.
    let active_bar = view()
        .test_id("range-slider-active-fill")
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .left(move || {
            let h_px = f32::from(t.length(SLIDER_HEIGHT));
            let w = track_w_sig.get();
            if w > 1.0 {
                px(display_s.get() * (w - h_px).max(0.0))
            } else {
                px(0.0)
            }
        })
        .w(move || {
            let h_px = f32::from(t.length(SLIDER_HEIGHT));
            let w = track_w_sig.get();
            if w > 1.0 {
                let uw = (w - h_px).max(0.0);
                px((h_px + (display_e.get() - display_s.get()).max(0.0) * uw).min(w))
            } else {
                px(h_px)
            }
        })
        .rounded(move || t.length(RADIUS_FULL))
        .bg(active_fill)
        .pointer_events(PointerEvents::None);

    let start_thumb = view()
        .test_id("range-slider-start-thumb")
        .absolute()
        .top(px(0.0))
        .left(move || {
            let h_px = f32::from(t.length(SLIDER_HEIGHT));
            let w = track_w_sig.get();
            if w > 1.0 {
                px(display_s.get() * (w - h_px).max(0.0))
            } else {
                px(0.0)
            }
        })
        .w(move || t.length(SLIDER_HEIGHT))
        .h(move || t.length(SLIDER_HEIGHT))
        .items_center()
        .justify_center()
        .pointer_events(PointerEvents::None)
        .child(
            view()
                .w(move || t.length(SLIDER_THUMB_SIZE))
                .h(move || t.length(SLIDER_THUMB_SIZE))
                .rounded(move || t.length(RADIUS_FULL))
                .bg(thumb_knob)
                .origin_center()
                .bind_scale(&start_thumb_scale),
        );

    let end_thumb = view()
        .test_id("range-slider-end-thumb")
        .absolute()
        .top(px(0.0))
        .left(move || {
            let h_px = f32::from(t.length(SLIDER_HEIGHT));
            let w = track_w_sig.get();
            if w > 1.0 {
                px(display_e.get() * (w - h_px).max(0.0))
            } else {
                px(0.0)
            }
        })
        .w(move || t.length(SLIDER_HEIGHT))
        .h(move || t.length(SLIDER_HEIGHT))
        .items_center()
        .justify_center()
        .pointer_events(PointerEvents::None)
        .child(
            view()
                .w(move || t.length(SLIDER_THUMB_SIZE))
                .h(move || t.length(SLIDER_THUMB_SIZE))
                .rounded(move || t.length(RADIUS_FULL))
                .bg(thumb_knob)
                .origin_center()
                .bind_scale(&end_thumb_scale),
        );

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
        let (s, e) = current_range();
        let mut layer = view()
            .absolute()
            .inset_0()
            .pointer_events(PointerEvents::None);
        for p in pts {
            let frac = ((p - lo) / span).clamp(0.0, 1.0) as f32;
            let active = p >= s && p <= e;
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

    let hlock = HorizontalLockGuard::new();

    view()
        .relative()
        .w_full()
        .h(move || t.length(SLIDER_HEIGHT))
        .rounded(move || t.length(RADIUS_FULL))
        .overflow_hidden()
        .hit_slop(move || hit_slop(t, t.length(SLIDER_HEIGHT)))
        .on_touch(move |ev: &TouchEvent| hlock.on_touch(ev.phase, !disabled.get_untracked()))
        .bg(move || {
            if disabled.get() {
                t.color(SLIDER_TRACK_DISABLED)
            } else {
                t.color(SLIDER_TRACK)
            }
        })
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .optional_label(props.accessibility_label)
        .on_mouse_move(move |ev: &MouseEvent| {
            if disabled.get_untracked() {
                hovered_start.set(false);
                hovered_end.set(false);
                return;
            }
            let h_px = f32::from(t.length(SLIDER_HEIGHT));
            let r = h_px * 0.5;
            let uw = (track_w_sig.get_untracked() - h_px).max(1.0);
            let cx_s = r + display_s.get_untracked() * uw;
            let cx_e = r + display_e.get_untracked() * uw;
            let dy = ev.position.y.0 - r;
            let ds = ((ev.position.x.0 - cx_s).powi(2) + dy * dy).sqrt();
            let de = ((ev.position.x.0 - cx_e).powi(2) + dy * dy).sqrt();
            let (hs, he) = match (ds <= 17.1, de <= 17.1) {
                (true, true) => {
                    if ds <= de {
                        (true, false)
                    } else {
                        (false, true)
                    }
                }
                pair => pair,
            };
            if hovered_start.get_untracked() != hs {
                hovered_start.set(hs);
            }
            if hovered_end.get_untracked() != he {
                hovered_end.set(he);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered_start.set(false);
            hovered_end.set(false);
        })
        .on_layout(move |bounds: &Bounds<Points>| {
            let w = bounds.size.width.0;
            if w > 1.0 && (w - track_w_sig.get_untracked()).abs() > 0.5 {
                let first_layout = track_w_sig.get_untracked() <= 1.0;
                track_width.replace(f64::from(w));
                track_w_sig.set(w);
                if first_layout {
                    let s = start_frac_memo.get_untracked();
                    let e = end_frac_memo.get_untracked();
                    range_driver.stop();
                    let _ = s_ch.try_with(|c| c.snap(s));
                    let _ = e_ch.try_with(|c| c.snap(e));
                    display_s.set(s);
                    display_e.set(e);
                }
            }
        })
        .claim_touches(TouchClaim::on_start().ask(move |req: &ClaimRequest| {
            if !disabled.get_untracked() {
                req.claim();
            }
        }))
        .keep_touches(true)
        .on_responder_grant(on_grant)
        .on_responder_move(on_move)
        .on_responder_release(on_release)
        .on_responder_terminate(on_release)
        .child(active_bar)
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(move || t.length(SLIDER_HEIGHT) * 0.5)
                .right(move || t.length(SLIDER_HEIGHT) * 0.5)
                .pointer_events(PointerEvents::None)
                .child(key_point_layer),
        )
        .child(start_thumb)
        .child(end_thumb)
}
