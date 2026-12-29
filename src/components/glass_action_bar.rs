//! `GlassActionBar`: centered floating frosted capsule for contextual actions,
//! aligned 1:1 with `compose-miuix-ui/miuix v0.9.5-rc07` `GlassActionBar.kt` and `GlassMotion.kt`.
//!
//! Shares the capsule geometry, glass materials, and item styling of [`crate::NavigationBar`],
//! gives each action a momentary pressed capsule highlight (`GLASS_NAV_INDICATOR_PRESSED`),
//! and animates enter/exit with `150ms` linear fade, `folme(0.82, 0.30)` vertical slide
//! (`ACTION_BAR_OFFSET_DP = 15.0`), and element-own `Styled::blur` (`NAV_HIDE_BLUR_DP = 18.0`).

use std::time::Duration;

use nsh_base::button as base_button;
use nsh_core::{element::animated_value, prelude::*};

use crate::{
    components::{navigation_bar::GLASS_NAV_BAR_HEIGHT, scaffold::ScaffoldContentContext},
    foundation::{
        icon::{IconName, icon_view, provide_text_color},
        motion::{
            FrameDriver, SpringChannel, SpringSpec, TimingChannel, apply_element_blur,
            compose_blur_to_d2d_sigma,
        },
        typography::{line_height, medium},
    },
    theme::{
        semantic::{
            GLASS_EDGE_STROKE, GLASS_NAV_BAR_BACKGROUND, GLASS_NAV_INDICATOR_PRESSED, ON_SURFACE,
            RADIUS_FULL, SURFACE_CONTAINER, TEXT_FOOTNOTE2,
        },
        theme,
    },
};

/// Vertical slide offset applied while [`GlassActionBar`] enters or exits (`GlassMotion.ACTION_BAR_OFFSET_DP`).
pub const ACTION_BAR_OFFSET_DP: f32 = 15.0;
/// Maximum element blur radius applied as [`GlassActionBar`] hides (`GlassMotion.NAV_HIDE_BLUR_DP`).
pub const ACTION_BAR_HIDE_BLUR_DP: f32 = 18.0;
/// Maximum default total width of a [`GlassActionBar`] capsule (`GlassNavigationBarDefaults.MaxWidth`).
pub const ACTION_BAR_MAX_WIDTH: f32 = 344.0;
/// Maximum width allocated per item slot (`GlassNavigationBarDefaults.MaxItemWidth`).
pub const ACTION_BAR_MAX_ITEM_WIDTH: f32 = 82.0;

/// Computes the default maximum capsule width for `item_count` equal slots
/// (`GlassNavigationBarDefaults.maxWidth`).
pub fn action_bar_max_width(item_count: usize) -> f32 {
    (8.0 * 2.0 + ACTION_BAR_MAX_ITEM_WIDTH * item_count as f32).min(ACTION_BAR_MAX_WIDTH)
}

/// One action item inside a [`GlassActionBar`].
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct GlassActionBarItem {
    /// Optional caption displayed beneath the icon.
    pub label: Option<SharedString>,
    /// Optional official Miuix symbol icon name.
    pub icon: Option<IconName>,
    /// Optional accessibility description for screen readers.
    pub content_description: Option<SharedString>,
    /// Disables activating this action.
    #[prop(default)]
    pub disabled: bool,
}

/// The props of [`GlassActionBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GlassActionBarProps {
    /// Actions in display order.
    #[prop(default)]
    pub items: Prop<Vec<GlassActionBarItem>>,
    /// Whether the action bar is visible (`true` by default).
    #[prop(default = true)]
    pub visible: Prop<bool>,
    /// Delay in milliseconds before entering from hidden state (`0` by default).
    #[prop(default)]
    pub enter_delay_ms: Prop<u32>,
    /// Minimum capsule/item height in points (defaults to `GLASS_NAV_BAR_HEIGHT`, `54px`).
    pub height: Prop<Option<f32>>,
    /// Optional maximum capsule width override in points.
    pub max_width: Prop<Option<f32>>,
    /// Enables OS4 frosted glass capsule styling (`true` by default).
    #[prop(default = true)]
    pub glass: Prop<bool>,
}

