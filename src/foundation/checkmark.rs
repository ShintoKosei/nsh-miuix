//! Shared native animated checkmarks aligned 1:1 with `compose-miuix-ui/miuix`:
//! - [`animated_checkbox_checkmark_view`]: exact `Checkbox.kt` `23×23` viewport,
//!   `(5.0, 9.4) -> (10.3, 14.9) -> (17.9, 5.1)`, `strokeWidth = 0.09 * size`,
//!   `trimStart = 0.186`, `trimEnd = 0.803` (`0.85` overshoot peak at `200ms`), and
//!   `crossCenterGravitation` morph into the indeterminate dash `—`.
//! - [`animated_checkmark_view`]: exact `RadioButton.kt` (`56×56`, `M 10.9 29 L 23.1 40.8 L 44 16`,
//!   `strokeWidth = 7/56 * size = 0.125 * size`) for `RadioButtonPreference`, `DropdownMenuItem`,
//!   `DropdownPreference`, `SpinnerPreference`, and TSX dialog rows.

use nsh_core::{
    SvgPaint,
    canvas::{Drawing, LineCap, LineJoin},
    element::Painter,
    prelude::*,
};

use crate::foundation::motion::{FrameDriver, TimingChannel};

// Exact `Checkbox.kt:181-199` (`23x23` viewport, center `11.5`).
const CB_VP: f32 = 23.0;
const CB_CENTER: f32 = 11.5;
const CB_P0: (f32, f32) = (5.0, 9.4);
const CB_P1: (f32, f32) = (10.3, 14.9);
const CB_P2: (f32, f32) = (17.9, 5.1);

// Exact `RadioButton.kt:130-148` (`56x56` viewport, stroke `7/56 = 0.125 * size`).
const RB_VP: f32 = 56.0;
const RB_P0: (f32, f32) = (10.9, 29.0);
const RB_P1: (f32, f32) = (23.1, 40.8);
const RB_P2: (f32, f32) = (44.0, 16.0);
const RB_SEG1: f32 = 16.972_92;
const RB_SEG2: f32 = 32.432_236;
const RB_TOTAL: f32 = RB_SEG1 + RB_SEG2;
const RB_DASH_HALF: f32 = 10.4;

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Draws `Checkbox.kt:244-312` trimmed checkmark / gravitation indeterminate dash.
fn build_checkbox_drawing(
    size: f32,
    stroke_width: f32,
    alpha: f32,
    trim_start: f32,
    trim_end: f32,
    gravitation: f32,
) -> Drawing {
    if alpha <= 0.005 || trim_end <= trim_start + 0.002 {
        return Drawing::default();
    }
    let s = size / CB_VP;
    let g = gravitation.clamp(0.0, 1.0);
    let sx = CB_P0.0 * s;
    let sy = lerp(CB_P0.1, CB_CENTER, g) * s;
    let mx = lerp(CB_P1.0, CB_CENTER, g) * s;
    let my = lerp(CB_P1.1, CB_CENTER, g) * s;
    let ex = CB_P2.0 * s;
    let ey = lerp(CB_P2.1, CB_CENTER, g) * s;

    let seg1 = (mx - sx).hypot(my - sy);
    let seg2 = (ex - mx).hypot(ey - my);
    let total = seg1 + seg2;
    if total <= 0.001 {
        return Drawing::default();
    }

    let start_d = total * trim_start.clamp(0.0, 1.0);
    let end_d = total * trim_end.clamp(0.0, 1.0);
    if end_d <= start_d {
        return Drawing::default();
    }

    let mut p = Painter::new()
        .stroke_style_from_view(SvgPaint::CurrentColor)
        .line_width(px(stroke_width))
        .line_cap(LineCap::Round)
        .line_join(LineJoin::Round)
        .save()
        .global_alpha(alpha.clamp(0.0, 1.0))
        .begin_path();

    let mut started = false;
    if start_d < seg1 && end_d > 0.0 && seg1 > 0.001 {
        let r0 = (start_d / seg1).clamp(0.0, 1.0);
        let r1 = (end_d / seg1).clamp(0.0, 1.0);
        p = p
            .move_to(px(lerp(sx, mx, r0)), px(lerp(sy, my, r0)))
            .line_to(px(lerp(sx, mx, r1)), px(lerp(sy, my, r1)));
        started = true;
    }

    if end_d > seg1 && seg2 > 0.001 {
        let r0 = ((start_d - seg1) / seg2).clamp(0.0, 1.0);
        let r1 = ((end_d - seg1) / seg2).clamp(0.0, 1.0);
        let x1 = lerp(mx, ex, r1);
        let y1 = lerp(my, ey, r1);
        if started {
            p = p.line_to(px(x1), px(y1));
        } else {
            p = p
                .move_to(px(lerp(mx, ex, r0)), px(lerp(my, ey, r0)))
                .line_to(px(x1), px(y1));
        }
    }

    p.stroke().restore().finish()
}

