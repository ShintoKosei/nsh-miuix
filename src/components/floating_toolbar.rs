//! `FloatingToolbar`: Miuix OS4 frosted glass or solid primary floating action
//! toolbar aligned 1:1 with `compose-miuix-ui/miuix` `FloatingToolbar.kt` and
//! `GlassFloatingToolbar.kt`:
//! - Anchored strictly inside `Scaffold`'s right safe content rectangle (clears
//!   the sidebar on the left, `TopAppBar` / collapsed top capsule at the top,
//!   and `NavigationBar` at the bottom).
//! - Smooth spring `Presence` scale/opacity enter & exit (`folme(1.0, 0.30)`)
//!   plus `LayoutTransition::spring` when switching position or orientation.

use nsh_core::{element::LayoutTransition, prelude::*};

use crate::{
    components::scaffold::ScaffoldContentContext,
    foundation::{
        icon::provide_text_color,
        motion::{MotionTokens, Presence},
    },
    theme::{
        semantic::{
            GLASS_EDGE_STROKE, GLASS_POPUP_BACKGROUND, ON_PRIMARY, ON_SURFACE, PRIMARY, RADIUS_FULL,
        },
        theme,
    },
};

/// Placement of [`FloatingToolbar`] inside `Scaffold`'s right content safe area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FloatingToolbarPosition {
    /// Top-start corner (below `TopAppBar` / top capsule).
    TopStart,
    /// Vertically centered on the leading edge.
    CenterStart,
    /// Bottom-start corner (above `NavigationBar`).
    BottomStart,
    /// Top-end corner (below `TopAppBar` / top capsule).
    TopEnd,
    /// Vertically centered on the trailing edge.
    CenterEnd,
    /// Bottom-end corner (above `NavigationBar`).
    BottomEnd,
    /// Top-center (below `TopAppBar` / top capsule).
    TopCenter,
    /// Bottom-center (above `NavigationBar`, default).
    #[default]
    BottomCenter,
    /// Centered inside the content safe area.
    Center,
}

nsh_core::static_reactive!(FloatingToolbarPosition: FloatingToolbarPosition);

/// Layout axis of [`FloatingToolbar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FloatingToolbarOrientation {
    /// Horizontal pill bar (`default`).
    #[default]
    Horizontal,
    /// Vertical pill bar.
    Vertical,
}

nsh_core::static_reactive!(FloatingToolbarOrientation: FloatingToolbarOrientation);

/// The props of [`FloatingToolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FloatingToolbarProps {
    /// Controls animated `Presence` visibility (`true` by default).
    #[prop(default = true)]
    pub visible: Prop<bool>,
    /// Safe-area anchor position (`"topStart"`, `"centerStart"`, `"bottomStart"`,
    /// `"topEnd"`, `"centerEnd"`, `"bottomEnd"`, `"topCenter"`, `"bottomCenter"`, `"center"`).
    #[prop(default)]
    pub position: Prop<FloatingToolbarPosition>,
    /// Layout orientation (`"horizontal"` or `"vertical"`).
    #[prop(default)]
    pub orientation: Prop<FloatingToolbarOrientation>,
    /// Uses OS4 frosted glass capsule styling (`true`) vs solid primary capsule (`false`).
    #[prop(default = true)]
    pub glass: Prop<bool>,
    /// Toolbar action buttons (e.g. `IconButton`).
    pub children: Prop<Children>,
}

/// Context provided by [`FloatingToolbar`] so child [`crate::IconButton`] controls
/// automatically use crisp `on-primary` white icons on solid Original toolbars.
#[derive(Clone, Copy)]
pub(crate) struct FloatingToolbarContext {
    pub(crate) on_accent: Memo<bool>,
}