/// Events emitted by [`GlassActionBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GlassActionBarEvent {
    /// Emitted with the 0-based index of the activated action.
    #[args(index)]
    Action(usize),
}

/// Centered floating frosted glass capsule for contextual page actions.
#[component]
pub fn GlassActionBar(
    props: GlassActionBarProps,
    cx: Scope<GlassActionBarEvent>,
) -> impl IntoElement {
    let t = theme();
    let content_ctx = use_context::<ScaffoldContentContext>();
    let items = props.items;
    let visible = props.visible;
    let enter_delay_ms = props.enter_delay_ms;
    let height_prop = props.height;
    let max_width_prop = props.max_width;
    let glass = props.glass;

    let init_presented = visible.get_untracked() && enter_delay_ms.get_untracked() == 0;
    let presented = signal(init_presented);
    let mounted = signal(init_presented);
    let delay_gen = stored(0_u64);

    let fade_ch = stored(TimingChannel::settled(if init_presented {
        1.0
    } else {
        0.0
    }));
    let slide_ch = stored(SpringChannel::settled(if init_presented {
        0.0
    } else {
        ACTION_BAR_OFFSET_DP
    }));
    let driver = FrameDriver::new();

    let opacity_sig = signal(if init_presented { 1.0_f32 } else { 0.0_f32 });
    let offset_sig = signal(if init_presented {
        0.0_f32
    } else {
        ACTION_BAR_OFFSET_DP
    });

    let drive_to = move |show: bool| {
        let target_a = if show { 1.0_f32 } else { 0.0_f32 };
        let target_y = if show { 0.0_f32 } else { ACTION_BAR_OFFSET_DP };
        if show {
            mounted.set(true);
        }
        if reduce_motion() {
            driver.stop();
            fade_ch.with(|c| c.snap(target_a));
            slide_ch.with(|c| c.snap(target_y));
            opacity_sig.set(target_a);
            offset_sig.set(target_y);
            if !show {
                mounted.set(false);
            }
            return;
        }
        fade_ch.with(|c| c.start(target_a, 150.0, 0.0, Easing::Linear));
        slide_ch.with(|c| c.set_target(target_y, SpringSpec::folme(0.82, 0.30)));
        driver.start(move |dt| {
            let (a, a_moving) = fade_ch.with(|c| {
                let m = c.step(dt);
                (c.value.clamp(0.0, 1.0), m)
            });
            let (y, y_moving) = slide_ch.with(|c| {
                let m = c.step(dt);
                (c.value, m)
            });
            opacity_sig.set(a);
            offset_sig.set(y);
            let keep = a_moving || y_moving;
            if !keep && !presented.get_untracked() && a <= 0.002 {
                mounted.set(false);
            }
            keep
        });
    };

    let first_vis = stored(true);
    effect(move || {
        let vis = visible.get();
        let delay = enter_delay_ms.get();
        let token = delay_gen.get().wrapping_add(1);
        delay_gen.replace(token);
        untracked(|| {
            if first_vis.get() {
                first_vis.replace(false);
                if vis && !presented.get_untracked() {
                    if delay > 0 && !reduce_motion() {
                        set_timeout(Duration::from_millis(u64::from(delay)), move || {
                            if delay_gen.get() == token && visible.get_untracked() {
                                presented.set(true);
                                drive_to(true);
                            }
                        });
                    } else {
                        presented.set(true);
                        drive_to(true);
                    }
                }
                return;
            }
            if vis {
                if !presented.get_untracked() {
                    if delay > 0 && !reduce_motion() {
                        set_timeout(Duration::from_millis(u64::from(delay)), move || {
                            if delay_gen.get() == token && visible.get_untracked() {
                                presented.set(true);
                                drive_to(true);
                            }
                        });
                    } else {
                        presented.set(true);
                        drive_to(true);
                    }
                }
            } else {
                presented.set(false);
                drive_to(false);
            }
        });
    });

    let rail_inset = move || content_ctx.map_or(0.0, |c| c.overlay_start.get());

    let bar_h = move || {
        height_prop
            .get()
            .filter(|h| *h > 0.0)
            .unwrap_or_else(|| f32::from(t.length(GLASS_NAV_BAR_HEIGHT)))
    };

    when(
        move || mounted.get() && !items.get().is_empty(),
        move || {
            provide_text_color();

            let capsule_shadow_light = vec![BoxShadow {
                offset_x: px(0.0),
                offset_y: px(0.0),
                blur: px(24.0),
                spread: px(0.0),
                color: rgba(0x0000000d).into(),
                inset: false,
            }];
            let capsule_shadow_dark = vec![BoxShadow {
                offset_x: px(0.0),
                offset_y: px(0.0),
                blur: px(24.0),
                spread: px(0.0),
                color: rgba(0x00000038).into(),
                inset: false,
            }];

            let capsule = view()
                .test_id("glass-action-bar-capsule")
                .relative()
                .w_full()
                .max_w(move || {
                    let count = items.get().len();
                    px(max_width_prop
                        .get()
                        .unwrap_or_else(|| action_bar_max_width(count)))
                })
                .min_h(move || px(bar_h()))
                .px(px(8.0))
                .py(px(3.0))
                .rounded(move || t.length(RADIUS_FULL))
                .overflow_hidden()
                .opacity(move || opacity_sig.get())
                .translate_y(move || px(offset_sig.get()))
                .pointer_events(move || {
                    if visible.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .bg(move || {
                    if glass.get() && t.is_os4() {
                        crate::components::blur::ios_glass_tint(
                            t.color(GLASS_NAV_BAR_BACKGROUND),
                            0.35,
                        )
                    } else {
                        t.color(SURFACE_CONTAINER)
                    }
                })
                .backdrop_material(nsh_core::BackdropMaterial::Thin)
                .style_when(
                    move || glass.get() && t.is_os4() && !t.is_dark(),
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
                    move || glass.get() && t.is_os4() && t.is_dark(),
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
                .style_when(
                    move || !t.is_dark(),
                    move |s| s.shadow(capsule_shadow_light.clone()),
                )
                .style_when(
                    move || t.is_dark(),
                    move |s| s.shadow(capsule_shadow_dark.clone()),
                )
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .style_with(move |s| {
                            let blur_dp = (1.0 - opacity_sig.get()) * ACTION_BAR_HIDE_BLUR_DP;
                            let sigma = if blur_dp > 0.5 {
                                compose_blur_to_d2d_sigma(blur_dp)
                            } else {
                                0.0
                            };
                            apply_element_blur(s, sigma)
                        })
                        .child(dynamic(move || {
                            let list = items.get();
                            view().w_full().flex_row().items_center().children(
                                list.into_iter().enumerate().map(|(index, item)| {
                                    action_bar_item_view(
                                        t,
                                        index,
                                        item,
                                        visible,
                                        bar_h,
                                        move |idx| {
                                            cx.emit(GlassActionBarEvent::Action(idx));
                                        },
                                    )
                                }),
                            )
                        })),
                )
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::None)
                        .accessibility_elements_hidden(true)
                        .rounded(move || t.length(RADIUS_FULL))
                        .style_when(
                            move || glass.get() && t.is_os4(),
                            move |s| {
                                s.border(px(0.8))
                                    .border_color(move || t.color(GLASS_EDGE_STROKE))
                            },
                        ),
                );

            view()
                .test_id("glass-action-bar")
                .w_full()
                .flex_shrink_0()
                .pl(move || {
                    let base = if window().width.0 < 480.0 { 16.0 } else { 24.0 };
                    let ls = if rail_inset() <= 0.5 {
                        safe_area().left.0
                    } else {
                        rail_inset()
                    };
                    px(base + ls)
                })
                .pr(move || {
                    let base = if window().width.0 < 480.0 { 16.0 } else { 24.0 };
                    px(base + safe_area().right.0)
                })
                .pt(px(4.0))
                .pb(move || px(20.0 + safe_area().bottom.0))
                .items_center()
                .justify_center()
                .pointer_events(PointerEvents::BoxNone)
                .child(capsule)
        },
    )
}