/// Draws `RadioButton.kt:129-160` (`56×56`, `stroke = 7/56 * size`) list checkmark.
fn build_list_checkmark_drawing(
    size: f32,
    stroke_width: f32,
    check_trim: f32,
    check_alpha: f32,
    dash_trim: f32,
    dash_alpha: f32,
) -> Drawing {
    let draw_check = check_alpha > 0.005 && check_trim > 0.005;
    let draw_dash = dash_alpha > 0.005 && dash_trim > 0.005;
    if !draw_check && !draw_dash {
        return Drawing::default();
    }

    let s = size / RB_VP;
    let mut p = Painter::new()
        .stroke_style_from_view(SvgPaint::CurrentColor)
        .line_width(px(stroke_width))
        .line_cap(LineCap::Round)
        .line_join(LineJoin::Round);

    if draw_check {
        let dist = check_trim.clamp(0.0, 1.0) * RB_TOTAL;
        p = p
            .save()
            .global_alpha(check_alpha.clamp(0.0, 1.0))
            .begin_path()
            .move_to(px(RB_P0.0 * s), px(RB_P0.1 * s));
        if dist <= RB_SEG1 {
            let t = (dist / RB_SEG1).clamp(0.0, 1.0);
            p = p.line_to(
                px(lerp(RB_P0.0, RB_P1.0, t) * s),
                px(lerp(RB_P0.1, RB_P1.1, t) * s),
            );
        } else {
            let t = ((dist - RB_SEG1) / RB_SEG2).clamp(0.0, 1.0);
            p = p.line_to(px(RB_P1.0 * s), px(RB_P1.1 * s)).line_to(
                px(lerp(RB_P1.0, RB_P2.0, t) * s),
                px(lerp(RB_P1.1, RB_P2.1, t) * s),
            );
        }
        p = p.stroke().restore();
    }

    if draw_dash {
        let half = RB_DASH_HALF * dash_trim.clamp(0.0, 1.0);
        p = p
            .save()
            .global_alpha(dash_alpha.clamp(0.0, 1.0))
            .begin_path()
            .move_to(px((28.0 - half) * s), px(28.0 * s))
            .line_to(px((28.0 + half) * s), px(28.0 * s))
            .stroke()
            .restore();
    }

    p.finish()
}

#[derive(Clone, Copy)]
struct CheckboxAnim {
    alpha: TimingChannel,
    trim_start: TimingChannel,
    trim_end: TimingChannel,
    overshoot_pending: bool,
    gravitation: TimingChannel,
}

impl CheckboxAnim {
    fn new(on: bool, indeterminate: bool) -> Self {
        Self {
            alpha: TimingChannel::settled(if on { 1.0 } else { 0.0 }),
            trim_start: TimingChannel::settled(if on { 0.186 } else { 0.1 }),
            trim_end: TimingChannel::settled(if on { 0.803 } else { 0.1 }),
            overshoot_pending: false,
            gravitation: TimingChannel::settled(if indeterminate { 1.0 } else { 0.0 }),
        }
    }
}

