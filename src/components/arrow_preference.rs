//! `ArrowPreference`: Miuix navigation/action preference row with optional
//! trailing value text and chevron arrow.

use nsh_core::prelude::*;

use crate::{
    components::basic_component::{
        PREFERENCE_ACTION, PREFERENCE_BACKGROUND, PREFERENCE_GAP, PREFERENCE_PADDING_X,
        PREFERENCE_PADDING_Y, preference_text_column,
    },
    foundation::{
        icon::{IconName, icon_view, provide_text_color},
        press::PressController,
        typography::line_height,
    },
    theme::{
        semantic::{DISABLED_ON_SURFACE, TEXT_BODY2},
        theme,
    },
};

/// The props of [`ArrowPreference`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ArrowPreferenceProps {
    /// Primary row title.
    pub title: Prop<SharedString>,
    /// Optional summary below the title.
    pub summary: Prop<Option<SharedString>>,
    /// Optional trailing value text shown beside the chevron.
    pub end_text: Prop<Option<SharedString>>,
    /// Optional leading icon slot.
    pub start_action: Prop<Option<Slot>>,
    /// Optional bottom content slot rendered beneath the main row (e.g. embedded `Slider`).
    pub bottom: Prop<Option<Slot>>,
    /// Disables presses and dims the row.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Latches the pressed highlight state while an attached dialog/sheet is open (`holdDownState`).
    #[prop(default)]
    pub hold_down: Prop<bool>,
    /// Optional accessible label override.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`ArrowPreference`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArrowPreferenceEvent {
    /// Emitted when the row is pressed.
    Press,
}

/// Miuix preference row with trailing value text and chevron arrow.
#[component]
pub fn ArrowPreference(
    props: ArrowPreferenceProps,
    cx: Scope<ArrowPreferenceEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let disabled = props.disabled;
    let end_color = move || {
        if disabled.get() {
            t.color(DISABLED_ON_SURFACE)
        } else {
            t.color(PREFERENCE_ACTION)
        }
    };

    let press_ctrl = PressController::indication();
    let hold_down = props.hold_down;
    let pressed = signal(false);
    let hold_memo = computed(move || hold_down.get());
    let first_hold = stored(true);
    effect(move || {
        let held = hold_memo.get();
        press_ctrl.set_held(held);
        if first_hold.get() {
            first_hold.replace(false);
            if held {
                press_ctrl.down(true);
            }
            return;
        }
        untracked(|| {
            if held {
                press_ctrl.down(true);
            } else if !pressed.get_untracked() {
                press_ctrl.up();
            }
        });
    });

    let bottom_hovered = stored(false);
    let bottom_touched = stored(false);
    let has_bottom = computed(move || props.bottom.get().is_some());

    // Exact `ArrowSection.kt` + `BasicComponent.kt` `bottomAction`:
    // Use a native host `view()` (not nested `nsh_base::button`) so `start_action` and `bottom`
    // slots project directly from TSX onto `ArrowPreference` with zero slot warning, while
    // wrapping BOTH the main row AND optional `bottom` slot (e.g. `Volume` `Slider`) inside ONE
    // unified clickable surface sharing `indication_overlay()`.
    press_ctrl.bind(
        view()
            .accessible(true)
            .role(AccessibilityRole::Button)
            .focusable(move || !disabled.get())
            .disabled(disabled)
            .optional_label(props.accessibility_label)
            .cursor_pointer()
            .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
            .on_mouse_enter(move |_: &MouseEvent| {
                press_ctrl.hover_enter(!disabled.get_untracked());
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                bottom_hovered.replace(false);
                press_ctrl.hover_leave();
            })
            .on_touch(move |ev: &nsh_core::TouchEvent| {
                if ev.phase == nsh_core::TouchPhase::Cancel {
                    pressed.set(false);
                    bottom_touched.replace(false);
                    if !hold_down.get_untracked() {
                        press_ctrl.cancel();
                    }
                }
            })
            .on_press_down(move |_: &PressEvent| {
                if !disabled.get_untracked() && !bottom_hovered.get() && !bottom_touched.get() {
                    pressed.set(true);
                    press_ctrl.down(true);
                }
            })
            .on_press_up(move |_: &PressEvent| {
                pressed.set(false);
                if !hold_down.get_untracked() {
                    press_ctrl.up();
                }
            })
            .on_press(move |_: &PressEvent| {
                if disabled.get_untracked() {
                    return;
                }
                let in_bottom = bottom_hovered.get() || bottom_touched.replace(false);
                if !in_bottom {
                    cx.emit(ArrowPreferenceEvent::Press);
                }
            })
            .relative()
            .w_full()
            .flex_col()
            .overflow_hidden()
            .bg(move || t.color(PREFERENCE_BACKGROUND))
            .child(press_ctrl.indication_overlay())
            .child(
                view()
                    .w_full()
                    .min_h(move || if has_bottom.get() { px(44.0) } else { px(56.0) })
                    .flex_row()
                    .items_center()
                    .gap(move || t.length(PREFERENCE_GAP))
                    .px(move || t.length(PREFERENCE_PADDING_X))
                    .pt(move || t.length(PREFERENCE_PADDING_Y))
                    .pb(move || {
                        if has_bottom.get() {
                            px(8.0)
                        } else {
                            t.length(PREFERENCE_PADDING_Y)
                        }
                    })
                    .child(props.start_action.place(|s| s.flex_shrink_0()))
                    .child(preference_text_column(props.title, props.summary, disabled))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .flex_shrink_0()
                            .text_color(end_color)
                            .child(dynamic(move || {
                                props.end_text.get().filter(|s| !s.is_empty()).map(|val| {
                                    text(val)
                                        .text_size(move || t.length(TEXT_BODY2))
                                        .line_height(move || line_height(t.length(TEXT_BODY2)))
                                        .text_color(end_color)
                                })
                            }))
                            .child(icon_view(t, || IconName::ChevronRight, || px(16.0))),
                    ),
            )
            .child(props.bottom.place(move |s| {
                s.w_full()
                    .px(move || t.length(PREFERENCE_PADDING_X))
                    .pb(move || t.length(PREFERENCE_PADDING_Y))
                    .on_mouse_enter(move |_: &MouseEvent| {
                        bottom_hovered.replace(true);
                    })
                    .on_mouse_leave(move |_: &MouseEvent| {
                        bottom_hovered.replace(false);
                    })
                    .on_touch(move |ev: &nsh_core::TouchEvent| match ev.phase {
                        nsh_core::TouchPhase::Start | nsh_core::TouchPhase::Move => {
                            bottom_touched.replace(true);
                        }
                        nsh_core::TouchPhase::Cancel => {
                            bottom_touched.replace(false);
                        }
                        nsh_core::TouchPhase::End => {}
                    })
                    .on_press_down(move |_: &PressEvent| {
                        bottom_touched.replace(true);
                    })
            })),
    )
}
