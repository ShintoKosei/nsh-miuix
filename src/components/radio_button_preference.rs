//! `RadioButtonPreference`: Miuix single-choice list preference row with
//! fixed-width leading `primary` checkmark slot (zero title shift on toggle),
//! `primary` Semibold selected title, and concentric inset desktop hover.

use nsh_base::button as base_button;
use nsh_core::prelude::*;

use crate::{
    components::basic_component::{
        PREFERENCE_BACKGROUND, PREFERENCE_GAP, PREFERENCE_PADDING_X, PREFERENCE_PADDING_Y,
        PREFERENCE_SUMMARY, PREFERENCE_SUMMARY_FONT_SIZE, PREFERENCE_TITLE,
        PREFERENCE_TITLE_FONT_SIZE,
    },
    foundation::{
        checkmark::animated_checkmark_view,
        icon::provide_text_color,
        press::PressController,
        typography::{line_height, medium},
    },
    theme::{
        semantic::{DISABLED_ON_SURFACE, DISABLED_PRIMARY, PRIMARY, TERTIARY_CONTAINER},
        theme,
    },
};

/// The props of [`RadioButtonPreference`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioButtonPreferenceProps {
    /// Primary row title.
    pub title: Prop<SharedString>,
    /// Optional summary below the title.
    pub summary: Prop<Option<SharedString>>,
    /// Whether this radio preference is currently selected.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Optional leading icon slot (rendered after the selection checkmark).
    pub start_action: Prop<Option<Slot>>,
    /// Disables selection and dims the row.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional accessible label override.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`RadioButtonPreference`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioButtonPreferenceEvent {
    /// Emitted when the row is pressed to select it.
    Select,
}

/// Miuix single-choice preference row with fixed-width leading `primary` checkmark.
#[component]
pub fn RadioButtonPreference(
    props: RadioButtonPreferenceProps,
    cx: Scope<RadioButtonPreferenceEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let selected = props.selected;
    let disabled = props.disabled;

    let press_ctrl = PressController::indication();

    // Fixed 26x26 leading slot matching `RadioButton.kt:120` (`stroke = 7/56 * 26 = 3.25px`).
    let leading_check = view()
        .w(px(26.0))
        .h(px(26.0))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .text_color(move || {
            if disabled.get() {
                t.color(DISABLED_PRIMARY)
            } else {
                t.color(PRIMARY)
            }
        })
        .child(animated_checkmark_view(
            move || selected.get(),
            || false,
            26.0,
            3.25,
        ));

    let title_size = move || t.length(PREFERENCE_TITLE_FONT_SIZE);
    let summary_size = move || t.length(PREFERENCE_SUMMARY_FONT_SIZE);

    press_ctrl.bind_component(
        base_button()
            .disabled(disabled)
            .selected(selected)
            .accessibility_label(props.accessibility_label)
            .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
            .on_mouse_enter(move |_: &MouseEvent| {
                press_ctrl.hover_enter(!disabled.get_untracked());
            })
            .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
            .on_press_down(move |_: &_| press_ctrl.down(!disabled.get_untracked()))
            .on_press_up(move |_: &_| press_ctrl.up())
            .on_press(move |_: &_| {
                if !disabled.get_untracked() {
                    crate::foundation::haptics::haptic_toggle();
                }
                cx.emit(RadioButtonPreferenceEvent::Select);
            })
            .relative()
            .w_full()
            .overflow_hidden()
            .bg(move || {
                if selected.get() && !disabled.get() {
                    t.color(TERTIARY_CONTAINER)
                } else {
                    t.color(PREFERENCE_BACKGROUND)
                }
            })
            .child(press_ctrl.indication_overlay())
            .child(
                view()
                    .w_full()
                    .min_h(px(56.0))
                    .flex_row()
                    .items_center()
                    .gap(move || t.length(PREFERENCE_GAP))
                    .px(move || t.length(PREFERENCE_PADDING_X))
                    .py(move || t.length(PREFERENCE_PADDING_Y))
                    .child(leading_check)
                    .child(props.start_action.place(|s| s.flex_shrink_0()))
                    .child(
                        view()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                text(props.title)
                                    .text_size(title_size)
                                    .line_height(move || line_height(title_size()))
                                    .font_weight(FontWeight::NORMAL)
                                    .style_when(
                                        move || selected.get(),
                                        move |s| s.font_weight(medium(t)),
                                    )
                                    .text_color(move || {
                                        if disabled.get() {
                                            t.color(DISABLED_ON_SURFACE)
                                        } else if selected.get() {
                                            t.color(PRIMARY)
                                        } else {
                                            t.color(PREFERENCE_TITLE)
                                        }
                                    }),
                            )
                            .child(dynamic(move || {
                                props.summary.get().filter(|s| !s.is_empty()).map(|s| {
                                    text(s)
                                        .text_size(summary_size)
                                        .line_height(move || line_height(summary_size()))
                                        .text_color(move || {
                                            if disabled.get() {
                                                t.color(DISABLED_ON_SURFACE)
                                            } else if selected.get() {
                                                t.color(PRIMARY).opacity(0.85)
                                            } else {
                                                t.color(PREFERENCE_SUMMARY)
                                            }
                                        })
                                })
                            })),
                    ),
            ),
    )
}