/// Renders the exact `Checkbox.kt` circular checkbox checkmark (`23×23` trimmed `[0.186, 0.803]`,
/// `strokeWidth = 0.09 * size`) with `crossCenterGravitation` indeterminate dash morph.
pub(crate) fn animated_checkbox_checkmark_view(
    checked: impl Fn() -> bool + Copy + 'static,
    indeterminate: impl Fn() -> bool + Copy + 'static,
    size: f32,
) -> impl IntoElement {
    let init_ind = untracked(indeterminate);
    let init_on = untracked(checked) || init_ind;
    let stroke_width = size * 0.09;

    let anim = stored(CheckboxAnim::new(init_on, init_ind));
    let driver = FrameDriver::new();

    let alpha_s = signal(if init_on { 1.0_f32 } else { 0.0_f32 });
    let start_s = signal(if init_on { 0.186_f32 } else { 0.1_f32 });
    let end_s = signal(if init_on { 0.803_f32 } else { 0.1_f32 });
    let grav_s = signal(if init_ind { 1.0_f32 } else { 0.0_f32 });

    let state_memo = computed(move || {
        let ind = indeterminate();
        let on = checked() || ind;
        (on, ind)
    });

    let first = stored(true);
    let prev = stored((init_on, init_ind));
    effect(move || {
        let (on, ind) = state_memo.get();
        if first.get() {
            first.replace(false);
            prev.replace((on, ind));
            return;
        }
        let (was_on, was_ind) = prev.get();
        if was_on == on && was_ind == ind {
            return;
        }
        prev.replace((on, ind));

        untracked(|| {
            if reduce_motion() {
                driver.stop();
                let a = if on { 1.0 } else { 0.0 };
                let ts = if on { 0.186 } else { 0.1 };
                let te = if on { 0.803 } else { 0.1 };
                let g = if ind { 1.0 } else { 0.0 };
                anim.with(|st| {
                    st.alpha.snap(a);
                    st.trim_start.snap(ts);
                    st.trim_end.snap(te);
                    st.overshoot_pending = false;
                    st.gravitation.snap(g);
                });
                alpha_s.set(a);
                start_s.set(ts);
                end_s.set(te);
                grav_s.set(g);
                return;
            }

            anim.with(|st| {
                if on != was_on {
                    if on {
                        // Exact `Checkbox.kt:86-127`: 10ms alpha, 200ms start trim, 200ms->0.85 + 100ms->0.803 end trim.
                        st.alpha.start(1.0, 10.0, 0.0, Easing::EaseOut);
                        st.trim_start.start(0.186, 200.0, 0.0, Easing::EaseOut);
                        st.trim_end.start(0.85, 200.0, 0.0, Easing::EaseOut);
                        st.overshoot_pending = true;
                    } else {
                        st.overshoot_pending = false;
                        st.alpha.start(0.0, 150.0, 0.0, Easing::EaseOut);
                        st.trim_start.start(0.1, 300.0, 0.0, Easing::EaseOut);
                        st.trim_end.start(0.1, 300.0, 0.0, Easing::EaseOut);
                    }
                }
                if ind != was_ind {
                    if ind {
                        st.gravitation.start(1.0, 200.0, 0.0, Easing::EaseOut);
                    } else {
                        st.gravitation.start(0.0, 150.0, 0.0, Easing::EaseOut);
                    }
                }
            });

            driver.start(move |dt| {
                let Some((a, ts, te, g, active)) = anim.try_with(|st| {
                    let mut moving = false;
                    moving |= st.alpha.step(dt);
                    moving |= st.trim_start.step(dt);
                    let end_moving = st.trim_end.step(dt);
                    moving |= end_moving;
                    if !end_moving && st.overshoot_pending {
                        st.overshoot_pending = false;
                        st.trim_end.start(0.803, 100.0, 0.0, Easing::EaseInOut);
                        moving = true;
                    }
                    moving |= st.gravitation.step(dt);
                    (
                        st.alpha.value,
                        st.trim_start.value,
                        st.trim_end.value,
                        st.gravitation.value,
                        moving,
                    )
                }) else {
                    return false;
                };
                if !alpha_s.try_set(a) {
                    return false;
                }
                let _ = start_s.try_set(ts);
                let _ = end_s.try_set(te);
                let _ = grav_s.try_set(g);
                active
            });
        });
    });

    canvas(move || {
        build_checkbox_drawing(
            size,
            stroke_width,
            alpha_s.get(),
            start_s.get(),
            end_s.get(),
            grav_s.get(),
        )
    })
    .w(px(size))
    .h(px(size))
    .flex_shrink_0()
    .pointer_events(PointerEvents::None)
}

#[derive(Clone, Copy)]
struct ListCheckAnim {
    check_alpha: TimingChannel,
    check_trim: TimingChannel,
    dash_alpha: TimingChannel,
    dash_trim: TimingChannel,
}

impl ListCheckAnim {
    fn new(checked: bool, indeterminate: bool) -> Self {
        let c = if checked && !indeterminate { 1.0 } else { 0.0 };
        let d = if indeterminate { 1.0 } else { 0.0 };
        Self {
            check_alpha: TimingChannel::settled(c),
            check_trim: TimingChannel::settled(c),
            dash_alpha: TimingChannel::settled(d),
            dash_trim: TimingChannel::settled(d),
        }
    }
}

