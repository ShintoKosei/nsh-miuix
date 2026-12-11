//! `FloatingActionButton`: Miuix circular floating action button (`60×60`,
//! `primary` fill, elevation shadow, press sink feedback, aligned 1:1 with
//! `compose-miuix-ui/miuix` `FloatingActionButton.kt`).

use nsh_base::button as base_button;
use nsh_core::prelude::*;

use crate::{
    foundation::{
        icon::{IconName, icon_view, provide_text_color},
        motion::{MotionTokens, Presence},
        press::PressController,
    },
    theme::{
        semantic::{
            DISABLED_ON_PRIMARY_BUTTON, DISABLED_PRIMARY_BUTTON, GLASS_EDGE_STROKE,
            GLASS_POPUP_BACKGROUND, ON_PRIMARY, ON_SURFACE, PRIMARY, RADIUS_FULL,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// FloatingActionButton fill (`primary`).
    FAB_BACKGROUND: Color = "fab-background" => |t| t.color(PRIMARY),
    /// FloatingActionButton foreground (`on-primary`).
    FAB_FOREGROUND: Color = "fab-foreground" => |t| t.color(ON_PRIMARY),
    /// FloatingActionButton diameter (`60px`, exact `compose-miuix-ui/miuix` `FloatingActionButtonDefaults`).
    FAB_SIZE: Length = "fab-size" => |t| t.px(60.0),
    /// FloatingActionButton shadow color.
    FAB_SHADOW: Color = "fab-shadow" => |t| t.light_dark_css("rgba(0, 0, 0, 0.2)", "rgba(0, 0, 0, 0.45)"),
}

/// The props of [`FloatingActionButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FloatingActionButtonProps {
    /// Optional built-in icon name (renders centered inside the circular button).
    pub icon: Prop<Option<IconName>>,
    /// Uses OS4 translucent frosted glass FAB styling (`56px`, `backdrop_blur(40px)`, specular rim, `on-surface` icon).
    #[prop(default)]
    pub glass: Prop<bool>,
    /// Disables presses and dims the button.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Smoothly hides/shrinks the FAB (e.g. while scrolling down to avoid covering content).
    #[prop(default)]
    pub hidden: Prop<bool>,
    /// Accessible label for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional custom children (used instead of or alongside `icon`).
    pub children: Prop<Children>,
}

/// Events emitted by [`FloatingActionButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FloatingActionButtonEvent {
    /// Emitted when activated.
    Press,
}

/// Miuix circular floating action button (`60×60`).
#[component]
pub fn FloatingActionButton(
    props: FloatingActionButtonProps,
    cx: Scope<FloatingActionButtonEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let disabled = props.disabled;
    let hidden = props.hidden;
    let glass = props.glass;
    let icon = props.icon;
    let use_glass = move || glass.get() && t.is_os4();

    let bg = move || {
        if disabled.get() {
            t.color(DISABLED_PRIMARY_BUTTON)
        } else if use_glass() {
            t.color(GLASS_POPUP_BACKGROUND)
        } else {
            t.color(FAB_BACKGROUND)
        }
    };
    let fg = move || {
        if disabled.get() {
            t.color(DISABLED_ON_PRIMARY_BUTTON)
        } else if use_glass() {
            t.color(ON_SURFACE)
        } else {
            t.color(FAB_FOREGROUND)
        }
    };

    let content = view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .child(dynamic(move || {
            icon.get()
                .map(|name| icon_view(t, move || name.clone(), || px(26.0)))
        }))
        .child(props.children);

    let press_ctrl = PressController::indication();
    let vis_presence = Presence::with_springs(
        move || !hidden.get(),
        MotionTokens::nav_bar_show_hide(),
        MotionTokens::nav_bar_show_hide(),
    );
    let show_scale = vis_presence.progress.interpolate(&[0.0, 1.0], &[0.62, 1.0]);
    let combined_scale = press_ctrl.scale.mul(&show_scale);

    when(
        move || vis_presence.mounted.get(),
        move || {
            base_button()
                .test_id("floating-action-button")
                .disabled(move || disabled.get() || hidden.get())
                .accessibility_label(props.accessibility_label)
                .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
                .on_press_down(move |_: &_| {
                    press_ctrl.down(!disabled.get_untracked() && !hidden.get_untracked())
                })
                .on_mouse_enter(move |_: &MouseEvent| {
                    press_ctrl.hover_enter(!disabled.get_untracked());
                })
                .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
                .on_press_up(move |_: &_| press_ctrl.up())
                .on_press(move |_: &_| cx.emit(FloatingActionButtonEvent::Press))
                .relative()
                .origin_center()
                .min_w(move || {
                    if use_glass() {
                        px(56.0 * t.scale_factor())
                    } else {
                        t.length(FAB_SIZE)
                    }
                })
                .min_h(move || {
                    if use_glass() {
                        px(56.0 * t.scale_factor())
                    } else {
                        t.length(FAB_SIZE)
                    }
                })
                .items_center()
                .justify_center()
                .rounded(move || t.length(RADIUS_FULL))
                .overflow_hidden()
                .bg(move || {
                    if use_glass() {
                        AdaptiveColor::TRANSPARENT
                    } else {
                        bg()
                    }
                })
                .text_color(fg)
                .child(when(use_glass, move || {
                    view()
                        .absolute()
                        .inset_0()
                        .rounded(move || t.length(RADIUS_FULL))
                        .overflow_hidden()
                        .pointer_events(PointerEvents::None)
                        .bg(move || crate::components::blur::ios_glass_tint(bg(), 0.35))
                        .backdrop_material(nsh_core::BackdropMaterial::Thin)
                        .style_when(
                            || nsh_core::element::os() == nsh_core::platform::Os::Ios,
                            |s| s.backdrop_blur(px(30.0)),
                        )
                        .style_when(
                            || nsh_core::element::os() != nsh_core::platform::Os::Ios,
                            |s| s.backdrop_blur(px(40.0)).backdrop_saturate(1.38),
                        )
                        .border(px(1.0))
                        .border_color(move || t.color(GLASS_EDGE_STROKE))
                }))
                .pointer_events(move || {
                    if vis_presence.closing.get() {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    }
                })
                .style_with(move |s| {
                    let c = t.color(FAB_SHADOW);
                    let col = if t.is_dark() { c.dark } else { c.light };
                    s.shadow(vec![BoxShadow {
                        offset_x: px(0.0),
                        offset_y: px(4.0),
                        blur: px(12.0),
                        spread: px(0.0),
                        color: col.into(),
                        inset: false,
                    }])
                })
                .bind_opacity(&vis_presence.progress)
                .bind_scale(&combined_scale)
                .child(when(use_glass, move || press_ctrl.indication_overlay()))
                .child(when(
                    move || !use_glass(),
                    move || press_ctrl.indication_overlay_on_accent(),
                ))
                .child(content.clone())
        },
    )
}