/// Miuix floating toolbar with safe-area avoidance, native `Presence` spring
/// show/hide, and `LayoutTransition::spring` repositioning.
#[component]
pub fn FloatingToolbar(props: FloatingToolbarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let visible = props.visible;
    let position = props.position;
    let orientation = props.orientation;
    let glass = props.glass;
    let content_ctx = use_context::<ScaffoldContentContext>();
    let on_accent = computed(move || !(glass.get() && t.is_os4()));
    provide_context(FloatingToolbarContext { on_accent });

    let vis_presence = Presence::with_springs(
        move || visible.get(),
        MotionTokens::nav_bar_show_hide(),
        MotionTokens::nav_bar_show_hide(),
    );
    let show_scale = vis_presence.progress.interpolate(&[0.0, 1.0], &[0.62, 1.0]);

    let anchor_ref = element_ref();
    let layout_key = computed(move || (position.get(), orientation.get()));
    let first_layout = stored(true);
    effect(move || {
        let _ = layout_key.get();
        if first_layout.get() {
            first_layout.replace(false);
            return;
        }
        if !reduce_motion() && vis_presence.mounted.get_untracked() {
            anchor_ref.animate_layout(LayoutTransition::spring(MotionTokens::nav_bar_show_hide()));
        }
    });

    let top_clear = move || {
        let sa_t = safe_area().top.0;
        let top_bar_h = content_ctx.map_or(0.0, |c| c.top_bar_height.get());
        let cap_h = content_ctx.map_or(0.0, |c| {
            if c.collapsed_capsule_start.get().is_some() {
                48.0 + sa_t
            } else {
                0.0
            }
        });
        px(top_bar_h.max(cap_h).max(sa_t) + 12.0)
    };

    let bottom_clear = move || {
        let bar_h = content_ctx.map_or(0.0, |c| c.bar_clearance.get());
        if bar_h > 4.0 {
            px(bar_h + 12.0)
        } else {
            px(16.0 + safe_area().bottom.0)
        }
    };

    let glass_shadow = vec![BoxShadow {
        offset_x: px(0.0),
        offset_y: px(6.0),
        blur: px(24.0),
        spread: px(0.0),
        color: rgba(0x0000001e).into(),
        inset: false,
    }];

    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::BoxNone)
        .child(when(
            move || vis_presence.mounted.get(),
            move || {
                let use_glass = move || glass.get() && t.is_os4();
                let fg = move || {
                    if use_glass() {
                        t.color(ON_SURFACE)
                    } else {
                        t.color(ON_PRIMARY)
                    }
                };
                let pos = position;
                let orient = orientation;
                view()
                    .test_id("floating-toolbar-safe-area")
                    .element_ref(&anchor_ref)
                    .absolute()
                    .top(top_clear)
                    .bottom(bottom_clear)
                    .left(move || {
                        let ls = if content_ctx.is_some_and(|c| c.overlay_start.get() > 0.5) {
                            0.0
                        } else {
                            safe_area().left.0
                        };
                        px(16.0 + ls)
                    })
                    .right(move || px(16.0 + safe_area().right.0))
                    .flex_col()
                    .pointer_events(PointerEvents::BoxNone)
                    .justify_start()
                    .style_when(
                        move || {
                            matches!(
                                pos.get(),
                                FloatingToolbarPosition::CenterStart
                                    | FloatingToolbarPosition::CenterEnd
                                    | FloatingToolbarPosition::Center
                            )
                        },
                        |s| s.justify_center(),
                    )
                    .style_when(
                        move || {
                            matches!(
                                pos.get(),
                                FloatingToolbarPosition::BottomStart
                                    | FloatingToolbarPosition::BottomCenter
                                    | FloatingToolbarPosition::BottomEnd
                            )
                        },
                        |s| s.justify_end(),
                    )
                    .items_start()
                    .style_when(
                        move || {
                            matches!(
                                pos.get(),
                                FloatingToolbarPosition::TopCenter
                                    | FloatingToolbarPosition::Center
                                    | FloatingToolbarPosition::BottomCenter
                            )
                        },
                        |s| s.items_center(),
                    )
                    .style_when(
                        move || {
                            matches!(
                                pos.get(),
                                FloatingToolbarPosition::TopEnd
                                    | FloatingToolbarPosition::CenterEnd
                                    | FloatingToolbarPosition::BottomEnd
                            )
                        },
                        |s| s.items_end(),
                    )
                    .child(
                        view()
                            .test_id("floating-toolbar")
                            .relative()
                            .p(px(6.0))
                            .gap(px(6.0))
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .style_when(
                                move || orient.get() == FloatingToolbarOrientation::Vertical,
                                |s| s.flex_col(),
                            )
                            .rounded(move || t.length(RADIUS_FULL))
                            .overflow_hidden()
                            .origin_center()
                            .pointer_events(move || {
                                if vis_presence.closing.get() {
                                    PointerEvents::None
                                } else {
                                    PointerEvents::Auto
                                }
                            })
                            .bg(move || {
                                if use_glass() {
                                    crate::components::blur::ios_glass_tint(
                                        t.color(GLASS_POPUP_BACKGROUND),
                                        0.35,
                                    )
                                } else {
                                    t.color(PRIMARY)
                                }
                            })
                            .text_color(fg)
                            .backdrop_material(nsh_core::BackdropMaterial::Thin)
                            .style_when(use_glass, move |s| {
                                let s = if nsh_core::element::os() == nsh_core::platform::Os::Ios {
                                    s.backdrop_blur(px(30.0))
                                } else {
                                    s.backdrop_blur(px(40.0)).backdrop_saturate(1.38)
                                };
                                s.border(px(1.0))
                                    .border_color(move || t.color(GLASS_EDGE_STROKE))
                            })
                            .shadow(glass_shadow.clone())
                            .bind_opacity(&vis_presence.progress)
                            .bind_scale(&show_scale)
                            .child(props.children),
                    )
            },
        ))
}