/// Renders the exact `RadioButton.kt` (`56×56`, `stroke = 7/56 * size = 0.125 * size`)
/// animated list-row checkmark (`10ms` alpha in / `150ms` out, `300ms` path trim).
pub(crate) fn animated_checkmark_view(
    checked: impl Fn() -> bool + Copy + 'static,
    indeterminate: impl Fn() -> bool + Copy + 'static,
    size: f32,
    stroke_width: f32,
) -> impl IntoElement {
    let init_ind = untracked(indeterminate);
    let init_chk = untracked(checked) && !init_ind;

    let anim = stored(ListCheckAnim::new(init_chk, init_ind));
    let driver = FrameDriver::new();

    let check_trim = signal(if init_chk { 1.0_f32 } else { 0.0_f32 });
    let check_alpha = signal(if init_chk { 1.0_f32 } else { 0.0_f32 });
    let dash_trim = signal(if init_ind { 1.0_f32 } else { 0.0_f32 });
    let dash_alpha = signal(if init_ind { 1.0_f32 } else { 0.0_f32 });

    let state_memo = computed(move || {
        let ind = indeterminate();
        let chk = checked() && !ind;
        (chk, ind)
    });

    let first = stored(true);
    let prev_state = stored((init_chk, init_ind));
    effect(move || {
        let (chk, ind) = state_memo.get();
        if first.get() {
            first.replace(false);
            prev_state.replace((chk, ind));
            return;
        }
        let (was_chk, was_ind) = prev_state.get();
        if was_chk == chk && was_ind == ind {
            return;
        }
        prev_state.replace((chk, ind));

        untracked(|| {
            if reduce_motion() {
                driver.stop();
                let c = if chk { 1.0 } else { 0.0 };
                let d = if ind { 1.0 } else { 0.0 };
                anim.with(|a| {
                    a.check_alpha.snap(c);
                    a.check_trim.snap(c);
                    a.dash_alpha.snap(d);
                    a.dash_trim.snap(d);
                });
                check_trim.set(c);
                check_alpha.set(c);
                dash_trim.set(d);
                dash_alpha.set(d);
                return;
            }

            anim.with(|a| {
                if chk != was_chk {
                    if chk {
                        // Exact `RadioButton.kt:73-89`: 10ms alpha in, 300ms FastOutSlowIn path-trim.
                        a.check_alpha.start(1.0, 10.0, 0.0, Easing::EaseOut);
                        a.check_trim.start(1.0, 300.0, 0.0, Easing::EaseOut);
                    } else {
                        a.check_alpha.start(0.0, 150.0, 0.0, Easing::EaseOut);
                        a.check_trim.start(0.0, 300.0, 0.0, Easing::EaseOut);
                    }
                }
                if ind != was_ind {
                    if ind {
                        a.dash_alpha.start(1.0, 10.0, 0.0, Easing::EaseOut);
                        a.dash_trim.start(1.0, 220.0, 0.0, Easing::EaseOut);
                    } else {
                        a.dash_alpha.start(0.0, 150.0, 0.0, Easing::EaseOut);
                        a.dash_trim.start(0.0, 150.0, 0.0, Easing::EaseOut);
                    }
                }
            });

            driver.start(move |dt| {
                let Some((ct, ca, dt_v, da, active)) = anim.try_with(|a| {
                    let mut moving = false;
                    moving |= a.check_alpha.step(dt);
                    moving |= a.check_trim.step(dt);
                    moving |= a.dash_alpha.step(dt);
                    moving |= a.dash_trim.step(dt);
                    (
                        a.check_trim.value,
                        a.check_alpha.value,
                        a.dash_trim.value,
                        a.dash_alpha.value,
                        moving,
                    )
                }) else {
                    return false;
                };
                if !check_trim.try_set(ct) {
                    return false;
                }
                let _ = check_alpha.try_set(ca);
                let _ = dash_trim.try_set(dt_v);
                let _ = dash_alpha.try_set(da);
                active
            });
        });
    });

    canvas(move || {
        build_list_checkmark_drawing(
            size,
            stroke_width,
            check_trim.get(),
            check_alpha.get(),
            dash_trim.get(),
            dash_alpha.get(),
        )
    })
    .w(px(size))
    .h(px(size))
    .flex_shrink_0()
    .pointer_events(PointerEvents::None)
}

/// The props of [`AnimatedCheckmark`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AnimatedCheckmarkProps {
    /// Whether the checkmark stroke is drawn (`true`) or retracted (`false`).
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Draws an animated indeterminate dash `—` instead of `✓`.
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// Square icon side in points (`20.0` by default, aligned with Miuix list checkmarks).
    #[prop(default = 20.0)]
    pub size: Prop<f32>,
    /// Optional explicit stroke width override in points (defaults to `7/56 * size = 0.125 * size`).
    pub stroke_width: Prop<Option<f32>>,
}

/// Shared animated Miuix checkmark (`✓`) component exported to both Rust and TSX.
#[component]
pub fn AnimatedCheckmark(props: AnimatedCheckmarkProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let size = props.size.get_untracked().max(8.0);
    let sw = props
        .stroke_width
        .get_untracked()
        .unwrap_or_else(|| (size * 0.125).clamp(2.0, 3.6));
    let checked = props.checked;
    let indeterminate = props.indeterminate;
    animated_checkmark_view(move || checked.get(), move || indeterminate.get(), size, sw)
}
