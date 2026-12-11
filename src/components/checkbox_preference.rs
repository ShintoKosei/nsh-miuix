//! `CheckboxPreference`: Miuix preference row whose entire row toggles a
//! trailing circular checkbox with native `AnimatedValue` bounce & mark presence.

use nsh_core::{Checked, prelude::*};

use crate::{
    components::{
        basic_component::{
            PREFERENCE_BACKGROUND, PREFERENCE_GAP, PREFERENCE_PADDING_X, PREFERENCE_PADDING_Y,
            preference_text_column,
        },
        checkbox::build_checkbox_indicator,
    },
    foundation::{icon::provide_text_color, press::PressController},
    theme::theme,
};

/// The props of [`CheckboxPreference`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxPreferenceProps {
    /// Primary row title.
    pub title: Prop<SharedString>,
    /// Optional summary below the title.
    pub summary: Prop<Option<SharedString>>,
    /// Controlled checked state.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Optional leading icon slot.
    pub start_action: Prop<Option<Slot>>,
    /// Disables toggling anywhere on the row.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional accessible label override.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`CheckboxPreference`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxPreferenceEvent {
    /// Emitted when the row or checkbox is pressed with the next `checked` value.
    #[args(checked)]
    Change(bool),
}

/// Miuix preference row with full-row toggle and native spring-driven checkbox.
#[component]
pub fn CheckboxPreference(
    props: CheckboxPreferenceProps,
    cx: Scope<CheckboxPreferenceEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let checked = props.checked;
    let disabled = props.disabled;
    let press_ctrl = PressController::indication();
    let indicator = build_checkbox_indicator(checked, Prop::from(false), disabled);

    press_ctrl.bind(
        view()
            .accessible(true)
            .disabled(disabled)
            .role(AccessibilityRole::Checkbox)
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
            .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
            .on_mouse_enter(move |_: &MouseEvent| {
                press_ctrl.hover_enter(!disabled.get_untracked());
            })
            .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
            .on_press_down(move |_: &PressEvent| press_ctrl.down(!disabled.get_untracked()))
            .on_press_up(move |_: &PressEvent| press_ctrl.up())
            .on_press(move |_: &PressEvent| {
                if !disabled.get_untracked() {
                    crate::foundation::haptics::haptic_toggle();
                    cx.emit(CheckboxPreferenceEvent::Change(!checked.get_untracked()));
                }
            })
            .relative()
            .w_full()
            .min_h(px(56.0))
            .flex_row()
            .items_center()
            .justify_between()
            .gap(move || t.length(PREFERENCE_GAP))
            .px(move || t.length(PREFERENCE_PADDING_X))
            .py(move || t.length(PREFERENCE_PADDING_Y))
            .overflow_hidden()
            .bg(move || t.color(PREFERENCE_BACKGROUND))
            .child(press_ctrl.indication_overlay())
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex_row()
                    .items_center()
                    .gap(move || t.length(PREFERENCE_GAP))
                    .child(props.start_action.place(|s| s.flex_shrink_0()))
                    .child(preference_text_column(props.title, props.summary, disabled)),
            )
            .child(indicator),
    )
}
