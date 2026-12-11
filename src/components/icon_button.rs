//! `IconButton`: compact square/circular icon press target built on `nsh_base::button`.

use nsh_base::button as base_button;
use nsh_core::{element::animated_value, prelude::*};

use crate::{
    components::{floating_toolbar::FloatingToolbarContext, top_app_bar::TopAppBarGlassContext},
    foundation::{
        icon::{IconName, icon_size_token, icon_view, provide_icon_size, provide_text_color},
        press::PressController,
        size::{Size, control_height_token, hit_slop},
    },
    theme::{
        TRANSPARENT,
        semantic::{
            DISABLED_ON_SURFACE, GLASS_EDGE_STROKE, GLASS_NAV_BAR_BACKGROUND, ON_PRIMARY,
            ON_SURFACE, RADIUS_FULL, SURFACE_CONTAINER_HIGH,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// Resting fill of [`IconButton`] (`transparent`).
    ICON_BUTTON_BACKGROUND: Color = "icon-button-background" => |_t| TRANSPARENT,
    /// Hover fill of [`IconButton`].
    ICON_BUTTON_HOVER: Color = "icon-button-hover" => |t| t.color(SURFACE_CONTAINER_HIGH),
    /// Icon foreground color of [`IconButton`].
    ICON_BUTTON_FOREGROUND: Color = "icon-button-foreground" => |t| t.color(ON_SURFACE),
    /// Corner radius of [`IconButton`] (`9999px` circular by default).
    ICON_BUTTON_RADIUS: Length = "icon-button-radius" => |t| t.length(RADIUS_FULL),
}

/// The props of [`IconButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconButtonProps {
    /// Optional built-in icon name (or pass custom icon via `children`).
    pub icon: Prop<Option<IconName>>,
    /// Control size (`"xs"`, `"sm"`, `"md"`, or `"lg"`).
    #[prop(default)]
    pub size: Prop<Size>,
    /// Optional explicit icon glyph size in logical points (scaled by `Theme::scale_factor`).
    pub icon_size: Prop<Option<f32>>,
    /// Disables presses and dims the icon.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Explicitly forces OS4 frosted circular glass pill styling (`GlassIconButton.kt`);
    /// when omitted inside a Glass `TopAppBar`, fades in automatically as content scrolls underneath.
    pub glass: Prop<Option<bool>>,
    /// Accessible name for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional custom icon children when `icon` is omitted.
    pub children: Prop<Children>,
}

/// Events emitted by [`IconButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IconButtonEvent {
    /// Emitted when activated.
    Press,
}