fn action_bar_item_view(
    t: crate::theme::Theme,
    index: usize,
    item: GlassActionBarItem,
    bar_visible: Prop<bool>,
    bar_h: impl Fn() -> f32 + Copy + 'static,
    on_action: impl Fn(usize) + Copy + 'static,
) -> impl IntoElement {
    let pressed = signal(false);
    let content_alpha = animated_value(1.0);
    let item_disabled = item.disabled;
    let a11y_label = item
        .content_description
        .clone()
        .or_else(|| item.label.clone());
    let has_icon = item.icon.is_some();
    let has_label = item.label.as_ref().is_some_and(|l| !l.is_empty());

    // Cancel held press state immediately if bar becomes hidden or item is disabled.
    effect(move || {
        if (!bar_visible.get() || item_disabled) && pressed.get_untracked() {
            pressed.set(false);
            content_alpha.set(1.0);
        }
    });

    let font_size = move || t.length(TEXT_FOOTNOTE2);
    let fg = move || {
        if item_disabled {
            t.color(ON_SURFACE).opacity(0.38)
        } else {
            t.color(ON_SURFACE)
        }
    };

    let test_id_str = format!("glass-action-bar-item-{index}");
    base_button()
        .test_id(test_id_str.as_str())
        .flex_1()
        .min_w(px(0.0))
        .min_h(move || px((bar_h() - 6.0).max(40.0)))
        .relative()
        .disabled(move || item_disabled || !bar_visible.get())
        .role(Some(AccessibilityRole::Button))
        .accessibility_label(a11y_label)
        .on_press_down(move |_: &_| {
            if !item_disabled && bar_visible.get_untracked() {
                pressed.set(true);
                if reduce_motion() {
                    content_alpha.set(0.6);
                } else {
                    let _ = content_alpha.timing(0.6, 150.0, Easing::EaseOut);
                }
            }
        })
        .on_press_up(move |_: &_| {
            pressed.set(false);
            if reduce_motion() {
                content_alpha.set(1.0);
            } else {
                let _ = content_alpha.timing(1.0, 150.0, Easing::EaseOut);
            }
        })
        .on_press(move |_: &_| {
            if !item_disabled && bar_visible.get_untracked() {
                on_action(index);
            }
        })
        .items_center()
        .justify_center()
        .bg(AdaptiveColor::TRANSPARENT)
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(-5.0))
                .right(px(-5.0))
                .rounded(move || t.length(RADIUS_FULL))
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .bg(move || {
                    if pressed.get() {
                        t.color(GLASS_NAV_INDICATOR_PRESSED)
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                }),
        )
        .child(
            view()
                .pointer_events(PointerEvents::None)
                .flex_col()
                .items_center()
                .justify_center()
                .px(px(5.0))
                .py(px(6.0))
                .gap(px(1.0))
                .text_color(fg)
                .bind_opacity(&content_alpha)
                .child(has_icon.then(|| {
                    let icon_name = item.icon.clone().unwrap();
                    icon_view(t, move || icon_name.clone(), || px(25.0))
                }))
                .child(has_label.then(|| {
                    let lbl = item.label.clone().unwrap_or_default();
                    text(lbl)
                        .text_size(font_size)
                        .line_height(move || line_height(font_size()))
                        .font_weight(medium(t))
                        .text_color(fg)
                        .truncate()
                })),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_bar_max_width_matches_upstream() {
        assert_eq!(action_bar_max_width(0), 16.0);
        assert_eq!(action_bar_max_width(2), 180.0);
        assert_eq!(action_bar_max_width(3), 262.0);
        assert_eq!(action_bar_max_width(4), 344.0);
        assert_eq!(action_bar_max_width(6), 344.0);
    }
}
