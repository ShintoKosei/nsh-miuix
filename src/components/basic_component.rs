//! `BasicComponent`: unified Miuix preference row skeleton with optional start
//! action slot, title/summary stack, optional end action slot, and full-row
//! press wash.

use nsh_base::button as base_button;
use nsh_core::prelude::*;

use crate::{
    foundation::{icon::provide_text_color, press::PressController, typography::line_height},
    theme::{
        TRANSPARENT,
        seeds::SPACING,
        semantic::{
            DISABLED_ON_SURFACE, ON_SURFACE_CONTAINER, ON_SURFACE_VARIANT_ACTIONS,
            ON_SURFACE_VARIANT_SUMMARY, RADIUS_MD, SURFACE_CONTAINER_HIGH,
            SURFACE_CONTAINER_HIGHEST, TEXT_BODY1, TEXT_BODY2,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// Horizontal padding of a preference row (`16px`, exact `compose-miuix-ui/miuix` `insideMargin`).
    PREFERENCE_PADDING_X: Length = "preference-padding-x" => |t| t.length(SPACING) * 4.0,
    /// Vertical padding of a preference row (`15px`, matching `compose-miuix-ui/miuix` `min-height: 56px`).
    PREFERENCE_PADDING_Y: Length = "preference-padding-y" => |t| t.length(SPACING) * 3.75,
    /// Horizontal gap between slots in a preference row (`12px`).
    PREFERENCE_GAP: Length = "preference-gap" => |t| t.length(SPACING) * 3.0,
    /// Resting row background (`transparent`, inheriting enclosing `Card`).
    PREFERENCE_BACKGROUND: Color = "preference-background" => |_t| TRANSPARENT,
    /// Row background while hovered (`surface-container-high`).
    PREFERENCE_HOVER: Color = "preference-hover" => |t| t.color(SURFACE_CONTAINER_HIGH),
    /// Row background while pressed (`surface-container-highest`).
    PREFERENCE_ACTIVE: Color = "preference-active" => |t| t.color(SURFACE_CONTAINER_HIGHEST),
    /// Row title text color (`on-surface-container`).
    PREFERENCE_TITLE: Color = "preference-title" => |t| t.color(ON_SURFACE_CONTAINER),
    /// Row summary text color (`on-surface-variant-summary`).
    PREFERENCE_SUMMARY: Color = "preference-summary" => |t| t.color(ON_SURFACE_VARIANT_SUMMARY),
    /// Row trailing value/icon color (`on-surface-variant-actions`).
    PREFERENCE_ACTION: Color = "preference-action" => |t| t.color(ON_SURFACE_VARIANT_ACTIONS),
    /// Row title font size (`16px`, Miuix `body1`).
    PREFERENCE_TITLE_FONT_SIZE: Length = "preference-title-font-size" => |t| t.length(TEXT_BODY1),
    /// Row summary font size (`14px`, exact `compose-miuix-ui/miuix` `body2`).
    PREFERENCE_SUMMARY_FONT_SIZE: Length = "preference-summary-font-size" => |t| t.length(TEXT_BODY2),
    /// Concentric inset hover/active radius for preference rows (`12px` = `Card 16px - 4px`).
    PREFERENCE_HOVER_RADIUS: Length = "preference-hover-radius" => |t| t.length(RADIUS_MD),
}

/// The props of [`BasicComponent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BasicComponentProps {
    /// Primary row title.
    pub title: Prop<SharedString>,
    /// Optional secondary summary line below the title.
    pub summary: Prop<Option<SharedString>>,
    /// Optional leading icon or badge slot.
    pub start_action: Prop<Option<Slot>>,
    /// Optional trailing control or label slot.
    pub end_action: Prop<Option<Slot>>,
    /// When `true` (default), the row is pressable and emits `onPress`.
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// Disables presses and dims the row text.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional accessible label override.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`BasicComponent`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BasicComponentEvent {
    /// Emitted when an interactive, enabled row is pressed.
    Press,
}

/// Renders the shared Miuix title + optional summary text stack used across all
/// preference rows.
pub(crate) fn preference_text_column(
    title: Prop<SharedString>,
    summary: Prop<Option<SharedString>>,
    disabled: Prop<bool>,
) -> View {
    let t = theme();
    let title_size = move || t.length(PREFERENCE_TITLE_FONT_SIZE);
    let summary_size = move || t.length(PREFERENCE_SUMMARY_FONT_SIZE);
    view()
        .flex_1()
        .min_w(px(0.0))
        .flex_col()
        .gap(px(2.0))
        .child(
            text(title)
                .text_size(title_size)
                .line_height(move || line_height(title_size()))
                .font_weight(FontWeight::NORMAL)
                .text_color(move || {
                    if disabled.get() {
                        t.color(DISABLED_ON_SURFACE)
                    } else {
                        t.color(PREFERENCE_TITLE)
                    }
                }),
        )
        .child(dynamic(move || {
            summary.get().filter(|s| !s.is_empty()).map(|s| {
                text(s)
                    .text_size(summary_size)
                    .line_height(move || line_height(summary_size()))
                    .text_color(move || {
                        if disabled.get() {
                            t.color(DISABLED_ON_SURFACE)
                        } else {
                            t.color(PREFERENCE_SUMMARY)
                        }
                    })
            })
        }))
}

/// Unified Miuix preference row skeleton.
#[component]
pub fn BasicComponent(
    props: BasicComponentProps,
    cx: Scope<BasicComponentEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let disabled = props.disabled;
    let body = view()
        .flex_row()
        .items_center()
        .w_full()
        .min_h(px(56.0))
        .gap(move || t.length(PREFERENCE_GAP))
        .px(move || t.length(PREFERENCE_PADDING_X))
        .py(move || t.length(PREFERENCE_PADDING_Y))
        .child(props.start_action.place(|s| s.flex_shrink_0()))
        .child(preference_text_column(props.title, props.summary, disabled))
        .child(props.end_action.place(|s| s.flex_shrink_0()));

    if !props.interactive.get_untracked() {
        return body.into_element();
    }

    let press_ctrl = PressController::indication();

    press_ctrl
        .bind_component(
            base_button()
                .disabled(disabled)
                .accessibility_label(props.accessibility_label)
                .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
                .on_mouse_enter(move |_: &MouseEvent| {
                    press_ctrl.hover_enter(!disabled.get_untracked());
                })
                .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
                .on_press_down(move |_: &_| press_ctrl.down(!disabled.get_untracked()))
                .on_press_up(move |_: &_| press_ctrl.up())
                .on_press(move |_: &_| cx.emit(BasicComponentEvent::Press))
                .relative()
                .w_full()
                .overflow_hidden()
                .bg(move || t.color(PREFERENCE_BACKGROUND))
                .child(press_ctrl.indication_overlay())
                .child(body),
        )
        .into_element()
}
