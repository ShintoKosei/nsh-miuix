//! `HorizontalDivider`: Miuix hairline divider consuming `divider-line`, with
//! optional leading inset for list rows inside a `Card`.

use nsh_core::prelude::*;

use crate::{
    theme::{semantic::DIVIDER_LINE, theme},
    tokens,
};

tokens! {
    /// Stroke color of [`HorizontalDivider`].
    DIVIDER_COLOR: Color = "divider-color" => |t| t.color(DIVIDER_LINE),
    /// Thickness of [`HorizontalDivider`] (`0.75px`, exact `compose-miuix-ui/miuix` `DividerDefaults.Thickness`).
    DIVIDER_THICKNESS: Length = "divider-thickness" => |t| t.px(0.75),
}

/// The props of [`HorizontalDivider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HorizontalDividerProps {
    /// Horizontal inset in points on both sides (`16` by default so card dividers never run edge-to-edge).
    #[prop(default = 16.0)]
    pub inset: Prop<f32>,
}

/// Hairline horizontal divider hidden from screen readers.
#[component]
pub fn HorizontalDivider(props: HorizontalDividerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    view()
        .w_full()
        .px(move || px(props.inset.get().max(0.0)))
        .accessible(false)
        .accessibility_elements_hidden(true)
        .child(
            view()
                .w_full()
                .h(move || t.length(DIVIDER_THICKNESS))
                .bg(move || t.color(DIVIDER_COLOR)),
        )
}

/// The props of [`VerticalDivider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VerticalDividerProps {
    /// Vertical inset in points on top and bottom (`0` by default).
    #[prop(default = 0.0)]
    pub inset: Prop<f32>,
}

/// Hairline vertical divider hidden from screen readers.
#[component]
pub fn VerticalDivider(props: VerticalDividerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    view()
        .h_full()
        .py(move || px(props.inset.get().max(0.0)))
        .accessible(false)
        .accessibility_elements_hidden(true)
        .child(
            view()
                .h_full()
                .w(move || t.length(DIVIDER_THICKNESS))
                .bg(move || t.color(DIVIDER_COLOR)),
        )
}
