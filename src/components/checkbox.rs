//! `Checkbox`: Miuix `26px` circular checkbox aligned 1:1 with `compose-miuix-ui/miuix`
//! `Checkbox.kt`:
//! - Native `AnimatedValue` elastic circle pulse on press (`0.85`, `spring(0.99, 986.96)`)
//!   and state toggle.
//! - GPU background color interpolation (`300ms FastOutSlowIn`).
//! - Independent `Presence`-managed checkmark `✓` (`scale` + `opacity`) and
//!   indeterminate dash `—` (`scaleX` + `opacity`) so transitions never blink.

use nsh_core::{
    Checked,
    element::{Animation, Timing, animated_value},
    prelude::*,
};

use crate::{
    foundation::{
        checkmark::animated_checkbox_checkmark_view,
        icon::provide_text_color,
        motion::{EASE_STANDARD, MotionTokens},
        press::{PressController, SMALL_SCALE},
        size::hit_slop,
    },
    theme::{
        semantic::{
            DISABLED_ON_PRIMARY, DISABLED_PRIMARY, DISABLED_SECONDARY, ON_PRIMARY, ON_SURFACE,
            OUTLINE, PRIMARY, RADIUS_FULL, SECONDARY,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// Checkbox indicator diameter (`26px`, exact `compose-miuix-ui/miuix` circular checkbox).
    CHECKBOX_SIZE: Length = "checkbox-size" => |t| t.px(26.0),
    /// Checkbox corner radius (`9999px` circular Miuix style).
    CHECKBOX_RADIUS: Length = "checkbox-radius" => |t| t.length(RADIUS_FULL),
    /// Unchecked checkbox fill (`secondary`, matching `compose-miuix-ui/miuix` `Checkbox.kt`).
    CHECKBOX_BACKGROUND: Color = "checkbox-background" => |t| t.color(SECONDARY),
    /// Unchecked checkbox outline (`outline`, crisp visibility on white cards).
    CHECKBOX_BORDER: Color = "checkbox-border" => |t| t.color(OUTLINE),
    /// Checked checkbox fill (`primary`).
    CHECKBOX_CHECKED: Color = "checkbox-checked" => |t| t.color(PRIMARY),
    /// Checked checkbox checkmark color (`on-primary`).
    CHECKBOX_CHECKED_FOREGROUND: Color = "checkbox-checked-foreground" => |t| t.color(ON_PRIMARY),
}

/// Shared native spring-driven Miuix circular checkbox indicator used by both
/// [`Checkbox`] and [`crate::CheckboxPreference`].
pub(crate) fn build_checkbox_indicator(
    checked: Prop<bool>,
    indeterminate: Prop<bool>,
    disabled: Prop<bool>,
) -> impl IntoElement {
    let t = theme();
    let side = move || t.length(CHECKBOX_SIZE);
    let side_px = f32::from(t.length(CHECKBOX_SIZE));
    let on = computed(move || checked.get() || indeterminate.get());
    let show_check = computed(move || checked.get() && !indeterminate.get());
    let show_dash = computed(move || indeterminate.get());

    // Native GPU background color & circle toggle bounce (`Checkbox.kt:70-142`).
    let fill_anim = animated_value(if on.get_untracked() { 1.0 } else { 0.0 });
    let circle_bounce = animated_value(1.0);
    let first_on = stored(true);
    effect(move || {
        let active = on.get();
        if first_on.get() {
            first_on.replace(false);
            return;
        }
        let target = if active { 1.0 } else { 0.0 };
        untracked(|| {
            if reduce_motion() {
                fill_anim.set(target);
                circle_bounce.set(1.0);
            } else {
                let _ = fill_anim.timing(target, 260.0, EASE_STANDARD);
                // Elastic circle pulse on check/uncheck (`Checkbox.kt:70`).
                let _ = Animation::sequence([
                    Animation::timing(&circle_bounce, 0.88, Timing::new(75.0, EASE_STANDARD)),
                    Animation::spring(&circle_bounce, 1.0, MotionTokens::checkbox_bounce()),
                ])
                .start();
            }
        });
    });

    let mark = animated_checkbox_checkmark_view(
        move || show_check.get(),
        move || show_dash.get(),
        side_px,
    );

    // Reactive GPU checked-fill layer so Dark Mode & Monet switches update live.
    let checked_fill = view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .bg(move || t.color(CHECKBOX_CHECKED))
        .bind_opacity(&fill_anim);

    view()
        .relative()
        .w(side)
        .h(side)
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(move || t.length(CHECKBOX_RADIUS))
        .overflow_hidden()
        .border(move || if on.get() { px(0.0) } else { px(1.25) })
        .border_color(move || t.color(CHECKBOX_BORDER))
        .bg(move || match (on.get(), disabled.get()) {
            (_, false) => t.color(CHECKBOX_BACKGROUND),
            (true, true) => t.color(DISABLED_PRIMARY),
            (false, true) => t.color(DISABLED_SECONDARY),
        })
        .text_color(move || {
            if disabled.get() {
                t.color(DISABLED_ON_PRIMARY)
            } else {
                t.color(CHECKBOX_CHECKED_FOREGROUND)
            }
        })
        .bind_scale(&circle_bounce)
        .child(when(move || !disabled.get(), move || checked_fill.clone()))
        .child(mark)
}

/// The props of [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// Checked state (controlled).
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Indeterminate / mixed state.
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// Disables presses and keyboard activation.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible label when no child text is provided.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional trailing label children.
    pub children: Prop<Children>,
}

/// Events emitted by [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    /// Emitted when toggled with the requested next `checked` value.
    #[args(checked)]
    Change(bool),
}

/// Miuix circular checkbox with native `AnimatedValue` circle bounce and
/// `Presence`-driven checkmark / indeterminate dash transitions.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let checked = props.checked;
    let indeterminate = props.indeterminate;
    let disabled = props.disabled;
    let side = move || t.length(CHECKBOX_SIZE);
    let press_ctrl = PressController::sink(SMALL_SCALE);
    let indicator = build_checkbox_indicator(checked, indeterminate, disabled);

    press_ctrl.bind(
        view()
            .accessible(true)
            .disabled(disabled)
            .role(AccessibilityRole::Checkbox)
            .optional_label(props.accessibility_label)
            .accessibility_state(move || AccessibilityState {
                disabled: disabled.get(),
                checked: Some(if indeterminate.get() {
                    Checked::Mixed
                } else if checked.get() {
                    Checked::True
                } else {
                    Checked::False
                }),
                ..AccessibilityState::default()
            })
            .hit_slop(move || hit_slop(t, side()))
            .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
            .on_press_down(move |_: &PressEvent| press_ctrl.down(!disabled.get_untracked()))
            .on_press_up(move |_: &PressEvent| press_ctrl.up())
            .on_press(move |_: &PressEvent| {
                if !disabled.get_untracked() {
                    let next = if indeterminate.get_untracked() {
                        true
                    } else {
                        !checked.get_untracked()
                    };
                    crate::foundation::haptics::haptic_toggle();
                    cx.emit(CheckboxEvent::Change(next));
                }
            })
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .text_color(move || t.color(ON_SURFACE))
            .child(indicator)
            .child(props.children),
    )
}
