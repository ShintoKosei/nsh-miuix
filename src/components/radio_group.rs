//! `RadioGroup` and `Radio`: single-selection option group built on
//! `nsh_base::radio_group` and `nsh_base::radio`.

use nsh_base::{radio as base_radio, radio_group as base_radio_group};
use nsh_core::prelude::*;

use crate::{
    foundation::{
        icon::provide_text_color,
        motion::{MotionTokens, Presence},
        press::{PressController, SMALL_SCALE},
        size::hit_slop,
    },
    theme::{
        TRANSPARENT,
        seeds::SPACING,
        semantic::{
            BORDER_WIDTH, DISABLED_ON_PRIMARY, DISABLED_PRIMARY, ON_PRIMARY, ON_SURFACE, OUTLINE,
            PRIMARY, RADIUS_FULL,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// Gap between options inside [`RadioGroup`].
    RADIO_GROUP_GAP: Length = "radio-group-gap" => |t| t.length(SPACING) * 2.5,
    /// Outer diameter of [`Radio`] indicator (`26px`, matching `compose-miuix-ui/miuix` `RadioButton.kt`).
    RADIO_SIZE: Length = "radio-size" => |t| t.px(26.0),
    /// Inner dot diameter when selected (`10px`).
    RADIO_DOT_SIZE: Length = "radio-dot-size" => |t| t.px(10.0),
    /// Unselected radio ring border (`outline`).
    RADIO_BORDER: Color = "radio-border" => |t| t.color(OUTLINE),
    /// Selected radio fill (`primary`).
    RADIO_CHECKED: Color = "radio-checked" => |t| t.color(PRIMARY),
    /// Selected radio inner dot color (`on-primary`).
    RADIO_DOT: Color = "radio-dot" => |t| t.color(ON_PRIMARY),
}

#[derive(Clone, Copy)]
struct RadioGroupCtx {
    value: Prop<Option<SharedString>>,
    disabled: Prop<bool>,
    cx: Scope<RadioGroupEvent>,
}

/// The props of [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioGroupProps {
    /// Currently selected option value (controlled).
    pub value: Prop<Option<SharedString>>,
    /// Disables every [`Radio`] in this group.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible label for the group.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Child [`Radio`] elements.
    pub children: Prop<Children>,
}

/// Events emitted by [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioGroupEvent {
    /// Emitted when an option is chosen with its `value`.
    #[args(value)]
    Change(SharedString),
}

/// Container coordinating single selection across [`Radio`] options.
#[component]
pub fn RadioGroup(props: RadioGroupProps, cx: Scope<RadioGroupEvent>) -> impl IntoElement {
    let t = theme();
    provide_context(RadioGroupCtx {
        value: props.value,
        disabled: props.disabled,
        cx,
    });
    base_radio_group()
        .accessibility_label(props.accessibility_label)
        .flex_col()
        .gap(move || t.length(RADIO_GROUP_GAP))
        .child(props.children)
}

/// The props of [`Radio`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioProps {
    /// Unique value identifying this option within its [`RadioGroup`].
    pub value: Prop<SharedString>,
    /// Disables this individual option.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible label when no text child is supplied.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Option label children.
    pub children: Prop<Children>,
}

/// Single Miuix radio option inside a [`RadioGroup`].
#[component]
pub fn Radio(props: RadioProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let group = use_context::<RadioGroupCtx>();
    let value = props.value;
    let disabled = move || props.disabled.get() || group.is_some_and(|g| g.disabled.get());
    let checked = move || group.is_some_and(|g| g.value.get().as_ref() == Some(&value.get()));
    let side = move || t.length(RADIO_SIZE);

    let dot_presence = Presence::new(checked, MotionTokens::checkbox_mark(), 150.0);
    let dot_scale = dot_presence.progress.interpolate(&[0.0, 1.0], &[0.35, 1.0]);
    let press_ctrl = PressController::sink(SMALL_SCALE);

    let dot = when(
        move || dot_presence.mounted.get(),
        move || {
            view()
                .w(move || t.length(RADIO_DOT_SIZE))
                .h(move || t.length(RADIO_DOT_SIZE))
                .rounded(move || t.length(RADIUS_FULL))
                .bg(move || {
                    if disabled() {
                        t.color(DISABLED_ON_PRIMARY)
                    } else {
                        t.color(RADIO_DOT)
                    }
                })
                .bind_opacity(&dot_presence.progress)
                .bind_scale(&dot_scale)
        },
    );

    let circle = view()
        .w(side)
        .h(side)
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(move || t.length(RADIUS_FULL))
        .border(move || t.length(BORDER_WIDTH) * 2.0)
        .border_color(move || match (checked(), disabled()) {
            (true, false) => t.color(RADIO_CHECKED),
            (true, true) => t.color(DISABLED_PRIMARY),
            (false, _) => t.color(RADIO_BORDER),
        })
        .bg(move || match (checked(), disabled()) {
            (true, false) => t.color(RADIO_CHECKED),
            (true, true) => t.color(DISABLED_PRIMARY),
            (false, _) => t.eval_color(&TRANSPARENT),
        })
        .child(dot);

    press_ctrl.bind(
        base_radio()
            .checked(checked)
            .disabled(disabled)
            .accessibility_label(props.accessibility_label)
            .hit_slop(move || hit_slop(t, side()))
            .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
            .on_change(move |_: &bool| {
                press_ctrl.down(!untracked(disabled));
                press_ctrl.up();
                if !untracked(disabled) {
                    crate::foundation::haptics::haptic_toggle();
                }
                if let Some(g) = group {
                    g.cx.emit(RadioGroupEvent::Change(value.get_untracked()));
                }
            })
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .text_color(move || t.color(ON_SURFACE))
            .child(circle)
            .child(props.children),
    )
}
