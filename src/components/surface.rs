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
    /// Shared element key for cross-screen hero transitions (`nsh 0.10.0+`).
    pub shared_element: Prop<Option<SharedString>>,
    /// Shared container bounds key for cross-screen container morphs (`nsh 0.10.0+`).
    pub shared_bounds: Prop<Option<SharedString>>,
    /// Shared element scope isolating keys within a named namespace (`nsh 0.11+`).
    pub shared_scope: Prop<Option<SharedString>>,
    /// How content follows bounds during a shared-element transition (`"layout"`, `"clip"`, or `"scale"`; `nsh 0.11+`).
    #[prop(default)]
    pub shared_resize: Prop<nsh_core::SharedResize>,
    /// Content rendered on the surface.
    pub children: Prop<Children>,
}

/// Miuix page canvas container: fills with `surface` (`#f7f7f7` light / `#000000`
/// dark) and provides `on-surface` text color to descendant icons and text.
#[component]
pub fn Surface(props: SurfaceProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let shared_el = props.shared_element;
    let shared_bd = props.shared_bounds;
    let shared_sc = props.shared_scope;
    let shared_rs = props.shared_resize;
    view()
        .flex_col()
        .bg(move || t.color(SURFACE_BACKGROUND))
        .text_color(move || t.color(SURFACE_FOREGROUND))
        .shared_element(move || {
            shared_el
                .get()
                .map(|s| std::sync::Arc::<str>::from(s.as_ref()))
        })
        .shared_bounds(move || {
            shared_bd
                .get()
                .map(|s| std::sync::Arc::<str>::from(s.as_ref()))
        })
        .shared_scope(move || {
            shared_sc
                .get()
                .map(|s| std::sync::Arc::<str>::from(s.as_ref()))
        })
        .shared_resize(move || shared_rs.get())
        .shared_transition(move || {
            let has_key = shared_el.get().is_some() || shared_bd.get().is_some();
            (has_key && !reduce_motion()).then_some(nsh_core::LayoutTransition::spring(
                crate::foundation::motion::MotionTokens::nav_push(),
            ))
        })
        .child(props.children)
}