/// Miuix circular icon button wrapping `nsh_base::button`, with automatic OS4
/// floating frosted circular glass capsule surface inside `GlassTopAppBar`.
#[component]
pub fn IconButton(props: IconButtonProps, cx: Scope<IconButtonEvent>) -> impl IntoElement {
    provide_text_color();
    let size = props.size;
    let icon_size_prop = props.icon_size;
    provide_icon_size(move || size.get());
    let t = theme();
    let disabled = props.disabled;
    let glass_prop = props.glass;
    let topbar_ctx = use_context::<TopAppBarGlassContext>();
    let toolbar_ctx = use_context::<FloatingToolbarContext>();

    let is_topbar_glass = move || {
        glass_prop
            .get()
            .unwrap_or_else(|| topbar_ctx.is_some_and(|c| c.glass.get()))
    };
    let glass_active = computed(move || match glass_prop.get() {
        Some(true) => true,
        Some(false) => false,
        None => topbar_ctx.is_some_and(|c| c.glass.get() && c.scrolled.get()),
    });

    // Exact `GlassTopAppBar.kt:350-374`: `350ms` linear fade-in of floating circular
    // glass capsule (`44×44`) when scrolled content enters beneath the top bar.
    let glass_alpha = animated_value(if glass_active.get_untracked() {
        1.0
    } else {
        0.0
    });
    let first_glass = stored(true);
    effect(move || {
        let on = glass_active.get();
        if first_glass.get() {
            first_glass.replace(false);
            return;
        }
        let target = if on { 1.0 } else { 0.0 };
        untracked(|| {
            if reduce_motion() {
                glass_alpha.set(target);
            } else {
                let _ = glass_alpha.timing(target, 300.0, Easing::Linear);
            }
        });
    });

    let side = move || {
        if is_topbar_glass() && size.get() == Size::Md {
            px(44.0)
        } else {
            t.length(control_height_token(size.get()))
        }
    };

    let press_ctrl = PressController::indication();
    let tooltip_lp = use_context::<crate::components::tooltip::TooltipLongPressContext>();
    let use_glass_indication = glass_prop
        .get_untracked()
        .unwrap_or_else(|| topbar_ctx.is_some_and(|c| c.glass.get_untracked()));
    let glass_shadow = vec![BoxShadow {
        offset_x: px(0.0),
        offset_y: px(2.0),
        blur: px(16.0),
        spread: px(0.0),
        color: rgba(0x0000000d).into(),
        inset: false,
    }];

    // Keep `base_button()` as the root element (required so `DropdownMenu.trigger` & `Tooltip`
    // receive activation directly), without `overflow_hidden()` on the root so the circular
    // floating shadow renders cleanly while the glass disc & hover overlay clip individually.
    let btn = base_button()
        .disabled(disabled)
        .accessibility_label(props.accessibility_label)
        .hit_slop(move || hit_slop(t, side()))
        .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
        .on_mouse_enter(move |_: &MouseEvent| press_ctrl.hover_enter(!disabled.get_untracked()))
        .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
        .on_press_down(move |_: &_| press_ctrl.down(!disabled.get_untracked()))
        .on_press_up(move |_: &_| press_ctrl.up())
        .on_press(move |_: &_| cx.emit(IconButtonEvent::Press))
        .relative()
        .items_center()
        .justify_center()
        .w(side)
        .h(side)
        .rounded(move || t.length(ICON_BUTTON_RADIUS))
        .bg(move || t.color(ICON_BUTTON_BACKGROUND))
        .style_when(
            move || glass_active.get(),
            move |s| s.shadow(glass_shadow.clone()),
        )
        .text_color(move || {
            if disabled.get() {
                t.color(DISABLED_ON_SURFACE)
            } else if toolbar_ctx.is_some_and(|c| c.on_accent.get()) {
                t.color(ON_PRIMARY)
            } else {
                t.color(ICON_BUTTON_FOREGROUND)
            }
        })
        .child({
            // Android `TopAppBar` auto-glass buttons already sit over the bar's progressive blur;
            // skip duplicate per-button `Backdrop` sampling (saving 2 full-page CPU recordings/frame)
            // while keeping translucent capsule fill, specular edge stroke, and shadow intact.
            let skip_android_topbar_blur = move || {
                nsh_core::element::os() == nsh_core::platform::Os::Android
                    && topbar_ctx.is_some()
                    && glass_prop.get().is_none()
            };
            view()
                .test_id("glass-icon-button-surface")
                .absolute()
                .inset_0()
                .rounded(move || t.length(ICON_BUTTON_RADIUS))
                .overflow_hidden()
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    crate::components::blur::ios_glass_tint(t.color(GLASS_NAV_BAR_BACKGROUND), 0.35)
                })
                .border(px(0.8))
                .border_color(move || t.color(GLASS_EDGE_STROKE))
                .backdrop_material(
                    if nsh_core::element::os() == nsh_core::platform::Os::Android
                        && topbar_ctx.is_some()
                        && glass_prop.get_untracked().is_none()
                    {
                        nsh_core::BackdropMaterial::default()
                    } else {
                        nsh_core::BackdropMaterial::Thin
                    },
                )
                .style_when(
                    move || glass_active.get() && !t.is_dark() && !skip_android_topbar_blur(),
                    |s| {
                        if nsh_core::element::os() == nsh_core::platform::Os::Ios {
                            s.backdrop_blur(px(30.0))
                        } else {
                            s.backdrop_blur(px(20.0))
                                .backdrop_saturate(1.80)
                                .backdrop_brightness(1.05)
                        }
                    },
                )
                .style_when(
                    move || glass_active.get() && t.is_dark() && !skip_android_topbar_blur(),
                    |s| {
                        if nsh_core::element::os() == nsh_core::platform::Os::Ios {
                            s.backdrop_blur(px(30.0))
                        } else {
                            s.backdrop_blur(px(20.0))
                                .backdrop_saturate(1.60)
                                .backdrop_brightness(0.96)
                        }
                    },
                )
                .bind_opacity(&glass_alpha)
        })
        .child(
            view()
                .absolute()
                .inset_0()
                .rounded(move || t.length(ICON_BUTTON_RADIUS))
                .overflow_hidden()
                .pointer_events(PointerEvents::None)
                .child(if use_glass_indication {
                    press_ctrl.indication_overlay_glass_button()
                } else {
                    press_ctrl.indication_overlay()
                }),
        )
        .child(dynamic(move || {
            props.icon.get().map(|name| {
                icon_view(
                    t,
                    move || name.clone(),
                    move || {
                        if let Some(custom) = icon_size_prop.get() {
                            px(custom * t.scale_factor())
                        } else if size.get() == Size::Md {
                            if is_topbar_glass() {
                                px(28.0 * t.scale_factor())
                            } else {
                                px(24.0 * t.scale_factor())
                            }
                        } else {
                            t.length(icon_size_token(size.get()))
                        }
                    },
                )
            })
        }))
        .child(props.children);
    let btn = match tooltip_lp {
        Some(lp) => lp.bind_component_long_press(btn, move || disabled.get_untracked()),
        None => btn,
    };
    press_ctrl.bind_component(btn)
}
