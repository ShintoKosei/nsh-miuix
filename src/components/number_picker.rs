//! `NumberPicker`: Miuix physical vertical drum wheel aligned 1:1 with
//! `compose-miuix-ui/miuix` `NumberPicker.kt`:
//! - Single continuous `AnimatedValue` float offset (`anim_offset` in row units,
//!   `ItemHeight = 45px`) drives all 7 persistent visible drum slots directly on
//!   the GPU via `bind_translate_y`, `bind_scale`, and `bind_opacity`.
//! - Wheel ticks, adjacent row taps, chevron nudges, and drag+fling releases all
//!   feed into `anim_offset` with `spring(1.0, 400.0)` smooth physical settling.

use nsh_base::button as base_button;
use nsh_core::{TouchEvent, element::animated_value, prelude::*};

use crate::{
    components::nav_transition::HorizontalLockGuard,
    foundation::{
        icon::{IconName, icon_view, provide_text_color},
        motion::MotionTokens,
        press::PressController,
        size::hit_slop_edges,
        typography::{line_height, semibold},
    },
    theme::{
        semantic::{
            DISABLED_ON_SECONDARY, ON_SURFACE, ON_SURFACE_VARIANT_ACTIONS, RADIUS_MD,
            SURFACE_CONTAINER_HIGH, TEXT_TITLE1,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// NumberPicker center row highlight fill (`surface-container-high`).
    NUMBER_PICKER_HIGHLIGHT: Color = "number-picker-highlight" => |t| t.color(SURFACE_CONTAINER_HIGH),
    /// NumberPicker selected digit color (`on-surface`).
    NUMBER_PICKER_FOREGROUND: Color = "number-picker-foreground" => |t| t.color(ON_SURFACE),
    /// NumberPicker disabled digit color (`disabled-on-secondary`).
    NUMBER_PICKER_DISABLED_FOREGROUND: Color = "number-picker-disabled-foreground" => |t| t.color(DISABLED_ON_SECONDARY),
    /// NumberPicker stepper chevron color (`on-surface-variant-actions`).
    NUMBER_PICKER_CHEVRON: Color = "number-picker-chevron" => |t| t.color(ON_SURFACE_VARIANT_ACTIONS),
    /// NumberPicker row height (`45px`, exact `NumberPickerDefaults.ItemHeight`).
    NUMBER_PICKER_ROW_HEIGHT: Length = "number-picker-row-height" => |t| t.px(45.0),
    /// NumberPicker center band corner radius (`radius-md`, `12px`).
    NUMBER_PICKER_RADIUS: Length = "number-picker-radius" => |t| t.length(RADIUS_MD),
}

/// The props of [`NumberPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberPickerProps {
    /// Controlled numeric value. Omit to manage internally from `defaultValue`.
    pub value: Prop<Option<i32>>,
    /// Initial value when uncontrolled (`0` by default).
    #[prop(default)]
    pub default_value: Prop<i32>,
    /// Inclusive lower bound (`0` by default).
    #[prop(default)]
    pub min: Prop<i32>,
    /// Inclusive upper bound (`10` by default).
    #[prop(default = 10)]
    pub max: Prop<i32>,
    /// Step increment (`1` by default).
    #[prop(default = 1)]
    pub step: Prop<i32>,
    /// Wrap from `max` to `min` and vice versa (`false` by default).
    #[prop(default)]
    pub wrap_around: Prop<bool>,
    /// Zero-pads single-digit numbers to 2 digits (e.g. `"05"` for time wheels).
    #[prop(default)]
    pub pad_zero: Prop<bool>,
    /// Optional suffix displayed next to each number (e.g. `"px"`, `"%"`).
    pub suffix: Prop<Option<SharedString>>,
    /// Disables interaction and dims the wheel.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible label for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`NumberPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NumberPickerEvent {
    /// Emitted whenever the selected value changes.
    #[args(value)]
    Change(i32),
}

/// Computes the value `delta_steps` away from `cur`, clamping or wrapping cleanly.
pub fn step_picker_value(
    cur: i32,
    delta_steps: i32,
    min: i32,
    max: i32,
    step: i32,
    wrap: bool,
) -> Option<i32> {
    let lo = min.min(max);
    let hi = max.max(min);
    let st = step.max(1);
    let span = ((hi - lo) / st) + 1;
    if span <= 0 {
        return None;
    }
    let idx = (cur - lo) / st + delta_steps;
    if wrap {
        let wrapped = idx.rem_euclid(span);
        Some(lo + wrapped * st)
    } else if idx < 0 || idx >= span {
        None
    } else {
        Some(lo + idx * st)
    }
}

/// Computes `(alpha, scale)` for a wheel item at continuous distance `d` rows from center.
pub fn wheel_item_projection(d: f32, disabled: bool) -> (f32, f32) {
    let nd = (d.abs() / 2.5_f32).min(1.0_f32);
    let base_alpha = (1.0_f32 - nd) * (1.0_f32 - 0.5_f32 * nd);
    let alpha = if disabled {
        base_alpha
    } else {
        base_alpha * (1.0_f32 - 0.2_f32 * nd)
    };
    let scale = 1.0_f32 - 0.2_f32 * nd;
    (alpha.clamp(0.0, 1.0), scale.clamp(0.75, 1.0))
}

/// Miuix vertical wheel numeric picker with fixed center anchor and GPU-bound
/// continuous drum physics (`AnimatedValue` + `spring(1.0, 400.0)`).
#[component]
pub fn NumberPicker(props: NumberPickerProps, cx: Scope<NumberPickerEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let internal = signal(props.default_value.get_untracked());
    let disabled = props.disabled;
    let min = props.min;
    let max = props.max;
    let step = props.step;
    let wrap = props.wrap_around;
    let pad_zero = props.pad_zero;
    let suffix = props.suffix;

    // Single continuous float offset in row units (`0.0` at rest; positive = rows shifted downward).
    let anim_offset = animated_value(0.0);
    let drag_offset = stored(0.0_f32);
    let last_y = stored(None::<f32>);
    let last_vel = stored(0.0_f32); // rows / sec
    let last_ts = stored(None::<nsh_core::time::Instant>);

    let current = move || {
        let lo = min.get().min(max.get());
        let hi = max.get().max(min.get());
        props
            .value
            .get()
            .unwrap_or_else(|| internal.get())
            .clamp(lo, hi)
    };

    let row_height = move || t.length(NUMBER_PICKER_ROW_HEIGHT);
    let rh_px = f32::from(t.length(NUMBER_PICKER_ROW_HEIGHT)).max(1.0);

    let commit_value = move |next: i32| {
        if disabled.get_untracked() || next == untracked(current) {
            return;
        }
        crate::foundation::haptics::haptic_selection();
        if props.value.get_untracked().is_none() {
            internal.set(next);
        }
        cx.emit(NumberPickerEvent::Change(next));
    };

    // Discrete animated step: shifts visual offset by `+delta` and springs cleanly to `0.0`!
    let animate_step = move |delta: i32| {
        if delta == 0 || disabled.get_untracked() {
            return;
        }
        let cur = untracked(current);
        if let Some(next) = step_picker_value(
            cur,
            delta,
            min.get_untracked(),
            max.get_untracked(),
            step.get_untracked(),
            wrap.get_untracked(),
        ) {
            commit_value(next);
            drag_offset.replace(0.0);
            if reduce_motion() {
                anim_offset.set(0.0);
            } else {
                anim_offset.set(delta as f32);
                let _ = anim_offset.spring(0.0, MotionTokens::wheel_snap());
            }
        }
    };

    let format_val = move |v: i32| {
        let num = if pad_zero.get() && (0..10).contains(&v) {
            format!("0{v}")
        } else {
            v.to_string()
        };
        match suffix.get() {
            Some(sfx) if !sfx.is_empty() => SharedString::from(format!("{num}{sfx}")),
            _ => SharedString::from(num),
        }
    };

    let font_size = move || t.length(TEXT_TITLE1);

    let mut drum_layer = view().absolute().inset_0();
    // 7 persistent drum rows (`-3..=3`) projected continuously from `anim_offset` on the GPU.
    for slot in -3_i32..=3_i32 {
        let item_val = move || {
            step_picker_value(
                current(),
                slot,
                min.get(),
                max.get(),
                step.get(),
                wrap.get(),
            )
        };
        let label_text = move || match item_val() {
            Some(v) => format_val(v),
            None => SharedString::default(),
        };

        // Continuous distance from center anchor row (`d = slot + anim_offset`).
        let d = anim_offset.add(slot as f32);
        let ty = d.mul(rh_px);
        let scale = d.interpolate(&[-2.5, 0.0, 2.5], &[0.78, 1.0, 0.78]);
        let alpha = d.interpolate(
            &[-2.5, -1.6, -0.7, 0.0, 0.7, 1.6, 2.5],
            &[0.0, 0.28, 0.68, 1.0, 0.68, 0.28, 0.0],
        );

        let row = base_button()
            .disabled(move || disabled.get() || item_val().is_none())
            .accessibility_label(move || {
                if slot == 0 {
                    props
                        .accessibility_label
                        .get()
                        .or_else(|| Some(label_text()))
                } else {
                    item_val().map(|_| label_text())
                }
            })
            .on_press(move |_: &_| {
                if slot != 0 && untracked(item_val).is_some() {
                    animate_step(slot);
                }
            })
            .absolute()
            .left(px(0.0))
            .right(px(0.0))
            .top(px(rh_px * 2.0))
            .h(row_height)
            .px(px(14.0))
            .items_center()
            .justify_center()
            .style_when(move || item_val().is_none(), |s| s.hidden())
            .bind_translate_y(&ty)
            .bind_scale(&scale)
            .bind_opacity(&alpha)
            .child(
                text(label_text)
                    .text_size(font_size)
                    .line_height(move || line_height(font_size()))
                    .font_weight(semibold(t))
                    .text_color(move || {
                        if disabled.get() {
                            t.color(NUMBER_PICKER_DISABLED_FOREGROUND)
                        } else {
                            t.color(NUMBER_PICKER_FOREGROUND)
                        }
                    }),
            );
        drum_layer = drum_layer.child(row);
    }

    let settle_drag = move || {
        last_y.replace(None);
        let mut off = drag_offset.get();
        let vel = last_vel.get();
        last_vel.replace(0.0);

        // Apply gentle fling inertia when released with velocity (`NumberPicker.kt:199`).
        let fling_steps = if vel.abs() > 1.8 && !reduce_motion() {
            (-vel * 0.12).round().clamp(-3.0, 3.0) as i32
        } else {
            0
        };
        if fling_steps != 0 {
            let cur = untracked(current);
            if let Some(next) = step_picker_value(
                cur,
                fling_steps,
                min.get_untracked(),
                max.get_untracked(),
                step.get_untracked(),
                wrap.get_untracked(),
            ) {
                commit_value(next);
                off += fling_steps as f32;
            }
        }
        drag_offset.replace(0.0);
        if reduce_motion() {
            anim_offset.set(0.0);
        } else {
            anim_offset.set(off);
            let _ = anim_offset.spring(0.0, MotionTokens::wheel_snap());
        }
    };

    let hlock = HorizontalLockGuard::new();
    let wheel = view()
        .relative()
        .min_w(px(88.0))
        .h(move || row_height() * 5.0)
        .overflow_hidden()
        .on_touch(move |ev: &TouchEvent| hlock.on_touch(ev.phase, !disabled.get_untracked()))
        .claim_touches(TouchClaim::on_start().ask(move |req: &ClaimRequest| {
            if !disabled.get_untracked() {
                req.claim();
            }
        }))
        .keep_touches(true)
        .on_responder_grant(move |ev: &ResponderEvent| {
            if disabled.get_untracked() {
                return;
            }
            anim_offset.stop();
            last_y.replace(Some(ev.location.y.0));
            last_ts.replace(Some(nsh_core::time::now()));
            last_vel.replace(0.0);
        })
        .on_responder_move(move |ev: &ResponderEvent| {
            if disabled.get_untracked() {
                return;
            }
            let Some(prev) = last_y.replace(Some(ev.location.y.0)) else {
                return;
            };
            let t_now = nsh_core::time::now();
            let elapsed_ms = last_ts.replace(Some(t_now)).map_or(0, |prev_t| {
                t_now.saturating_duration_since(prev_t).as_millis() as u64
            });
            let dt = elapsed_ms.max(8) as f32 / 1000.0;

            let dy = ev.location.y.0 - prev;
            let delta_rows = dy / rh_px;
            last_vel.replace((delta_rows / dt).clamp(-20.0, 20.0));

            // Dragging upward (`dy < 0`) moves rows upward (`off < 0`) and advances to higher values.
            let mut off = drag_offset.get() + delta_rows;
            while off <= -0.5_f32 {
                let cur = untracked(current);
                if let Some(next) = step_picker_value(
                    cur,
                    1,
                    min.get_untracked(),
                    max.get_untracked(),
                    step.get_untracked(),
                    wrap.get_untracked(),
                ) {
                    commit_value(next);
                    off += 1.0_f32;
                } else {
                    off = off.max(-0.32_f32);
                    break;
                }
            }
            while off >= 0.5_f32 {
                let cur = untracked(current);
                if let Some(next) = step_picker_value(
                    cur,
                    -1,
                    min.get_untracked(),
                    max.get_untracked(),
                    step.get_untracked(),
                    wrap.get_untracked(),
                ) {
                    commit_value(next);
                    off -= 1.0_f32;
                } else {
                    off = off.min(0.32_f32);
                    break;
                }
            }
            drag_offset.replace(off);
            anim_offset.set(off);
        })
        .on_responder_release(move |_: &ResponderEvent| settle_drag())
        .on_responder_terminate(move |_: &ResponderEvent| settle_drag())
        .on_wheel(move |e: &WheelEvent| {
            if disabled.get_untracked() {
                return;
            }
            let (_, dy) = e.delta.xy();
            if dy.abs() > 0.01 {
                animate_step(if dy > 0.0 { 1 } else { -1 });
            }
        })
        .child(
            view()
                .absolute()
                .left(px(0.0))
                .right(px(0.0))
                .top(move || row_height() * 2.0)
                .h(row_height)
                .rounded(move || t.length(NUMBER_PICKER_RADIUS))
                .bg(move || t.color(NUMBER_PICKER_HIGHLIGHT))
                .pointer_events(PointerEvents::None),
        )
        .child(drum_layer);

    let up_press = PressController::indication();
    let up_btn = up_press.bind(
        base_button()
            .disabled(move || {
                disabled.get()
                    || step_picker_value(
                        current(),
                        -1,
                        min.get(),
                        max.get(),
                        step.get(),
                        wrap.get(),
                    )
                    .is_none()
            })
            .accessibility_label(Some(SharedString::from("Decrease")))
            // Asymmetric 44x44 touch area: expands outward on top (15pt), keeps bottom <= 1pt (half of 2pt wheel gap).
            .hit_slop(move || hit_slop_edges(t, px(15.0), px(4.0), px(1.0), px(4.0)))
            .on_layout(move |b: &Bounds<Points>| up_press.record_layout(b))
            .on_press_down(move |_: &_| up_press.down(!disabled.get_untracked()))
            .on_press_up(move |_: &_| up_press.up())
            .on_press(move |_: &_| animate_step(-1))
            .w(px(36.0))
            .h(px(28.0))
            .rounded(move || t.length(NUMBER_PICKER_RADIUS))
            .items_center()
            .justify_center()
            .text_color(move || t.color(NUMBER_PICKER_CHEVRON))
            .child(icon_view(t, || IconName::ChevronUp, || px(16.0))),
    );

    let down_press = PressController::indication();
    let down_btn = down_press.bind(
        base_button()
            .disabled(move || {
                disabled.get()
                    || step_picker_value(current(), 1, min.get(), max.get(), step.get(), wrap.get())
                        .is_none()
            })
            .accessibility_label(Some(SharedString::from("Increase")))
            // Asymmetric 44x44 touch area: keeps top <= 1pt (half of 2pt wheel gap), expands outward on bottom (15pt).
            .hit_slop(move || hit_slop_edges(t, px(1.0), px(4.0), px(15.0), px(4.0)))
            .on_layout(move |b: &Bounds<Points>| down_press.record_layout(b))
            .on_press_down(move |_: &_| down_press.down(!disabled.get_untracked()))
            .on_press_up(move |_: &_| down_press.up())
            .on_press(move |_: &_| animate_step(1))
            .w(px(36.0))
            .h(px(28.0))
            .rounded(move || t.length(NUMBER_PICKER_RADIUS))
            .items_center()
            .justify_center()
            .text_color(move || t.color(NUMBER_PICKER_CHEVRON))
            .child(icon_view(t, || IconName::ChevronDown, || px(16.0))),
    );

    view()
        .flex_col()
        .items_center()
        .gap(px(2.0))
        .child(up_btn)
        .child(wheel)
        .child(down_btn)
}
