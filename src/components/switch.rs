//! `Switch`: Miuix plump capsule switch aligned 1:1 with `compose-miuix-ui/miuix`
//! `Switch.kt`:
//! - Native `AnimatedValue` thumb travel (`21px`) driven by `folmeSpring(0.60, 0.346)`
//!   with natural damped overshoot AND continuous horizontal drag-scrubbing (`21px` travel,
//!   midpoint `0.5` toggle on release, `PanActivation` so vertical scroll never conflicts).
//! - Centered uniform thumb bloom (`1.0 <-> 1.127`, `spring(0.60, 987.0)`) on hover, press,
//!   and active drag (zero horizontal distortion).
//! - Native GPU track background color interpolation (`spring(0.99, 438.6)`).

use nsh_core::{Checked, PanActivation, TouchEvent, element::animated_value, prelude::*};

use crate::{
    components::nav_transition::HorizontalLockGuard,
    foundation::{motion::MotionTokens, size::hit_slop},
    theme::{
        semantic::{
            DISABLED_ON_PRIMARY, DISABLED_ON_SECONDARY, DISABLED_PRIMARY, DISABLED_SECONDARY,
            ON_PRIMARY, ON_SECONDARY, PRIMARY, RADIUS_FULL, SECONDARY,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// Switch track width (`49px`, exact `compose-miuix-ui/miuix` `SwitchDefaults`).
    SWITCH_WIDTH: Length = "switch-width" => |t| t.px(49.0),
    /// Switch track height (`28px`, exact `compose-miuix-ui/miuix` `SwitchDefaults`).
    SWITCH_HEIGHT: Length = "switch-height" => |t| t.px(28.0),
    /// Switch thumb diameter (`20px`, 4px inset on all sides, 21px travel).
    SWITCH_THUMB_SIZE: Length = "switch-thumb-size" => |t| t.px(20.0),
    /// Switch track fill when unchecked (`secondary`).
    SWITCH_TRACK: Color = "switch-track" => |t| t.color(SECONDARY),
    /// Switch track fill when checked (`primary`).
    SWITCH_TRACK_CHECKED: Color = "switch-track-checked" => |t| t.color(PRIMARY),
    /// Switch track fill when disabled and unchecked.
    SWITCH_TRACK_DISABLED: Color = "switch-track-disabled" => |t| t.color(DISABLED_SECONDARY),
    /// Switch track fill when disabled and checked.
    SWITCH_TRACK_CHECKED_DISABLED: Color = "switch-track-checked-disabled" => |t| t.color(DISABLED_PRIMARY),
    /// Switch thumb fill (`on-primary` white).
    SWITCH_THUMB: Color = "switch-thumb" => |t| t.color(ON_PRIMARY),
    /// Switch thumb fill when disabled and unchecked.
    SWITCH_THUMB_DISABLED: Color = "switch-thumb-disabled" => |t| t.color(DISABLED_ON_SECONDARY),
    /// Switch thumb fill when disabled and checked.
    SWITCH_THUMB_CHECKED_DISABLED: Color = "switch-thumb-checked-disabled" => |t| t.color(DISABLED_ON_PRIMARY),
}

/// Shared native spring-driven Miuix switch visual used by both [`Switch`] and
/// [`crate::SwitchPreference`].
#[derive(Clone, Copy)]
pub(crate) struct SwitchVisual {
    pressed: Signal<bool>,
    drag_claimed: Stored<bool>,
}

impl SwitchVisual {
    pub(crate) fn on_down(self, enabled: bool) {
        self.drag_claimed.replace(false);
        if enabled {
            self.pressed.set(true);
        }
    }

    pub(crate) fn on_up(self) {
        self.pressed.set(false);
    }

    /// Returns `true` (and clears the flag) when the pointer gesture was consumed by a
    /// horizontal thumb drag so `on_press` does not double-toggle the switch.
    pub(crate) fn take_drag_claimed(self) -> bool {
        self.drag_claimed.replace(false)
    }
}

/// Builds the native GPU-animated Miuix switch track + spring-overshoot thumb with
/// horizontal thumb drag-scrubbing (`21px` travel, midpoint `0.5` toggle) and desktop hover scale.
pub(crate) fn build_switch_visual(
    checked: Prop<bool>,
    disabled: Prop<bool>,
    on_toggle: impl Fn(bool) + 'static,
) -> (impl IntoElement, SwitchVisual) {
    let t = theme();
    let init = checked.get_untracked();
    let travel = animated_value(if init { 1.0 } else { 0.0 });
    let track_progress = animated_value(if init { 1.0 } else { 0.0 });
    let press_scale = animated_value(1.0);
    let hovered = signal(false);
    let pressed = signal(false);
    let dragging = signal(false);
    let drag_claimed = stored(false);
    let drag_start_frac = stored(if init { 1.0_f32 } else { 0.0_f32 });
    let drag_start_page_x = stored(0.0_f32);
    let drag_cur_frac = stored(if init { 1.0_f32 } else { 0.0_f32 });

    // Uniform centered `1.127` bloom on hover / press / drag (`Switch.kt:142`: `spring(0.60, 987)`).
    let bloom_memo =
        computed(move || !disabled.get() && (hovered.get() || pressed.get() || dragging.get()));
    let first_bloom = stored(true);
    effect(move || {
        let active = bloom_memo.get();
        if first_bloom.get() {
            first_bloom.replace(false);
            return;
        }
        let target = if active { 1.127 } else { 1.0 };
        untracked(|| {
            if reduce_motion() {
                press_scale.set(target);
            } else {
                let _ = press_scale.spring(target, MotionTokens::switch_thumb_scale());
            }
        });
    });

    let checked_memo = computed(move || checked.get());
    let first = stored(true);
    effect(move || {
        let on = checked_memo.get();
        if first.get() {
            first.replace(false);
            return;
        }
        if dragging.get_untracked() {
            return;
        }
        let target = if on { 1.0 } else { 0.0 };
        untracked(|| {
            if reduce_motion() {
                travel.set(target);
                track_progress.set(target);
            } else {
                // Exact `Switch.kt:104` `folmeSpring(0.60, 0.346)` + `Switch.kt:152` `spring(0.99, 438.6)`
                let _ = travel.spring(target, MotionTokens::switch_thumb());
                let _ = track_progress.spring(target, MotionTokens::switch_track_color());
            }
        });
    });

    let w_px = f32::from(t.length(SWITCH_WIDTH));
    let h_px = f32::from(t.length(SWITCH_HEIGHT));
    let thumb_px = f32::from(t.length(SWITCH_THUMB_SIZE));
    let inset_px = ((h_px - thumb_px) * 0.5).max(0.0);
    let travel_px = (w_px - thumb_px - inset_px * 2.0).max(1.0);

    // Unclamped linear scale allows damped spring overshoot past 1.0 / below 0.0!
    let thumb_tx = travel.mul(travel_px);

    let thumb = view()
        .w(move || t.length(SWITCH_THUMB_SIZE))
        .h(move || t.length(SWITCH_THUMB_SIZE))
        .rounded(move || t.length(RADIUS_FULL))
        .bg(move || match (checked.get(), disabled.get()) {
            (true, false) => t.color(SWITCH_THUMB),
            (false, false) => t.color(ON_SECONDARY),
            (true, true) => t.color(SWITCH_THUMB_CHECKED_DISABLED),
            (false, true) => t.color(SWITCH_THUMB_DISABLED),
        })
        .origin_center()
        .bind_translate_x(&thumb_tx)
        .bind_scale(&press_scale);

    // Reactive GPU checked-fill overlay: never bakes mount-time Light colors so
    // Dark Mode and Monet Dynamic Color switches update live with 0 stale tint!
    let checked_fill = view()
        .absolute()
        .inset_0()
        .rounded(move || t.length(RADIUS_FULL))
        .pointer_events(PointerEvents::None)
        .bg(move || t.color(SWITCH_TRACK_CHECKED))
        .bind_opacity(&track_progress);

    let track = view()
        .relative()
        .overflow_hidden()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .w(move || t.length(SWITCH_WIDTH))
        .h(move || t.length(SWITCH_HEIGHT))
        .px(px(inset_px))
        .rounded(move || t.length(RADIUS_FULL))
        .bg(move || match (checked.get(), disabled.get()) {
            (_, false) => t.color(SWITCH_TRACK),
            (true, true) => t.color(SWITCH_TRACK_CHECKED_DISABLED),
            (false, true) => t.color(SWITCH_TRACK_DISABLED),
        })
        .on_mouse_enter(move |_: &MouseEvent| {
            if !disabled.get_untracked() {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_touch({
            let hlock = HorizontalLockGuard::new();
            move |ev: &TouchEvent| hlock.on_touch(ev.phase, !disabled.get_untracked())
        })
        .claim_touches(
            TouchClaim::on_pan(
                PanActivation::default()
                    .active_offset_x(px(4.0))
                    .fail_offset_y(px(10.0)),
            )
            .ask(move |req: &ClaimRequest| {
                if !disabled.get_untracked() {
                    req.claim();
                }
            }),
        )
        .keep_touches(true)
        .on_responder_grant(move |ev: &ResponderEvent| {
            if disabled.get_untracked() {
                return;
            }
            let base = if checked.get_untracked() { 1.0 } else { 0.0 };
            let start_px = ev.page.x.0 - ev.gesture.delta.x.0;
            drag_claimed.replace(true);
            dragging.set(true);
            drag_start_frac.replace(base);
            drag_start_page_x.replace(start_px);
            let frac = (base + (ev.page.x.0 - start_px) / travel_px).clamp(0.0, 1.0);
            drag_cur_frac.replace(frac);
            travel.set(frac);
            track_progress.set(frac);
        })
        .on_responder_move(move |ev: &ResponderEvent| {
            if !dragging.get_untracked() {
                return;
            }
            let frac = (drag_start_frac.get()
                + (ev.page.x.0 - drag_start_page_x.get()) / travel_px)
                .clamp(0.0, 1.0);
            drag_cur_frac.replace(frac);
            travel.set(frac);
            track_progress.set(frac);
        })
        .on_responder_release(move |_: &ResponderEvent| {
            if !dragging.get_untracked() {
                return;
            }
            dragging.set(false);
            pressed.set(false);
            let cur_on = checked.get_untracked();
            let next_on = drag_cur_frac.get() >= 0.5;
            let target = if next_on { 1.0 } else { 0.0 };
            if reduce_motion() {
                travel.set(target);
                track_progress.set(target);
            } else {
                let _ = travel.spring(target, MotionTokens::switch_thumb());
                let _ = track_progress.spring(target, MotionTokens::switch_track_color());
            }
            if next_on != cur_on {
                crate::foundation::haptics::haptic_toggle();
                on_toggle(next_on);
            }
        })
        .on_responder_terminate(move |_: &ResponderEvent| {
            if !dragging.get_untracked() {
                return;
            }
            dragging.set(false);
            pressed.set(false);
            let target = if checked.get_untracked() { 1.0 } else { 0.0 };
            if reduce_motion() {
                travel.set(target);
                track_progress.set(target);
            } else {
                let _ = travel.spring(target, MotionTokens::switch_thumb());
                let _ = track_progress.spring(target, MotionTokens::switch_track_color());
            }
        })
        .child(when(move || !disabled.get(), move || checked_fill.clone()))
        .child(thumb);

    (
        track,
        SwitchVisual {
            pressed,
            drag_claimed,
        },
    )
}

/// The props of [`Switch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    /// Whether the switch is on (controlled).
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Disables presses and keyboard activation.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible label when no child label text is provided.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional trailing label children.
    pub children: Prop<Children>,
}

/// Events emitted by [`Switch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwitchEvent {
    /// Emitted when toggled with the requested next `checked` value.
    #[args(checked)]
    Change(bool),
}

/// Miuix plump capsule toggle switch with native `AnimatedValue` spring thumb travel
/// (`folmeSpring(0.60, 0.346)`) and press bloom.
#[component]
pub fn Switch(props: SwitchProps, cx: Scope<SwitchEvent>) -> impl IntoElement {
    let t = theme();
    let checked = props.checked;
    let disabled = props.disabled;
    let (track, vis) = build_switch_visual(checked, disabled, move |next| {
        cx.emit(SwitchEvent::Change(next));
    });

    view()
        .accessible(true)
        .disabled(disabled)
        .role(AccessibilityRole::Switch)
        .optional_label(props.accessibility_label)
        .accessibility_state(move || AccessibilityState {
            disabled: disabled.get(),
            checked: Some(if checked.get() {
                Checked::True
            } else {
                Checked::False
            }),
            ..AccessibilityState::default()
        })
        .hit_slop(move || hit_slop(t, t.length(SWITCH_HEIGHT)))
        .on_touch(move |ev: &TouchEvent| {
            if ev.phase == nsh_core::TouchPhase::Cancel {
                vis.on_up();
            }
        })
        .on_press_down(move |_: &PressEvent| vis.on_down(!disabled.get_untracked()))
        .on_press_up(move |_: &PressEvent| vis.on_up())
        .on_press(move |_: &PressEvent| {
            if vis.take_drag_claimed() {
                return;
            }
            if !disabled.get_untracked() {
                crate::foundation::haptics::haptic_toggle();
                cx.emit(SwitchEvent::Change(!checked.get_untracked()));
            }
        })
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(track)
        .child(props.children)
}
