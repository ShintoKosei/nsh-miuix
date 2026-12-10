//! `Surface`: Miuix page canvas container painting `surface` and `on-surface`.

use nsh_core::prelude::*;

use crate::{
    foundation::icon::provide_text_color,
    theme::{
        semantic::{ON_SURFACE, SURFACE},
        theme,
    },
    tokens,
};

tokens! {
    /// Background fill of [`Surface`].
    SURFACE_BACKGROUND: Color = "surface-background" => |t| t.color(SURFACE),
    /// Default text and icon color inside [`Surface`].
    SURFACE_FOREGROUND: Color = "surface-foreground" => |t| t.color(ON_SURFACE),
}

/// The props of [`Surface`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SurfaceProps {
    /// Content rendered on the surface.
    pub children: Prop<Children>,
}

/// Miuix page canvas container: fills with `surface` (`#f7f7f7` light / `#000000`
/// dark) and provides `on-surface` text color to descendant icons and text.
#[component]
pub fn Surface(props: SurfaceProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    view()
        .flex_col()
        .bg(move || t.color(SURFACE_BACKGROUND))
        .text_color(move || t.color(SURFACE_FOREGROUND))
        .child(props.children)
}
