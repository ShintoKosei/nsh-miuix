//! `SmallTitle`: Miuix section header displayed above grouped `Card` blocks.

use nsh_core::prelude::*;

use crate::{
    foundation::typography::{bold, line_height},
    theme::{
        seeds::SPACING,
        semantic::{ON_BACKGROUND_VARIANT, TEXT_BODY2},
        theme,
    },
    tokens,
};

tokens! {
    /// Text color of [`SmallTitle`] (`on-background-variant`, exact `compose-miuix-ui/miuix`).
    SMALL_TITLE_FOREGROUND: Color = "small-title-foreground" => |t| t.color(ON_BACKGROUND_VARIANT),
    /// Font size of [`SmallTitle`] (`14px` by default).
    SMALL_TITLE_FONT_SIZE: Length = "small-title-font-size" => |t| t.length(TEXT_BODY2),
    /// Horizontal padding of [`SmallTitle`] (`20px`, aligned with `compose-miuix-ui/miuix`).
    SMALL_TITLE_PADDING_X: Length = "small-title-padding-x" => |t| t.length(SPACING) * 5.0,
    /// Top padding of [`SmallTitle`] (`12px` by default).
    SMALL_TITLE_PADDING_TOP: Length = "small-title-padding-top" => |t| t.length(SPACING) * 3.0,
    /// Bottom padding of [`SmallTitle`] (`8px`, exact `compose-miuix-ui/miuix` vertical 8).
    SMALL_TITLE_PADDING_BOTTOM: Length = "small-title-padding-bottom" => |t| t.length(SPACING) * 2.0,
}

/// The props of [`SmallTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SmallTitleProps {
    /// Section heading text.
    pub text: Prop<SharedString>,
}

/// Miuix section heading placed above a grouped [`crate::Card`].
#[component]
pub fn SmallTitle(props: SmallTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    view()
        .px(move || t.length(SMALL_TITLE_PADDING_X))
        .pt(move || t.length(SMALL_TITLE_PADDING_TOP))
        .pb(move || t.length(SMALL_TITLE_PADDING_BOTTOM))
        .child(
            text(props.text)
                .role(AccessibilityRole::Header)
                .text_size(move || t.length(SMALL_TITLE_FONT_SIZE))
                .line_height(move || line_height(t.length(SMALL_TITLE_FONT_SIZE)))
                .font_weight(bold(t))
                .text_color(move || t.color(SMALL_TITLE_FOREGROUND)),
        )
}
