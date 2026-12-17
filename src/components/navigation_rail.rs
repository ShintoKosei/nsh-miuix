//! `NavigationRail`, `NavigationRailItem`, `TopNavigationCapsule`, and unified
//! single-container morphing `GlassNavigationRail`: Miuix desktop/tablet sidebar
//! (docked Original or floating Glass card) + collapsed centered top frosted glass
//! capsule (`[ ◫  Home  Icon  Color  TextStyle  Settings ]`), aligned 1:1 with
//! `NavigationRail.kt`, `GlassNavigationRail.kt`, and `AppContent.kt`.

use std::sync::atomic::{AtomicU64, Ordering};

use nsh_base::button as base_button;
use nsh_core::{
    PanActivation, TransformKind,
    element::{AnimatedValue, Animation, ElementRef, LayoutTransition, Timing, animated_value},
    prelude::*,
};

use crate::{
    components::{
        badge::{BadgeVariant, badge},
        nav_transition::HorizontalLockGuard,
        scaffold::{PagerProgressContext, ScaffoldMorphContext, ScaffoldRailInsetContext},
    },
    foundation::{
        drag_pill::{DragSlot, GlassDragPill, glass_nav_indicator_fill},
        icon::{IconName, icon_view, provide_text_color},
        motion::{
            EASE_DECELERATE, EASE_NAV_CONTENT, EASE_STANDARD, FrameDriver, MotionTokens, Presence,
            SpringChannel, SpringSpec, TimingChannel,
        },
        press::PressController,
        typography::{line_height, medium},
    },
    theme::{
        semantic::{
            BORDER_WIDTH, DIVIDER_LINE, GLASS_EDGE_STROKE, GLASS_NAV_BAR_BACKGROUND,
            GLASS_NAV_INDICATOR_BACKGROUND, GLASS_NAV_INDICATOR_PRESSED, ON_SURFACE, PRIMARY,
            RADIUS_FULL, RADIUS_LG, RADIUS_XL, SURFACE, SURFACE_CONTAINER, SURFACE_CONTAINER_HIGH,
            TEXT_BODY1, TEXT_FOOTNOTE2,
        },
        theme,
    },
    tokens,
};

static NEXT_RAIL_ITEM_ID: AtomicU64 = AtomicU64::new(1);

tokens! {
    /// NavigationRail surface fill (`surface-container`).
    NAV_RAIL_BACKGROUND: Color = "nav-rail-background" => |t| t.color(SURFACE_CONTAINER),
    /// NavigationRail trailing hairline border (`divider-line`).
    NAV_RAIL_BORDER: Color = "nav-rail-border" => |t| t.color(DIVIDER_LINE),
    /// NavigationRailItem active pill fill (light `rgba(0,0,0,0.06)` / dark `rgba(255,255,255,0.12)`).
    NAV_RAIL_ACTIVE: Color = "nav-rail-active" => |t| t.color(ON_SURFACE).opacity(0.06),
    /// NavigationRailItem active foreground (`on-surface`: `#000000` light / `#F2F2F2` dark).
    NAV_RAIL_ACTIVE_FOREGROUND: Color = "nav-rail-active-foreground" => |t| t.color(ON_SURFACE),
    /// NavigationRailItem hover fill (`surface-container-high`).
    NAV_RAIL_HOVER: Color = "nav-rail-hover" => |t| t.color(SURFACE_CONTAINER_HIGH),
    /// NavigationRailItem inactive foreground (`on-surface`: pure `#000000` light / `#F2F2F2` dark).
    NAV_RAIL_INACTIVE_FOREGROUND: Color = "nav-rail-inactive-foreground" => |t| t.color(ON_SURFACE),
    /// NavigationRailItem corner radius (`16px`, exact `NavigationRailDefaults.ExpandedItemCornerRadius`).
    NAV_RAIL_ITEM_RADIUS: Length = "nav-rail-item-radius" => |t| t.length(RADIUS_LG),
}

#[derive(Clone, Copy)]
struct NavRailContext {
    collapsed: Memo<bool>,
    glass: Memo<bool>,
    horizontal: bool,
    expand_progress: AnimatedValue,
    active: Signal<Option<(u64, ElementRef)>>,
    indicator_pressed: Signal<bool>,
    item_counter: Stored<u32>,
}

/// The props of [`NavigationRail`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationRailProps {
    /// Expanded width of the rail in points (`250` default, matching `GlassNavigationRail.kt`).
    #[prop(default = 250.0)]
    pub width: Prop<f32>,
    /// Collapsed width of the rail in points (`80` default, kept for classic rail compatibility).
    #[prop(default = 80.0)]
    pub collapsed_width: Prop<f32>,
    /// Collapses the rail to icon-first compact mode (`false` by default).
    #[prop(default)]
    pub collapsed: Prop<bool>,
    /// Renders OS4 floating rounded glass card sidebar (`true` by default).
    #[prop(default = true)]
    pub glass: Prop<bool>,
    /// Optional header slot rendered above the navigation items (e.g. top-left `◫` button).
    pub header: Prop<Option<Slot>>,
    /// Optional footer slot pinned to the bottom of the rail.
    pub footer: Prop<Option<Slot>>,
    /// Navigation items (`NavigationRailItem` children).
    pub children: Prop<Children>,
}

/// Miuix floating rounded card side navigation rail for desktop and wide tablet layouts.
#[component]
pub fn NavigationRail(props: NavigationRailProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let collapsed = props.collapsed;
    let glass = props.glass;
    let collapsed_memo = computed(move || collapsed.get());
    let glass_memo = computed(move || glass.get());

    let rail_ref = element_ref();
    let expand_progress = animated_value(if collapsed.get_untracked() { 0.0 } else { 1.0 });
    let active = signal(None::<(u64, ElementRef)>);

    let first_collapse = stored(true);
    effect(move || {
        let is_collapsed = collapsed_memo.get();
        if first_collapse.get() {
            first_collapse.replace(false);
            return;
        }
        let target = if is_collapsed { 0.0 } else { 1.0 };
        untracked(|| {
            if reduce_motion() {
                expand_progress.set(target);
            } else {
                let s = MotionTokens::rail_expand();
                rail_ref.animate_layout(LayoutTransition::spring(s));
                let _ = expand_progress.spring(target, s);
            }
        });
    });

    let indicator_pressed = signal(false);

    provide_context(NavRailContext {
        collapsed: collapsed_memo,
        glass: glass_memo,
        horizontal: false,
        expand_progress,
        active,
        indicator_pressed,
        item_counter: stored(0_u32),
    });

    let is_glass_rail = move || glass_memo.get() && t.is_os4();
    let rail_width = move || {
        let base = if collapsed_memo.get() {
            props.collapsed_width.get().max(64.0)
        } else if is_glass_rail() {
            props.width.get().max(180.0)
        } else {
            240.0
        };
        let sa_l = if is_glass_rail() {
            0.0
        } else {
            safe_area().left.0
        };
        px(base + sa_l)
    };

    // Exact `GlassShadow.kt:33` (`GlassShadows.Float`): whisper-light `5%` alpha (`0x0D`),
    // `offset = (0, 0)`, `radius = 8dp` so the rail floats cleanly over `#F7F7F7` with zero dark smear.
    let rail_shadow = vec![BoxShadow {
        offset_x: px(0.0),
        offset_y: px(0.0),
        blur: px(8.0),
        spread: px(0.0),
        color: rgba(0x0000000d).into(),
        inset: false,
    }];

    // Wide horizontal light-gray rounded capsule (`GlassNavigationRail.kt:282-286`).
    let active_indicator_bg = move || {
        if indicator_pressed.get() {
            t.color(GLASS_NAV_INDICATOR_PRESSED)
        } else {
            t.color(GLASS_NAV_INDICATOR_BACKGROUND)
        }
    };

    let sliding_indicator = view()
        .absolute()
        .left(px(0.0))
        .right(px(0.0))
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .follow(move || active.get().map(|(_, el)| el))
        .follow_transition(move || {
            (!reduce_motion()).then_some(MotionTokens::nav_indicator_transition())
        })
        .style_when(move || active.get().is_none(), |s| s.hidden())
        .rounded(move || {
            if glass_memo.get() {
                t.length(RADIUS_FULL)
            } else {
                t.length(NAV_RAIL_ITEM_RADIUS)
            }
        })
        .bg(active_indicator_bg);

    let panel = view()
        .element_ref(&rail_ref)
        .w(rail_width)
        .h_full()
        .flex_shrink_0()
        .flex_col()
        .overflow_hidden()
        .bg(move || {
            if is_glass_rail() {
                crate::components::blur::ios_glass_tint(
                    t.color(SURFACE_CONTAINER).opacity(0.84),
                    0.35,
                )
            } else {
                // Exact `NavigationRail.kt:209`: docked Original rail sits on `surface`.
                t.color(SURFACE)
            }
        })
        .rounded(move || {
            if is_glass_rail() {
                t.length(RADIUS_XL)
            } else {
                px(0.0)
            }
        })
        .backdrop_material(nsh_core::BackdropMaterial::Thin)
        .style_when(is_glass_rail, move |s| {
            let s = if nsh_core::element::os() == nsh_core::platform::Os::Ios {
                s.backdrop_blur(px(30.0))
            } else {
                s.backdrop_blur(px(28.0)).backdrop_saturate(1.35)
            };
            s.border(px(1.0))
                .border_color(move || t.color(GLASS_EDGE_STROKE))
                .shadow(rail_shadow.clone())
        })
        .style_when(
            move || !is_glass_rail(),
            move |s| {
                s.border_r(move || t.length(BORDER_WIDTH))
                    .border_color(move || t.color(NAV_RAIL_BORDER))
            },
        )
        .pl(move || {
            let base = if collapsed_memo.get() { 8.0 } else { 12.0 };
            let sa_l = if is_glass_rail() {
                0.0
            } else {
                safe_area().left.0
            };
            px(base + sa_l)
        })
        .pr(move || {
            if collapsed_memo.get() {
                px(8.0)
            } else {
                px(12.0)
            }
        })
        .pt(move || {
            px(12.0
                + if is_glass_rail() {
                    0.0
                } else {
                    safe_area().top.0
                })
        })
        .pb(move || {
            px(12.0
                + if is_glass_rail() {
                    0.0
                } else {
                    safe_area().bottom.0
                })
        })
        .gap(px(8.0))
        .child(view().w_full().child(props.header.place(|s| s)))
        .child(
            view()
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .flex_col()
                .gap(px(4.0))
                .child(sliding_indicator)
                .child(props.children),
        )
        .child(view().w_full().child(props.footer.place(|s| s)));

    // Floating rounded margins apply ONLY to Glass rail (`GlassNavigationRail.kt`);
    // Original rail docks flush to window edge (`NavigationRail.kt:209-278`).
    view()
        .h_full()
        .flex_shrink_0()
        .pl(move || {
            if is_glass_rail() {
                px(12.0 + safe_area().left.0)
            } else {
                px(0.0)
            }
        })
        .pb(move || {
            if is_glass_rail() {
                px(12.0 + safe_area().bottom.0)
            } else {
                px(0.0)
            }
        })
        .pt(move || {
            if is_glass_rail() {
                px(4.0 + safe_area().top.0)
            } else {
                px(0.0)
            }
        })
        .pr(px(0.0))
        .child(panel)
}

/// The props of [`TopNavigationCapsule`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TopNavigationCapsuleProps {
    /// Leading button slot inside the capsule (typically the `◫` `SidebarExpand` button).
    pub leading: Prop<Option<Slot>>,
    /// Horizontal navigation destinations (`NavigationRailItem` children).
    pub children: Prop<Children>,
}

/// Centered top floating frosted glass capsule bar (`[ ◫  Home  Icon  Color  TextStyle  Settings ]`)
/// shown when the desktop sidebar is collapsed, aligned with `GlassNavigationRail.kt` collapsed mode.
#[component]
pub fn TopNavigationCapsule(
    props: TopNavigationCapsuleProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = theme();
    let collapsed_memo = computed(|| false);
    let glass_memo = computed(|| true);
    let expand_progress = animated_value(1.0);
    let active = signal(None::<(u64, ElementRef)>);
    let indicator_pressed = signal(false);
    let indicator_stretch_x = animated_value(1.0);
    let indicator_stretch_y = animated_value(1.0);

    let last_active_id = stored(None::<u64>);
    effect(move || {
        let cur = active.get().map(|(id, _)| id);
        let prev = last_active_id.get();
        last_active_id.replace(cur);
        if let (Some(a), Some(b)) = (prev, cur)
            && a != b
            && !reduce_motion()
        {
            untracked(|| {
                let lead = MotionTokens::glass_indicator_lead();
                let _ = Animation::sequence([
                    Animation::timing(
                        &indicator_stretch_x,
                        1.10,
                        Timing::new(75.0, EASE_DECELERATE),
                    ),
                    Animation::spring(&indicator_stretch_x, 1.0, lead),
                ])
                .start();
                let _ = Animation::sequence([
                    Animation::timing(
                        &indicator_stretch_y,
                        0.94,
                        Timing::new(75.0, EASE_DECELERATE),
                    ),
                    Animation::spring(&indicator_stretch_y, 1.0, lead),
                ])
                .start();
            });
        }
    });

    provide_context(NavRailContext {
        collapsed: collapsed_memo,
        glass: glass_memo,
        horizontal: true,
        expand_progress,
        active,
        indicator_pressed,
        item_counter: stored(0_u32),
    });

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

    let sliding_pill = view()
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .follow(move || active.get().map(|(_, el)| el))
        .follow_transition(move || {
            (!reduce_motion()).then_some(MotionTokens::nav_indicator_transition())
        })
        .style_when(move || active.get().is_none(), |s| s.hidden())
        .rounded(move || t.length(RADIUS_FULL))
        .bg(move || {
            if indicator_pressed.get() {
                t.color(GLASS_NAV_INDICATOR_PRESSED)
            } else {
                t.color(GLASS_NAV_INDICATOR_BACKGROUND)
            }
        })
        .bind_transform(TransformKind::ScaleX, &indicator_stretch_x)
        .bind_transform(TransformKind::ScaleY, &indicator_stretch_y);

    // Exact `GlassNavigationRail.kt` collapsed top capsule: 44dp height, uniform 3px concentric insets.
    view()
        .relative()
        .h(px(44.0))
        .px(px(3.0))
        .py(px(3.0))
        .flex_row()
        .items_center()
        .gap(px(3.0))
        .rounded(move || t.length(RADIUS_FULL))
        .overflow_hidden()
        .bg(move || {
            crate::components::blur::ios_glass_tint(t.color(GLASS_NAV_BAR_BACKGROUND), 0.35)
        })
        .backdrop_material(nsh_core::BackdropMaterial::Thin)
        .style_when(
            move || !t.is_dark(),
            move |s| {
                let s = if nsh_core::element::os() == nsh_core::platform::Os::Ios {
                    s.backdrop_blur(px(30.0))
                } else {
                    s.backdrop_blur(px(20.0))
                        .backdrop_saturate(1.80)
                        .backdrop_brightness(1.05)
                };
                s.shadow(capsule_shadow_light.clone())
            },
        )
        .style_when(
            move || t.is_dark(),
            move |s| {
                let s = if nsh_core::element::os() == nsh_core::platform::Os::Ios {
                    s.backdrop_blur(px(30.0))
                } else {
                    s.backdrop_blur(px(20.0))
                        .backdrop_saturate(1.60)
                        .backdrop_brightness(0.96)
                };
                s.shadow(capsule_shadow_dark.clone())
            },
        )
        .pointer_events(PointerEvents::Auto)
        .child(view().flex_shrink_0().child(props.leading.place(|s| s)))
        .child(
            view()
                .relative()
                .h(px(38.0))
                .flex_row()
                .items_center()
                .gap(px(0.0))
                .child(sliding_pill)
                .child(props.children),
        )
        .child(
            view()
                .absolute()
                .inset_0()
                .rounded(move || t.length(RADIUS_FULL))
                .border(px(0.8))
                .border_color(move || t.color(GLASS_EDGE_STROKE))
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true),
        )
}

/// The props of [`NavigationRailItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationRailItemProps {
    /// Display label for the navigation destination.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Optional built-in official Miuix symbol icon shown before/above the label.
    pub icon: Prop<Option<IconName>>,
    /// Marks this destination as active.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Disables activating this item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional trailing badge or counter slot.
    pub badge: Prop<Option<Slot>>,
}

/// Events emitted by [`NavigationRailItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavigationRailItemEvent {
    /// Emitted when the user activates this navigation item.
    Press,
}

/// Single destination row inside [`NavigationRail`] or pill tab inside [`TopNavigationCapsule`].
#[component]
pub fn NavigationRailItem(
    props: NavigationRailItemProps,
    cx: Scope<NavigationRailItemEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let ctx = use_context::<NavRailContext>();
    let selected = props.selected;
    let disabled = props.disabled;
    let label = props.label;
    let icon = props.icon;
    let target = element_ref();
    let id = NEXT_RAIL_ITEM_ID.fetch_add(1, Ordering::Relaxed);
    // Exact `MiuixIndication.kt`: zero press-shrink bounce on sidebar / top-capsule items.
    let press_ctrl = PressController::indication();
    let morph_ctx = use_context::<ScaffoldMorphContext>();
    let item_idx = ctx
        .map(|c| {
            let idx = c.item_counter.get();
            c.item_counter.replace(idx + 1);
            idx
        })
        .unwrap_or(0);
    let is_horizontal = ctx.is_some_and(|c| c.horizontal);
    let morph_dx = animated_value(0.0);
    let morph_dy = animated_value(0.0);
    if morph_ctx.is_some_and(|m| m.morphing_nav.get_untracked()) && !reduce_motion() {
        let spring = MotionTokens::rail_row_stagger(item_idx, !is_horizontal);
        let idx_f = item_idx.min(6) as f32;
        if is_horizontal {
            morph_dx.set(-22.0 - idx_f * 7.0);
            morph_dy.set(8.0);
        } else {
            morph_dx.set(22.0 + idx_f * 6.0);
            morph_dy.set(-10.0 - idx_f * 5.0);
        }
        let _ = morph_dx.spring(0.0, spring);
        let _ = morph_dy.spring(0.0, spring);
    }

    // Register this item with the persistent `.follow()` sliding indicator.
    effect(move || {
        let is_sel = selected.get();
        if let Some(c) = ctx
            && is_sel
        {
            untracked(|| c.active.set(Some((id, target))));
        }
    });
    cleanup(move || {
        if let Some(c) = ctx
            && c.active.get_untracked().is_some_and(|(cur, _)| cur == id)
        {
            c.active.set(None);
        }
    });

    let is_collapsed = move || ctx.map(|c| c.collapsed.get()).unwrap_or(false);
    let is_glass = move || ctx.map(|c| c.glass.get()).unwrap_or(true);

    // Exact `GlassNavigationRail.kt:165-169, 282-284`: Monet tints selected item with `primary`;
    // non-Monet uses pure `onSurface` (`#000000` light / `#F2F2F2` dark).
    let fg = move || {
        if selected.get() && t.is_monet() {
            t.color(PRIMARY)
        } else {
            t.color(ON_SURFACE)
        }
    };

    if is_horizontal {
        return press_ctrl
            .bind(
                base_button()
                    .element_ref(&target)
                    .disabled(disabled)
                    .selected(selected)
                    .accessibility_label(move || Some(label.get()))
                    .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
                    .on_mouse_enter(move |_: &MouseEvent| {
                        press_ctrl.hover_enter(!disabled.get_untracked());
                    })
                    .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
                    .on_press_down(move |_: &_| {
                        let enabled = !disabled.get_untracked();
                        press_ctrl.down(enabled);
                        if enabled
                            && selected.get_untracked()
                            && let Some(c) = ctx
                        {
                            c.indicator_pressed.set(true);
                        }
                    })
                    .on_press_up(move |_: &_| {
                        press_ctrl.up();
                        if let Some(c) = ctx {
                            c.indicator_pressed.set(false);
                        }
                    })
                    .on_press(move |_: &_| cx.emit(NavigationRailItemEvent::Press))
                    .bind_translate_x(&morph_dx)
                    .bind_translate_y(&morph_dy)
                    .relative()
                    .h(px(36.0))
                    .px(px(14.0))
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .gap(px(6.0))
                    .rounded(move || t.length(RADIUS_FULL))
                    .overflow_hidden()
                    .bg(AdaptiveColor::TRANSPARENT)
                    .text_color(fg)
                    .child(press_ctrl.indication_overlay())
                    .child(
                        text(move || label.get())
                            .text_size(move || t.length(TEXT_BODY1))
                            .line_height(move || line_height(t.length(TEXT_BODY1)))
                            .font_weight(FontWeight::NORMAL)
                            .style_when(move || selected.get(), move |s| s.font_weight(medium(t)))
                            .text_color(fg)
                            .truncate(),
                    )
                    .child(props.badge.place(|s| s)),
            )
            .into_element();
    }

    let expanded_label_opacity =
        ctx.map(|c| c.expand_progress.interpolate(&[0.25, 1.0], &[0.0, 1.0]));
    let collapsed_label_opacity =
        ctx.map(|c| c.expand_progress.interpolate(&[0.0, 0.45], &[1.0, 0.0]));

    let icon_node = view()
        .relative()
        .w(px(28.0))
        .h(px(28.0))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .text_color(fg)
        .child(dynamic(move || {
            let sz = 28.0_f32;
            icon.get()
                .map(|name| icon_view(t, move || name.clone(), move || px(sz)))
        }))
        // Exact `NavigationRail.kt`: badge overlays the leading icon top-right corner
        // in BOTH expanded and collapsed rail states (never far-right of the row).
        .child(
            view()
                .test_id("rail-item-badge")
                .absolute()
                .top(px(-2.0))
                .right(px(-6.0))
                .pointer_events(PointerEvents::None)
                .child(props.badge.place(|s| s)),
        );

    let mut expanded_label = view()
        .flex_1()
        .min_w(px(0.0))
        .overflow_hidden()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .style_when(is_collapsed, |s| s.hidden())
        .child(
            // Exact `GlassNavigationRail.kt:286` (`body1`, Normal/400) vs `NavigationRail.kt:343` (Medium/500).
            text(move || label.get())
                .flex_1()
                .min_w(px(0.0))
                .text_size(move || t.length(TEXT_BODY1))
                .line_height(move || line_height(t.length(TEXT_BODY1)))
                .font_weight(FontWeight::NORMAL)
                .style_when(move || !is_glass(), move |s| s.font_weight(medium(t)))
                .text_color(fg)
                .truncate(),
        );
    if let Some(ref alpha) = expanded_label_opacity {
        expanded_label = expanded_label.bind_opacity(alpha);
    }

    let mut collapsed_label = view()
        .w_full()
        .items_center()
        .overflow_hidden()
        .style_when(move || !is_collapsed(), |s| s.hidden())
        .child(
            text(move || label.get())
                .text_size(move || t.length(TEXT_FOOTNOTE2))
                .line_height(move || line_height(t.length(TEXT_FOOTNOTE2)))
                .font_weight(FontWeight::NORMAL)
                .style_when(move || selected.get(), move |s| s.font_weight(medium(t)))
                .text_color(fg)
                .truncate(),
        );
    if let Some(ref alpha) = collapsed_label_opacity {
        collapsed_label = collapsed_label.bind_opacity(alpha);
    }

    press_ctrl
        .bind(
            base_button()
                .element_ref(&target)
                .disabled(disabled)
                .selected(selected)
                .accessibility_label(move || Some(label.get()))
                .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
                .on_mouse_enter(move |_: &MouseEvent| {
                    press_ctrl.hover_enter(!disabled.get_untracked());
                })
                .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
                .on_press_down(move |_: &_| {
                    let enabled = !disabled.get_untracked();
                    press_ctrl.down(enabled);
                    // Exact `NavigationRailInteraction.kt:157`: expanded vertical rail does NOT
                    // scale the indicator down on press; only updates pressed indicator tint.
                    if enabled
                        && selected.get_untracked()
                        && let Some(c) = ctx
                    {
                        c.indicator_pressed.set(true);
                    }
                })
                .on_press_up(move |_: &_| {
                    press_ctrl.up();
                    if let Some(c) = ctx {
                        c.indicator_pressed.set(false);
                    }
                })
                .on_press(move |_: &_| cx.emit(NavigationRailItemEvent::Press))
                .bind_translate_x(&morph_dx)
                .bind_translate_y(&morph_dy)
                .relative()
                .overflow_hidden()
                .w_full()
                .h(move || if is_collapsed() { px(56.0) } else { px(42.0) })
                .px(move || if is_collapsed() { px(4.0) } else { px(14.0) })
                .flex_row()
                .style_when(is_collapsed, |s| s.flex_col().gap(px(3.0)))
                .style_when(move || !is_collapsed(), |s| s.gap(px(14.0)))
                .items_center()
                .justify_center()
                .rounded(move || {
                    if is_glass() {
                        t.length(RADIUS_FULL)
                    } else {
                        t.length(NAV_RAIL_ITEM_RADIUS)
                    }
                })
                .bg(AdaptiveColor::TRANSPARENT)
                .text_color(fg)
                .child(press_ctrl.indication_overlay())
                .child(icon_node)
                .child(expanded_label)
                .child(collapsed_label),
        )
        .into_element()
}

// ── Unified Single-Container Cross-Space Morphing `GlassNavigationRail` ──────
//
// Exact 1:1 port of `.reference/miuix/miuix-glass/.../GlassNavigationRail.kt`:
// - ONE persistent floating frosted glass container (`backdrop_blur(28px)`, ZERO animated
//   content blur during morph!) that continuously transforms its `(x, y, w, h, cornerRadius)`
//   between expanded left sidebar `(12, 4, 250, vh - 16, r=20)` and collapsed centered top
//   capsule `(centered_x, 4, collapsed_w, 44, r=22)`.
// - All 5 primary destinations + hairline divider + secondary destinations (`Preferences`,
//   `Glass`) + ONE persistent active indicator pill + integrated `◫` toggle button live inside
//   that SAME container and fly on exact staggered springs (`d = 0.97`, `f = base/(1+0.03i)`).

const MAX_RAIL_ROWS: usize = 12;

/// Single destination item for unified morphing [`GlassNavigationRail`].
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct GlassNavItem {
    /// Unique destination identifier (e.g. `"home"`, `"icon"`, `"preferences"`).
    pub id: SharedString,
    /// Display label (stays 100% opaque throughout the sidebar <-> capsule morph).
    pub label: SharedString,
    /// Optional official Miuix symbol icon rendered in expanded sidebar mode.
    pub icon: Option<IconName>,
    /// Optional badge counter text (e.g. `"8"`).
    pub badge_text: Option<SharedString>,
    /// Optional compact badge dot.
    #[prop(default)]
    pub badge_dot: bool,
}

/// The props of [`GlassNavigationRail`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GlassNavigationRailProps {
    /// `true` = expanded left floating sidebar; `false` = collapsed centered top glass capsule.
    #[prop(default = true)]
    pub expanded: Prop<bool>,
    /// Controls overall visibility (`false` on narrow mobile where bottom bar is shown).
    #[prop(default = true)]
    pub visible: Prop<bool>,
    /// Currently active destination `id` matching one item in `items` or `secondary_items`.
    #[prop(default)]
    pub active: Prop<SharedString>,
    /// Primary navigation destinations (`Home`, `Icon`, `Color`, `TextStyle`, `Settings`).
    #[prop(default)]
    pub items: Prop<Vec<GlassNavItem>>,
    /// Secondary destinations rendered below a hairline divider in expanded mode (`Preferences`, `Glass`).
    #[prop(default)]
    pub secondary_items: Prop<Vec<GlassNavItem>>,
    /// Displays destination badges when `true`.
    #[prop(default)]
    pub show_badges: Prop<bool>,
    /// Expanded sidebar width in points (`250.0` default, exact `GlassNavigationRail.kt`).
    #[prop(default = 250.0)]
    pub expanded_width: Prop<f32>,
}

/// Events emitted by [`GlassNavigationRail`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GlassNavigationRailEvent {
    /// Emitted when the user taps a primary or secondary destination.
    #[args(id)]
    Select(SharedString),
    /// Emitted when the user taps the integrated `TopNavigation` <-> `SidebarExpand` toggle button.
    #[args(expanded)]
    ExpandedChange(bool),
}

#[derive(Clone, Copy)]
struct GlassRailAnimState {
    morph_p: TimingChannel,
    x_timing: TimingChannel,
    x_spring: SpringChannel,
    x_uses_spring: bool,
    h_p: SpringChannel,
    icon_alpha: TimingChannel,
    toggle_p: SpringChannel,
    row_p: [SpringChannel; MAX_RAIL_ROWS],
    // Persistent active indicator pill rect + in-place expanded fade channel (`GlassMotion.navContent`)
    ind_x: SpringChannel,
    ind_y: SpringChannel,
    ind_w: SpringChannel,
    ind_h: SpringChannel,
    ind_fade: TimingChannel,
    ind_initialized: bool,
}

impl GlassRailAnimState {
    fn new(expanded: bool) -> Self {
        let v = if expanded { 1.0 } else { 0.0 };
        Self {
            morph_p: TimingChannel::settled(v),
            x_timing: TimingChannel::settled(v),
            x_spring: SpringChannel::settled(v).with_threshold(0.001),
            x_uses_spring: false,
            h_p: SpringChannel::settled(v).with_threshold(0.001),
            icon_alpha: TimingChannel::settled(v),
            toggle_p: SpringChannel::settled(v).with_threshold(0.002),
            row_p: [SpringChannel::settled(v).with_threshold(0.001); MAX_RAIL_ROWS],
            ind_x: SpringChannel::settled(12.0).with_threshold(0.2),
            ind_y: SpringChannel::settled(64.0).with_threshold(0.2),
            ind_w: SpringChannel::settled(226.0).with_threshold(0.2),
            ind_h: SpringChannel::settled(42.0).with_threshold(0.2),
            ind_fade: TimingChannel::settled(1.0),
            ind_initialized: false,
        }
    }

    fn x_value(&self) -> f32 {
        if self.x_uses_spring {
            self.x_spring.value
        } else {
            self.x_timing.value
        }
    }
}

#[inline]
fn rail_lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Shared vertical ease curve used across primary rows, hairline divider, and secondary rows
/// so every element drops synchronously without bottom-edge clipping or divider cut-through.
#[inline]
fn rail_y_curve(f: f32) -> f32 {
    let fc = f.clamp(0.0, 1.0);
    1.0 - (1.0 - fc).powf(1.6)
}

/// Computes a primary row's `(x, y, w, h, f_w)` during the capsule <-> sidebar morph.
///
/// Uses curved separation so:
/// - `i == 0` (`Home`) clears the leading toggle button (`[6..50, 4..50]`) unconditionally
///   (`x >= 52.6` while `fc <= 0.60`, `y >= 50.0` while `fc >= 0.60`),
/// - row widths expand on `fc^4` after vertical separation so the active pill never sweeps
///   across the neighboring `"Icon"` label, while every row stays inside `panel_w` & `panel_h`.
#[inline]
fn rail_row_rect(sx: f32, sw: f32, i: usize, exp_w: f32, f: f32) -> (f32, f32, f32, f32, f32) {
    let fc = f.clamp(0.0, 1.0);
    let fc2 = fc * fc;
    let f_w = fc2 * fc2;
    let f_x = if i == 0 {
        let late = ((fc - 0.60) / 0.40).clamp(0.0, 1.0);
        late * late
    } else {
        fc * (0.45 + 0.55 * fc)
    };
    let f_y = rail_y_curve(fc);
    let x = rail_lerp(sx, 12.0, f_x);
    let y = rail_lerp(3.0, 64.0 + 46.0 * (i as f32), f_y);
    let w = rail_lerp(sw, exp_w - 24.0, f_w).max(32.0);
    let h = 38.0 + 4.0 * fc;
    (x, y, w, h, f_w)
}

/// Computes collapsed top-capsule width and each primary item's `(slot_x, slot_w)`
/// obeying upstream `GlassNavigationRail.kt` proportional scaling with generous label clearance.
fn compute_collapsed_slots(
    items: &[GlassNavItem],
    show_badges: bool,
    vw: f32,
    scale: f32,
) -> (f32, Vec<(f32, f32)>) {
    // Exact `GlassNavigationRail.kt:1287-1292`: `RailCollapsedToggleBoxStart = 6dp`,
    // `RailToggleBoxSize = 44dp` -> first item starts at `50px` (`6 + 44`), trailing `3dp`.
    let lead_pad = 50.0_f32;
    let trail_pad = 3.0_f32;
    let s = scale.clamp(0.75, 1.3);
    let mut raw: Vec<f32> = items
        .iter()
        .map(|it| {
            // Distinguish half-width ASCII (`~8.6px`) from full-width CJK / non-ASCII (`~16.2px`)
            // so Chinese top-capsule tabs (`首页 / 图标 / 颜色 / 字体样式 / 设置`) never clip.
            let text_w: f32 = it
                .label
                .chars()
                .map(|ch| if ch.len_utf8() > 1 { 16.2_f32 } else { 8.6_f32 })
                .sum();
            let base = (text_w + 28.0).clamp(58.0, 148.0) * s;
            let badge_extra = if show_badges && it.badge_text.is_some() {
                20.0 * s
            } else if show_badges && it.badge_dot {
                12.0 * s
            } else {
                0.0
            };
            base + badge_extra
        })
        .collect();
    if raw.is_empty() {
        return (192.0, Vec::new());
    }
    let sum: f32 = raw.iter().sum();
    let natural_w = lead_pad + sum + trail_pad;
    let max_cap_w = (vw - 48.0).max(320.0);
    let target_w = natural_w.min(max_cap_w).max(192.0);
    let avail_slots = (target_w - lead_pad - trail_pad).max(60.0);
    if sum > 0.0 {
        let ratio = avail_slots / sum;
        for w in &mut raw {
            *w *= ratio;
        }
    }
    let mut slots = Vec::with_capacity(raw.len());
    let mut cursor = lead_pad;
    for w in raw {
        slots.push((cursor, w));
        cursor += w;
    }
    (target_w, slots)
}

/// Unified single-container cross-space morphing OS4 glass navigation rail (`GlassNavigationRail.kt`).
#[component]
pub fn GlassNavigationRail(
    props: GlassNavigationRailProps,
    cx: Scope<GlassNavigationRailEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let inset_ctx = use_context::<ScaffoldRailInsetContext>();
    let expanded_prop = props.expanded;
    let visible_prop = props.visible;
    let active_prop = props.active;
    let items_prop = props.items;
    let secondary_prop = props.secondary_items;
    let show_badges_prop = props.show_badges;
    let expanded_width_prop = props.expanded_width;

    let init_exp = expanded_prop.get_untracked();
    let init_vis = visible_prop.get_untracked();
    let vis_presence = Presence::with_springs(
        move || visible_prop.get(),
        MotionTokens::nav_bar_show_hide(),
        MotionTokens::nav_bar_show_hide(),
    );
    let vis_scale = vis_presence.progress.interpolate(&[0.0, 1.0], &[0.84, 1.0]);
    let vis_alpha = vis_presence.progress.interpolate(&[0.0, 1.0], &[0.0, 1.0]);

    let anim = stored(GlassRailAnimState::new(init_exp));
    let driver = FrameDriver::new();

    // Per-frame reactive geometry signals (updated ONLY during active morph / tab switch / resize)
    let panel_x = signal(12.0_f32);
    let panel_w = signal(expanded_width_prop.get_untracked().max(200.0));
    let panel_h = signal((window().height.0.max(360.0) - 16.0).max(160.0));
    let panel_r = signal(if init_exp { 20.0_f32 } else { 22.0_f32 });
    let morph_sig = signal(if init_exp { 1.0_f32 } else { 0.0_f32 });
    let icon_alpha_sig = signal(if init_exp { 1.0_f32 } else { 0.0_f32 });
    let toggle_sig = signal(if init_exp { 1.0_f32 } else { 0.0_f32 });
    let row_sigs: [Signal<f32>; MAX_RAIL_ROWS] =
        std::array::from_fn(|_| signal(if init_exp { 1.0_f32 } else { 0.0_f32 }));

    let ind_x = signal(12.0_f32);
    let ind_y = signal(64.0_f32);
    let ind_w = signal(226.0_f32);
    let ind_h = signal(42.0_f32);
    let ind_alpha = signal(1.0_f32);
    let indicator_pressed = signal(false);
    // Explicit collapsed-slot geometry signal: updated ONLY when collapsed, morphing, or items/badges
    // change — never recomputed on horizontal window resize while stationary-expanded (`>= 1200px`).
    let slot_layout: Signal<(f32, Vec<(f32, f32)>)> = signal(compute_collapsed_slots(
        &items_prop.get_untracked(),
        show_badges_prop.get_untracked(),
        window().width.0.max(360.0),
        untracked(|| t.scale_factor()),
    ));
    let sync_slot_layout = move |col_w: f32, slots: &[(f32, f32)]| {
        let changed = slot_layout.with_untracked(|(prev_w, prev_slots)| {
            (*prev_w - col_w).abs() > 0.25
                || prev_slots.len() != slots.len()
                || prev_slots
                    .iter()
                    .zip(slots.iter())
                    .any(|((ax, aw), (bx, bw))| (ax - bx).abs() > 0.25 || (aw - bw).abs() > 0.25)
        });
        if changed {
            slot_layout.set((col_w, slots.to_vec()));
        }
    };
    // Unified dual-edge horizontal liquid drag-scrub for collapsed top-capsule state (`!expanded`).
    let cap_drag = GlassDragPill::new(38.0);
    let hlock = HorizontalLockGuard::new();
    if let Some(pager) = use_context::<PagerProgressContext>() {
        // Direct `TabDeck` content swipe drives the top capsule in real time; tap/capsule-driven
        // tab switches keep `GlassDragPill`'s native dual-edge liquid spring uninterrupted.
        effect(move || {
            let pos = pager.progress.get();
            if expanded_prop.get_untracked()
                || morph_sig.get_untracked() >= 0.02
                || cap_drag.dragging.get_untracked()
            {
                return;
            }
            if let Some(p) = pos {
                untracked(|| cap_drag.set_fractional_index(p));
            }
        });
        let last_cancel = stored(0u64);
        effect(move || {
            let tick = pager.cancelled_tick.get();
            if tick == 0 || tick == last_cancel.replace(tick) {
                return;
            }
            if expanded_prop.get_untracked()
                || morph_sig.get_untracked() >= 0.02
                || cap_drag.dragging.get_untracked()
            {
                return;
            }
            untracked(|| cap_drag.resync_settled());
        });
    }

    let sync_cap_slots = move |vw: f32, force_snap: bool| {
        let prim = items_prop.get_untracked();
        let badges = show_badges_prop.get_untracked();
        let active_id = active_prop.get_untracked();
        let sa = untracked(safe_area);
        let avail_vw = (vw - sa.left.0 - sa.right.0).max(360.0);
        let (col_w, slots) =
            compute_collapsed_slots(&prim, badges, avail_vw, untracked(|| t.scale_factor()));
        sync_slot_layout(col_w, &slots);
        let col_x = (sa.left.0 + (avail_vw - col_w) * 0.5).max(12.0 + sa.left.0);
        cap_drag.set_track_page_x(col_x);
        let drag_slots: Vec<DragSlot> = slots
            .iter()
            .enumerate()
            .map(|(i, &(sx, sw))| DragSlot {
                id: (i as u64) + 1,
                x: sx,
                w: sw,
                disabled: false,
            })
            .collect();
        let settled = prim
            .iter()
            .position(|it| it.id == active_id)
            .map(|i| (i as u64) + 1);
        cap_drag.update_slot_geometry(drag_slots, settled, force_snap);
    };

    // Sync `Scaffold` right-pane clearance (`overlay_start = (exp_w + 12 + safe_left) * morph_p`),
    // collapsed top-capsule obstruction X (`LocalTopAppBarCenterObstructionStart`), and `search_top`.
    let update_scaffold_inset =
        move |mp: f32, vis: bool, exp_w: f32, expanded_now: bool, col_x: f32| {
            if let Some(ctx) = inset_ctx {
                let mp_c = mp.clamp(0.0, 1.0);
                let sa_l = untracked(|| safe_area().left.0);
                let clearance = if vis {
                    (exp_w + 12.0 + sa_l) * mp_c
                } else {
                    0.0
                };
                match ctx.live_overlay_start.get_untracked() {
                    Some(cur) if (cur - clearance).abs() <= 0.25 => {}
                    _ => ctx.live_overlay_start.set(Some(clearance)),
                }
                let obs = (vis && !expanded_now).then_some(col_x);
                if ctx.collapsed_capsule_start.get_untracked() != obs {
                    ctx.collapsed_capsule_start.set(obs);
                }
                let stop = if vis { 52.0 * (1.0 - mp_c) } else { 0.0 };
                if (ctx.search_top.get_untracked() - stop).abs() > 0.25 {
                    ctx.search_top.set(stop);
                }
            }
        };
    cleanup(move || {
        if let Some(ctx) = inset_ctx {
            let _ = ctx.live_overlay_start.try_set(None);
            let _ = ctx.collapsed_capsule_start.try_set(None);
            let _ = ctx.search_top.try_set(0.0);
        }
    });

    // Helper: compute active item's exact rect & alpha given current `row_p` and slot table
    let compute_active_rect = move |active_id: &str,
                                    prim: &[GlassNavItem],
                                    sec: &[GlassNavItem],
                                    slots: &[(f32, f32)],
                                    exp_w: f32,
                                    a: &GlassRailAnimState|
          -> Option<(f32, f32, f32, f32, f32)> {
        if let Some(i) = prim.iter().position(|it| it.id.as_str() == active_id) {
            let f = a.row_p[i.min(MAX_RAIL_ROWS - 1)].value;
            let (sx, sw) = slots.get(i).copied().unwrap_or((56.0, 64.0));
            let (x, y, w, h, _) = rail_row_rect(sx, sw, i, exp_w, f);
            return Some((x, y, w, h, 1.0));
        }
        if let Some(j) = sec.iter().position(|it| it.id.as_str() == active_id) {
            let pos = (prim.len() + 1 + j).min(MAX_RAIL_ROWS - 1);
            let f = a.row_p[pos].value;
            let x = 12.0;
            let y = rail_lerp(
                3.0,
                64.0 + 46.0 * (prim.len() as f32) + 16.0 + 46.0 * (j as f32),
                rail_y_curve(f),
            );
            let w = (exp_w - 24.0).max(32.0);
            let h = 38.0 + 4.0 * f.clamp(0.0, 1.0);
            let alpha = ((f - 0.50) / 0.50).clamp(0.0, 1.0);
            return Some((x, y, w, h, alpha));
        }
        None
    };

    let apply_snapshot = move |vw: f32, vh: f32, snap_indicator: bool| {
        #[inline]
        fn set_if_dirty(sig: Signal<f32>, next: f32) {
            if (sig.get_untracked() - next).abs() > 1e-3 {
                sig.set(next);
            }
        }

        let prim = items_prop.get_untracked();
        let sec = secondary_prop.get_untracked();
        let badges = show_badges_prop.get_untracked();
        let sa = untracked(safe_area);
        let exp_x = 12.0 + sa.left.0;
        let exp_w = expanded_width_prop.get_untracked().max(200.0);
        let exp_h = (vh - 16.0 - sa.top.0 - sa.bottom.0).max(160.0);
        let vis = visible_prop.get_untracked();
        let active_id = active_prop.get_untracked();
        let exp_now = expanded_prop.get_untracked();

        // Fast path while stationary-expanded (`>= 1200px` resize): panel sits at fixed `x=exp_x, w=exp_w`
        // and all row `f=1.0` geometry ignores collapsed slots -> skip `compute_collapsed_slots` & 40 row closures!
        let stationary_expanded = snap_indicator
            && exp_now
            && anim.with(|a| {
                !a.morph_p.active
                    && !a.h_p.active
                    && !a.x_spring.active
                    && !a.x_timing.active
                    && !a.ind_fade.active
                    && !a.row_p.iter().any(|r| r.active)
                    && a.morph_p.value >= 0.999
                    && a.h_p.value >= 0.999
                    && a.x_value() >= 0.999
                    && a.row_p.iter().all(|r| r.value >= 0.999)
            });
        if stationary_expanded {
            let ind = anim.with(|a| {
                let target_ind =
                    compute_active_rect(active_id.as_str(), &prim, &sec, &[], exp_w, a);
                if let Some((tx, ty, tw, th, ta)) = target_ind {
                    a.ind_x.snap(tx);
                    a.ind_y.snap(ty);
                    a.ind_w.snap(tw);
                    a.ind_h.snap(th);
                    a.ind_initialized = true;
                    (tx, ty, tw, th, ta * a.ind_fade.value.clamp(0.0, 1.0))
                } else {
                    (
                        a.ind_x.value,
                        a.ind_y.value,
                        a.ind_w.value,
                        a.ind_h.value,
                        0.0,
                    )
                }
            });
            set_if_dirty(panel_x, exp_x);
            set_if_dirty(panel_w, exp_w);
            set_if_dirty(panel_h, exp_h);
            set_if_dirty(panel_r, 20.0);
            set_if_dirty(morph_sig, 1.0);
            set_if_dirty(icon_alpha_sig, 1.0);
            set_if_dirty(toggle_sig, 1.0);
            set_if_dirty(ind_x, ind.0);
            set_if_dirty(ind_y, ind.1);
            set_if_dirty(ind_w, ind.2);
            set_if_dirty(ind_h, ind.3);
            set_if_dirty(ind_alpha, ind.4);
            update_scaffold_inset(1.0, vis, exp_w, true, exp_x);
            return;
        }

        let avail_vw = (vw - sa.left.0 - sa.right.0).max(360.0);
        let (col_w, slots) =
            compute_collapsed_slots(&prim, badges, avail_vw, untracked(|| t.scale_factor()));
        sync_slot_layout(col_w, &slots);
        let col_x = (sa.left.0 + (avail_vw - col_w) * 0.5).max(exp_x);

        let (px_val, pw_val, ph_val, pr_val, mp_val, ia_val, tp_val, rows, ind_rect) =
            anim.with(|a| {
                let mp = a.morph_p.value.clamp(0.0, 1.0);
                let xp = a.x_value();
                let hp = a.h_p.value.clamp(0.0, 1.08);
                let x = rail_lerp(col_x, exp_x, xp);
                let w = rail_lerp(col_w, exp_w, mp).max(44.0);
                let h = rail_lerp(44.0, exp_h, hp).max(44.0);
                let r = rail_lerp(22.0, 20.0, mp);
                let rows = std::array::from_fn::<f32, MAX_RAIL_ROWS, _>(|i| a.row_p[i].value);

                let morphing = a.morph_p.active
                    || a.h_p.active
                    || a.x_spring.active
                    || a.x_timing.active
                    || a.row_p.iter().any(|r| r.active);

                let target_ind =
                    compute_active_rect(active_id.as_str(), &prim, &sec, &slots, exp_w, a);
                let fade = a.ind_fade.value.clamp(0.0, 1.0);
                let ind = if let Some((tx, ty, tw, th, ta)) = target_ind {
                    if snap_indicator || morphing || !a.ind_initialized {
                        a.ind_x.snap(tx);
                        a.ind_y.snap(ty);
                        a.ind_w.snap(tw);
                        a.ind_h.snap(th);
                        a.ind_initialized = true;
                        (tx, ty, tw, th, ta * fade)
                    } else {
                        (
                            a.ind_x.value,
                            a.ind_y.value,
                            a.ind_w.value,
                            a.ind_h.value,
                            ta * fade,
                        )
                    }
                } else {
                    (
                        a.ind_x.value,
                        a.ind_y.value,
                        a.ind_w.value,
                        a.ind_h.value,
                        0.0,
                    )
                };

                (
                    x,
                    w,
                    h,
                    r,
                    mp,
                    a.icon_alpha.value.clamp(0.0, 1.0),
                    a.toggle_p.value.clamp(0.0, 1.0),
                    rows,
                    ind,
                )
            });

        set_if_dirty(panel_x, px_val);
        set_if_dirty(panel_w, pw_val);
        set_if_dirty(panel_h, ph_val);
        set_if_dirty(panel_r, pr_val);
        set_if_dirty(morph_sig, mp_val);
        set_if_dirty(icon_alpha_sig, ia_val);
        set_if_dirty(toggle_sig, tp_val);
        for i in 0..MAX_RAIL_ROWS {
            set_if_dirty(row_sigs[i], rows[i]);
        }
        set_if_dirty(ind_x, ind_rect.0);
        set_if_dirty(ind_y, ind_rect.1);
        set_if_dirty(ind_w, ind_rect.2);
        set_if_dirty(ind_h, ind_rect.3);
        set_if_dirty(ind_alpha, ind_rect.4);
        update_scaffold_inset(mp_val, vis, exp_w, exp_now, col_x);
    };

    let run_driver = move || {
        driver.start(move |dt| {
            let win = window();
            let vw = win.width.0.max(360.0);
            let vh = win.height.0.max(360.0);
            let keep_going = anim.with(|a| {
                let mut moving = false;
                moving |= a.morph_p.step(dt);
                if a.x_uses_spring {
                    moving |= a.x_spring.step(dt);
                    a.x_timing.snap(a.x_spring.value);
                } else {
                    moving |= a.x_timing.step(dt);
                    a.x_spring.snap(a.x_timing.value);
                }
                moving |= a.h_p.step(dt);
                moving |= a.icon_alpha.step(dt);
                moving |= a.toggle_p.step(dt);
                for ch in &mut a.row_p {
                    moving |= ch.step(dt);
                }
                moving |= a.ind_x.step(dt);
                moving |= a.ind_y.step(dt);
                moving |= a.ind_w.step(dt);
                moving |= a.ind_h.step(dt);
                moving |= a.ind_fade.step(dt);
                moving
            });
            apply_snapshot(vw, vh, false);
            if !keep_going
                && !expanded_prop.get_untracked()
                && morph_sig.get_untracked() < 0.02
                && !cap_drag.dragging.get_untracked()
            {
                sync_cap_slots(vw, true);
            }
            keep_going
        });
    };

    // Initial synchronous geometry snapshot (one-shot untracked effect so parent Scaffold
    // context signals don't trigger `nsh-core 0.10` component-body write diagnostics).
    effect(move || {
        untracked(|| {
            let win = window();
            let vw = win.width.0.max(360.0);
            let vh = win.height.0.max(360.0);
            apply_snapshot(vw, vh, true);
            if !init_exp {
                sync_cap_slots(vw, true);
            }
        });
    });

    // Drive unified cross-space morph on `expanded` changes (exact `GlassNavigationRail.kt` specs!)
    let exp_memo = computed(move || expanded_prop.get());
    let first_exp = stored(true);
    effect(move || {
        let is_exp = exp_memo.get();
        if first_exp.get() {
            first_exp.replace(false);
            return;
        }
        let target = if is_exp { 1.0_f32 } else { 0.0_f32 };
        let win = window();
        let vw = win.width.0.max(360.0);
        let vh = win.height.0.max(360.0);
        untracked(|| {
            if reduce_motion() {
                driver.stop();
                anim.with(|a| {
                    a.morph_p.snap(target);
                    a.x_timing.snap(target);
                    a.x_spring.snap(target);
                    a.x_uses_spring = false;
                    a.h_p.snap(target);
                    a.icon_alpha.snap(target);
                    a.toggle_p.snap(target);
                    for ch in &mut a.row_p {
                        ch.snap(target);
                    }
                });
                apply_snapshot(vw, vh, true);
                if !is_exp {
                    sync_cap_slots(vw, true);
                }
                return;
            }
            anim.with(|a| {
                a.ind_fade.snap(1.0);
                let cur_x = a.x_value();
                a.morph_p.start(target, 300.0, 0.0, EASE_STANDARD);
                if is_exp {
                    // Expand: X glides smoothly on `tween(300ms, FastOutSlowIn)`, H springs `(0.83, 220)`, icons fade in `200ms`.
                    a.x_uses_spring = false;
                    a.x_timing.snap(cur_x);
                    a.x_timing.start(1.0, 300.0, 0.0, EASE_STANDARD);
                    a.h_p.set_target(1.0, SpringSpec::compose(0.83, 220.0));
                    a.icon_alpha.start(1.0, 200.0, 0.0, EASE_STANDARD);
                } else {
                    // Collapse: X flies on `spring(0.80, 200)`, H springs `(0.97, 462.25)`, icons vanish fast `120ms`.
                    a.x_uses_spring = true;
                    a.x_spring.value = cur_x;
                    a.x_spring.set_target(0.0, SpringSpec::compose(0.80, 200.0));
                    a.h_p.set_target(0.0, SpringSpec::compose(0.97, 462.25));
                    a.icon_alpha.start(0.0, 120.0, 0.0, EASE_STANDARD);
                }
                a.toggle_p.set_target(target, SpringSpec::folme(1.0, 0.30));
                let base = if is_exp { 26.75_f32 } else { 21.5_f32 };
                for (pos, ch) in a.row_p.iter_mut().enumerate() {
                    let f = base / (1.0 + 0.03 * (pos as f32));
                    ch.set_target(target, SpringSpec::compose(0.97, f * f));
                }
            });
            apply_snapshot(vw, vh, false);
            run_driver();
        });
    });

    // Smooth active indicator pill glide when switching tabs while stationary
    let active_memo = computed(move || active_prop.get());
    let first_active = stored(true);
    effect(move || {
        let cur_active = active_memo.get();
        if first_active.get() {
            first_active.replace(false);
            return;
        }
        let win = window();
        let vw = win.width.0.max(360.0);
        let vh = win.height.0.max(360.0);
        untracked(|| {
            let prim = items_prop.get_untracked();
            let sec = secondary_prop.get_untracked();
            let badges = show_badges_prop.get_untracked();
            let exp_w = expanded_width_prop.get_untracked().max(200.0);
            let slots = if expanded_prop.get_untracked() && morph_sig.get_untracked() >= 0.99 {
                Vec::new()
            } else {
                let (col_w, s) =
                    compute_collapsed_slots(&prim, badges, vw, untracked(|| t.scale_factor()));
                sync_slot_layout(col_w, &s);
                s
            };
            let target = anim
                .with(|a| compute_active_rect(cur_active.as_str(), &prim, &sec, &slots, exp_w, a));
            if let Some((tx, ty, tw, th, ta)) = target {
                // Single authoritative driver when collapsed & stationary: ONLY `GlassDragPill`
                // runs the dual-edge liquid spring (`folme(0.70, 0.40) / (0.75, 0.50)`). Snap
                // `anim.ind_*` silently as backup and NEVER start `run_driver()`.
                if !expanded_prop.get_untracked()
                    && morph_sig.get_untracked() < 0.02
                    && !driver.is_running()
                {
                    anim.with(|a| {
                        a.ind_x.snap(tx);
                        a.ind_y.snap(ty);
                        a.ind_w.snap(tw);
                        a.ind_h.snap(th);
                        a.ind_initialized = true;
                    });
                    if (ind_alpha.get_untracked() - ta).abs() > 1e-3 {
                        ind_alpha.set(ta);
                    }
                    if let Some(pos) = prim.iter().position(|it| it.id == cur_active) {
                        cap_drag.set_settled((pos as u64) + 1, reduce_motion());
                    }
                    return;
                }
                if reduce_motion() {
                    anim.with(|a| {
                        a.ind_x.snap(tx);
                        a.ind_y.snap(ty);
                        a.ind_w.snap(tw);
                        a.ind_h.snap(th);
                        a.ind_fade.snap(1.0);
                        a.ind_initialized = true;
                    });
                    apply_snapshot(vw, vh, true);
                } else if expanded_prop.get_untracked() && morph_sig.get_untracked() >= 0.98 {
                    // Exact `GlassNavigationRail.kt` expanded vertical rail: NEVER elevator-slide
                    // across unselected rows or the divider! Snap rect straight to the new row
                    // and grade opacity in-place on `150ms EASE_NAV_CONTENT` (`GlassMotion.navContent`).
                    anim.with(|a| {
                        a.ind_x.snap(tx);
                        a.ind_y.snap(ty);
                        a.ind_w.snap(tw);
                        a.ind_h.snap(th);
                        a.ind_fade.snap(0.28);
                        a.ind_fade.start(1.0, 150.0, 0.0, EASE_NAV_CONTENT);
                        a.ind_initialized = true;
                    });
                    apply_snapshot(vw, vh, false);
                    run_driver();
                } else {
                    let spec = SpringSpec::folme(0.78, 0.36);
                    anim.with(|a| {
                        a.ind_fade.snap(1.0);
                        if !a.ind_initialized {
                            a.ind_x.snap(tx);
                            a.ind_y.snap(ty);
                            a.ind_w.snap(tw);
                            a.ind_h.snap(th);
                            a.ind_initialized = true;
                        } else {
                            a.ind_x.set_target(tx, spec);
                            a.ind_y.set_target(ty, spec);
                            a.ind_w.set_target(tw, spec);
                            a.ind_h.set_target(th, spec);
                        }
                    });
                    apply_snapshot(vw, vh, false);
                    run_driver();
                }
            } else {
                apply_snapshot(vw, vh, false);
            }
        });
    });

    // Live reactive update on window resize, safe area, visibility toggle, items, scale, or badge toggle
    effect(move || {
        let win = window();
        let _sa = safe_area();
        let _vis = visible_prop.get();
        let _badges = show_badges_prop.get();
        let _ew = expanded_width_prop.get();
        let _items = items_prop.get();
        let _scale = t.scale_factor();
        let vw = win.width.0.max(360.0);
        let vh = win.height.0.max(360.0);
        untracked(|| {
            apply_snapshot(vw, vh, !driver.is_running());
            if !expanded_prop.get_untracked()
                && morph_sig.get_untracked() < 0.02
                && !cap_drag.dragging.get_untracked()
            {
                sync_cap_slots(vw, false);
            }
        });
    });

    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::BoxNone)
        .child(when(
            move || vis_presence.mounted.get(),
            move || {
                let toggle_press = PressController::indication();
                let toggle_btn = toggle_press.bind(
                    base_button()
                        .accessibility_label(move || {
                            Some(SharedString::from(if expanded_prop.get() {
                                "Toggle Sidebar"
                            } else {
                                "Show Sidebar"
                            }))
                        })
                        .on_mouse_enter(move |_: &MouseEvent| {
                            // Exact `GlassNavigationRail.kt:793`: collapsed toggle uses no hover circle.
                            toggle_press.hover_enter(expanded_prop.get_untracked());
                        })
                        .on_mouse_leave(move |_: &MouseEvent| toggle_press.hover_leave())
                        .on_press_down(move |_: &_| {
                            toggle_press.down(expanded_prop.get_untracked());
                        })
                        .on_press_up(move |_: &_| toggle_press.up())
                        .on_press(move |_: &_| {
                            toggle_press.hover_leave();
                            toggle_press.up();
                            cx.emit(GlassNavigationRailEvent::ExpandedChange(
                                !expanded_prop.get_untracked(),
                            ));
                        })
                        .test_id("glass-rail-toggle")
                        .absolute()
                        .left(move || {
                            let m = morph_sig.get();
                            px(rail_lerp(6.0, 16.0, m * m))
                        })
                        .top(move || px(rail_lerp(0.0, 12.0, morph_sig.get())))
                        .w(px(44.0))
                        .h(px(44.0))
                        .rounded_full()
                        .overflow_hidden()
                        .items_center()
                        .justify_center()
                        .text_color(move || t.color(ON_SURFACE))
                        .child(
                            view()
                                .absolute()
                                .inset_0()
                                .pointer_events(PointerEvents::None)
                                .opacity(move || {
                                    if expanded_prop.get() && morph_sig.get() > 0.98 {
                                        1.0_f32
                                    } else {
                                        0.0_f32
                                    }
                                })
                                .child(toggle_press.indication_overlay()),
                        )
                        .child(
                            view()
                                .absolute()
                                .inset_0()
                                .items_center()
                                .justify_center()
                                .pointer_events(PointerEvents::None)
                                .opacity(move || toggle_sig.get())
                                .child(icon_view(
                                    t,
                                    || IconName::new_static("TopNavigation"),
                                    move || px(28.0 * t.scale_factor()),
                                )),
                        )
                        .child(
                            view()
                                .absolute()
                                .inset_0()
                                .items_center()
                                .justify_center()
                                .pointer_events(PointerEvents::None)
                                .opacity(move || 1.0 - toggle_sig.get())
                                .child(icon_view(
                                    t,
                                    || IconName::SidebarExpand,
                                    move || px(28.0 * t.scale_factor()),
                                )),
                        ),
                );

                // Build persistent primary rows + divider + secondary rows
                let rows_layer = dynamic(move || {
                    let prim = items_prop.get();
                    let sec = secondary_prop.get();
                    let prim_len = prim.len();
                    let mut layer = view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::BoxNone);

                    // Primary items (pos = 0..prim_len): continuously fly between capsule slot and sidebar row
                    for (i, item) in prim.into_iter().enumerate() {
                        let row_sig = row_sigs[i.min(MAX_RAIL_ROWS - 1)];
                        let item_id = item.id.clone();
                        let item_id_sel = item.id.clone();
                        let item_id_press = item.id.clone();
                        let item_label = item.label.clone();
                        let item_label_a11y = item.label.clone();
                        let item_icon = item.icon.clone();
                        let badge_text = item.badge_text.clone();
                        let is_dot_badge = badge_text.is_none() && item.badge_dot;
                        let has_badge = badge_text.is_some() || item.badge_dot;
                        let badge_est_w: f32 = if !has_badge {
                            0.0
                        } else if is_dot_badge {
                            6.0
                        } else {
                            16.0 + (badge_text
                                .as_ref()
                                .map_or(0, |s| s.chars().count().saturating_sub(1))
                                as f32)
                                * 6.0
                        };
                        let badge_est_h: f32 = if is_dot_badge { 6.0 } else { 16.0 };
                        let badge_tid = format!("glass-rail-badge-{}", item.id);
                        let is_sel = computed(move || active_prop.get() == item_id_sel);
                        let measured_lbl_w =
                            signal((item.label.chars().count() as f32 * 8.0).max(28.0));
                        let row_press = PressController::indication();

                        let row_btn = row_press.bind(
                            base_button()
                                .selected(move || is_sel.get())
                                .accessibility_label(move || Some(item_label_a11y.clone()))
                                .on_mouse_enter(move |_: &MouseEvent| row_press.hover_enter(true))
                                .on_mouse_leave(move |_: &MouseEvent| row_press.hover_leave())
                                .on_press_down(move |_: &_| {
                                    row_press.down(true);
                                    if is_sel.get_untracked() {
                                        indicator_pressed.set(true);
                                    }
                                    if !expanded_prop.get_untracked()
                                        && morph_sig.get_untracked() < 0.02
                                    {
                                        cap_drag.on_slot_press_down((i as u64) + 1);
                                    }
                                })
                                .on_press_up(move |_: &_| {
                                    row_press.up();
                                    indicator_pressed.set(false);
                                    cap_drag.on_slot_press_up();
                                })
                                .on_press(move |_: &_| {
                                    if cap_drag.dragging.get_untracked()
                                        || cap_drag.take_drag_claimed()
                                    {
                                        return;
                                    }
                                    cx.emit(GlassNavigationRailEvent::Select(
                                        item_id_press.clone(),
                                    ));
                                })
                                .absolute()
                                .left(move || {
                                    let (_, slots) = slot_layout.get();
                                    let (sx, sw) = slots.get(i).copied().unwrap_or((56.0, 64.0));
                                    let ew = expanded_width_prop.get().max(200.0);
                                    px(rail_row_rect(sx, sw, i, ew, row_sig.get()).0)
                                })
                                .top(move || {
                                    let (_, slots) = slot_layout.get();
                                    let (sx, sw) = slots.get(i).copied().unwrap_or((56.0, 64.0));
                                    let ew = expanded_width_prop.get().max(200.0);
                                    px(rail_row_rect(sx, sw, i, ew, row_sig.get()).1)
                                })
                                .w(move || {
                                    let (_, slots) = slot_layout.get();
                                    let (sx, sw) = slots.get(i).copied().unwrap_or((56.0, 64.0));
                                    let ew = expanded_width_prop.get().max(200.0);
                                    px(rail_row_rect(sx, sw, i, ew, row_sig.get()).2)
                                })
                                .h(move || {
                                    let (_, slots) = slot_layout.get();
                                    let (sx, sw) = slots.get(i).copied().unwrap_or((56.0, 64.0));
                                    let ew = expanded_width_prop.get().max(200.0);
                                    px(rail_row_rect(sx, sw, i, ew, row_sig.get()).3)
                                })
                                .rounded_full()
                                .overflow_hidden()
                                .bg(AdaptiveColor::TRANSPARENT)
                                .text_color(move || {
                                    if is_sel.get() && t.is_monet() {
                                        t.color(PRIMARY)
                                    } else {
                                        t.color(ON_SURFACE)
                                    }
                                })
                                .child(row_press.indication_overlay())
                                // Leading 24dp icon sits at `left = 14px` so its expanded center axis
                                // (`12 + 14 + 12 = 38px`) is strictly collinear with the `44x44`
                                // top-left toggle (`16 + 22 = 38px`, `GlassNavigationRail.kt:1268-1291`).
                                .child(item_icon.map(move |ic| {
                                    view()
                                        .absolute()
                                        .left(px(14.0))
                                        .top(move || {
                                            let h = 38.0 + 4.0 * row_sig.get().clamp(0.0, 1.0);
                                            let sz = 24.0 * t.scale_factor();
                                            px((h - sz) * 0.5)
                                        })
                                        .w(move || px(24.0 * t.scale_factor()))
                                        .h(move || px(24.0 * t.scale_factor()))
                                        .items_center()
                                        .justify_center()
                                        .pointer_events(PointerEvents::None)
                                        .opacity(move || {
                                            let (_, slots) = slot_layout.get();
                                            let (sx, sw) =
                                                slots.get(i).copied().unwrap_or((56.0, 64.0));
                                            let ew = expanded_width_prop.get().max(200.0);
                                            let f_w = rail_row_rect(sx, sw, i, ew, row_sig.get()).4;
                                            let lw = measured_lbl_w.get();
                                            let b_add = if show_badges_prop.get() && has_badge {
                                                4.0 + badge_est_w
                                            } else {
                                                0.0
                                            };
                                            let col_lbl_x = ((sw - (lw + b_add)) * 0.5).max(4.0);
                                            let lbl_x = rail_lerp(col_lbl_x, 54.0, f_w);
                                            let room_gate = ((lbl_x - 38.0) / 12.0).clamp(0.0, 1.0);
                                            icon_alpha_sig.get() * room_gate
                                        })
                                        .child(icon_view(
                                            t,
                                            move || ic.clone(),
                                            move || px(24.0 * t.scale_factor()),
                                        ))
                                }))
                                // Label (ALWAYS opacity 1.0, smoothly slides from slot center -> left 54px on `f_w`)
                                .child(
                                    view()
                                        .absolute()
                                        .top(px(0.0))
                                        .bottom(px(0.0))
                                        .left(move || {
                                            let (_, slots) = slot_layout.get();
                                            let (sx, sw) =
                                                slots.get(i).copied().unwrap_or((56.0, 64.0));
                                            let ew = expanded_width_prop.get().max(200.0);
                                            let f_w = rail_row_rect(sx, sw, i, ew, row_sig.get()).4;
                                            let lw = measured_lbl_w.get();
                                            let b_add = if show_badges_prop.get() && has_badge {
                                                4.0 + badge_est_w
                                            } else {
                                                0.0
                                            };
                                            let col_lbl_x = ((sw - (lw + b_add)) * 0.5).max(4.0);
                                            px(rail_lerp(col_lbl_x, 54.0, f_w))
                                        })
                                        .items_center()
                                        .justify_center()
                                        .pointer_events(PointerEvents::None)
                                        .on_layout(move |b: &Bounds<Points>| {
                                            if b.size.width.0 > 4.0
                                                && (measured_lbl_w.get_untracked() - b.size.width.0)
                                                    .abs()
                                                    > 1.0
                                            {
                                                measured_lbl_w.set(b.size.width.0);
                                            }
                                        })
                                        .child(
                                            text(item_label)
                                                .text_size(move || t.length(TEXT_BODY1))
                                                .line_height(move || {
                                                    line_height(t.length(TEXT_BODY1))
                                                })
                                                .font_weight(FontWeight::NORMAL)
                                                .style_when(
                                                    move || is_sel.get() && !expanded_prop.get(),
                                                    move |s| s.font_weight(medium(t)),
                                                )
                                                .text_color(move || {
                                                    if is_sel.get() && t.is_monet() {
                                                        t.color(PRIMARY)
                                                    } else {
                                                        t.color(ON_SURFACE)
                                                    }
                                                })
                                                .truncate(),
                                        ),
                                )
                                // Exact three-state badge (`GlassNavigationRail.kt`):
                                // - Expanded sidebar (`f_w=1`): overlays leading 28px icon top-right corner (`x=30/36, y=5/7`).
                                // - Collapsed top capsule (`f_w=0`): inline vertically centered 4px right of label text.
                                .child(when(move || show_badges_prop.get() && has_badge, {
                                    let bt = badge_text.clone();
                                    let tid = badge_tid.clone();
                                    move || {
                                        view()
                                            .test_id(&tid)
                                            .absolute()
                                            .left(move || {
                                                let (_, slots) = slot_layout.get();
                                                let (sx, sw) =
                                                    slots.get(i).copied().unwrap_or((56.0, 64.0));
                                                let ew = expanded_width_prop.get().max(200.0);
                                                let f_w =
                                                    rail_row_rect(sx, sw, i, ew, row_sig.get()).4;
                                                let lw = measured_lbl_w.get();
                                                let col_lbl_x = ((sw - (lw + 4.0 + badge_est_w))
                                                    * 0.5)
                                                    .max(4.0);
                                                let col_bx = col_lbl_x + lw + 4.0;
                                                let exp_bx = if is_dot_badge {
                                                    14.0 + 19.0
                                                } else {
                                                    14.0 + 14.0
                                                };
                                                px(rail_lerp(col_bx, exp_bx, f_w))
                                            })
                                            .top(move || {
                                                let (_, slots) = slot_layout.get();
                                                let (sx, sw) =
                                                    slots.get(i).copied().unwrap_or((56.0, 64.0));
                                                let ew = expanded_width_prop.get().max(200.0);
                                                let f_w =
                                                    rail_row_rect(sx, sw, i, ew, row_sig.get()).4;
                                                let col_by = (38.0 - badge_est_h) * 0.5;
                                                let exp_by = if is_dot_badge { 8.0 } else { 6.0 };
                                                px(rail_lerp(col_by, exp_by, f_w))
                                            })
                                            .items_center()
                                            .justify_center()
                                            .pointer_events(PointerEvents::None)
                                            .child(if let Some(ref txt) = bt {
                                                badge()
                                                    .variant(BadgeVariant::Destructive)
                                                    .text(Some(txt.clone()))
                                                    .into_element()
                                            } else {
                                                badge()
                                                    .variant(BadgeVariant::Destructive)
                                                    .dot(true)
                                                    .into_element()
                                            })
                                    }
                                })),
                        );
                        let _ = item_id;
                        layer = layer.child(row_btn);
                    }

                    // Hairline divider & secondary rows: stay left-aligned (`x=12`, full sidebar width clipped
                    // by outer container) and fade cleanly past `f > 0.50` -> zero staircase drift, zero ellipsis!
                    if !sec.is_empty() {
                        let div_sig = row_sigs[prim_len.min(MAX_RAIL_ROWS - 1)];
                        layer = layer.child(
                            view()
                                .absolute()
                                .left(px(20.0))
                                .top(move || {
                                    px(rail_lerp(
                                        22.0,
                                        64.0 + 46.0 * (prim_len as f32) + 6.0,
                                        rail_y_curve(div_sig.get()),
                                    ))
                                })
                                .w(move || {
                                    px((expanded_width_prop.get().max(200.0) - 40.0).max(16.0))
                                })
                                .h(move || t.length(BORDER_WIDTH))
                                .bg(move || t.color(DIVIDER_LINE))
                                .pointer_events(PointerEvents::None)
                                .opacity(move || ((div_sig.get() - 0.50) / 0.50).clamp(0.0, 1.0)),
                        );

                        for (j, item) in sec.into_iter().enumerate() {
                            let pos = (prim_len + 1 + j).min(MAX_RAIL_ROWS - 1);
                            let sec_sig = row_sigs[pos];
                            let item_id_sel = item.id.clone();
                            let item_id_press = item.id.clone();
                            let item_label = item.label.clone();
                            let item_label_a11y = item.label.clone();
                            let item_icon = item.icon.clone();
                            let is_sel = computed(move || active_prop.get() == item_id_sel);
                            let sec_alpha = move || ((sec_sig.get() - 0.50) / 0.50).clamp(0.0, 1.0);
                            let row_press = PressController::indication();

                            let sec_btn = row_press.bind(
                                base_button()
                                    .selected(move || is_sel.get())
                                    .accessibility_label(move || Some(item_label_a11y.clone()))
                                    .on_mouse_enter(move |_: &MouseEvent| {
                                        row_press.hover_enter(sec_alpha() > 0.1);
                                    })
                                    .on_mouse_leave(move |_: &MouseEvent| row_press.hover_leave())
                                    .on_press_down(move |_: &_| {
                                        if sec_alpha() > 0.1 {
                                            row_press.down(true);
                                            if is_sel.get_untracked() {
                                                indicator_pressed.set(true);
                                            }
                                        }
                                    })
                                    .on_press_up(move |_: &_| {
                                        row_press.up();
                                        indicator_pressed.set(false);
                                    })
                                    .on_press(move |_: &_| {
                                        if sec_alpha() > 0.1 {
                                            cx.emit(GlassNavigationRailEvent::Select(
                                                item_id_press.clone(),
                                            ));
                                        }
                                    })
                                    .absolute()
                                    .left(px(12.0))
                                    .top(move || {
                                        px(rail_lerp(
                                            3.0,
                                            64.0 + 46.0 * (prim_len as f32)
                                                + 16.0
                                                + 46.0 * (j as f32),
                                            rail_y_curve(sec_sig.get()),
                                        ))
                                    })
                                    .w(move || {
                                        px((expanded_width_prop.get().max(200.0) - 24.0).max(32.0))
                                    })
                                    .h(move || px(38.0 + 4.0 * sec_sig.get().clamp(0.0, 1.0)))
                                    .rounded_full()
                                    .overflow_hidden()
                                    .opacity(sec_alpha)
                                    .pointer_events(move || {
                                        if sec_alpha() < 0.05 {
                                            PointerEvents::None
                                        } else {
                                            PointerEvents::Auto
                                        }
                                    })
                                    .bg(AdaptiveColor::TRANSPARENT)
                                    .text_color(move || {
                                        if is_sel.get() && t.is_monet() {
                                            t.color(PRIMARY)
                                        } else {
                                            t.color(ON_SURFACE)
                                        }
                                    })
                                    .child(row_press.indication_overlay())
                                    .child(item_icon.map(move |ic| {
                                        view()
                                            .absolute()
                                            .left(px(14.0))
                                            .top(move || {
                                                let h = 38.0 + 4.0 * sec_sig.get().clamp(0.0, 1.0);
                                                let sz = 24.0 * t.scale_factor();
                                                px((h - sz) * 0.5)
                                            })
                                            .w(move || px(24.0 * t.scale_factor()))
                                            .h(move || px(24.0 * t.scale_factor()))
                                            .items_center()
                                            .justify_center()
                                            .pointer_events(PointerEvents::None)
                                            .opacity(move || icon_alpha_sig.get())
                                            .child(icon_view(
                                                t,
                                                move || ic.clone(),
                                                move || px(24.0 * t.scale_factor()),
                                            ))
                                    }))
                                    .child(
                                        view()
                                            .absolute()
                                            .top(px(0.0))
                                            .bottom(px(0.0))
                                            .left(px(54.0))
                                            .right(px(14.0))
                                            .justify_center()
                                            .pointer_events(PointerEvents::None)
                                            .child(
                                                text(item_label)
                                                    .text_size(move || t.length(TEXT_BODY1))
                                                    .line_height(move || {
                                                        line_height(t.length(TEXT_BODY1))
                                                    })
                                                    .font_weight(FontWeight::NORMAL)
                                                    .text_color(move || {
                                                        if is_sel.get() && t.is_monet() {
                                                            t.color(PRIMARY)
                                                        } else {
                                                            t.color(ON_SURFACE)
                                                        }
                                                    })
                                                    .truncate(),
                                            ),
                                    ),
                            );
                            layer = layer.child(sec_btn);
                        }
                    }

                    layer
                });

                let use_cap_drag = move || {
                    !expanded_prop.get() && morph_sig.get() < 0.02 && cap_drag.visible.get()
                };

                // Single persistent floating frosted glass morph container (ZERO animated content blur!)
                view()
                    .test_id("glass-navigation-rail")
                    .absolute()
                    .left(move || px(panel_x.get()))
                    .top(move || px(4.0 + safe_area().top.0))
                    .w(move || px(panel_w.get()))
                    .h(move || px(panel_h.get()))
                    .rounded(move || px(panel_r.get()))
                    .overflow_hidden()
                    .origin_top()
                    .bind_scale(&vis_scale)
                    .bind_opacity(&vis_alpha)
                    .bg(move || {
                        crate::components::blur::ios_glass_tint(
                            t.color(GLASS_NAV_BAR_BACKGROUND),
                            0.35,
                        )
                    })
                    .backdrop_material(nsh_core::BackdropMaterial::Thin)
                    .style_when(
                        move || !t.is_dark(),
                        |s| {
                            let s = if nsh_core::element::os() == nsh_core::platform::Os::Ios {
                                s.backdrop_blur(px(30.0))
                            } else {
                                s.backdrop_blur(px(20.0))
                                    .backdrop_saturate(1.80)
                                    .backdrop_brightness(1.05)
                            };
                            s.shadow(vec![BoxShadow {
                                offset_x: px(0.0),
                                offset_y: px(0.0),
                                blur: px(24.0),
                                spread: px(0.0),
                                color: rgba(0x0000000d).into(),
                                inset: false,
                            }])
                        },
                    )
                    .style_when(
                        move || t.is_dark(),
                        |s| {
                            let s = if nsh_core::element::os() == nsh_core::platform::Os::Ios {
                                s.backdrop_blur(px(30.0))
                            } else {
                                s.backdrop_blur(px(20.0))
                                    .backdrop_saturate(1.60)
                                    .backdrop_brightness(0.96)
                            };
                            s.shadow(vec![BoxShadow {
                                offset_x: px(0.0),
                                offset_y: px(0.0),
                                blur: px(24.0),
                                spread: px(0.0),
                                color: rgba(0x00000038).into(),
                                inset: false,
                            }])
                        },
                    )
                    .pointer_events(move || {
                        if vis_presence.closing.get() {
                            PointerEvents::None
                        } else {
                            PointerEvents::Auto
                        }
                    })
                    .on_touch(move |ev: &nsh_core::TouchEvent| {
                        let is_cap =
                            !expanded_prop.get_untracked() && morph_sig.get_untracked() < 0.02;
                        hlock.on_touch(ev.phase, is_cap);
                        if !is_cap {
                            return;
                        }
                        match ev.phase {
                            nsh_core::TouchPhase::End => cap_drag.on_touch_end_without_drag(false),
                            nsh_core::TouchPhase::Cancel => {
                                cap_drag.on_touch_end_without_drag(true);
                            }
                            _ => {}
                        }
                    })
                    .claim_touches(
                        TouchClaim::on_pan(
                            PanActivation::default()
                                .active_offset_x(px(4.0))
                                .fail_offset_y(px(16.0)),
                        )
                        .ask(move |req: &ClaimRequest| {
                            // Exact window-to-capsule start X ignores leading 44x44 toggle `[0..50px]`.
                            let start_x = (req.event.page.x.0 - req.event.gesture.delta.x.0)
                                - panel_x.get_untracked();
                            if !expanded_prop.get_untracked()
                                && morph_sig.get_untracked() < 0.02
                                && start_x >= 50.0
                            {
                                req.claim();
                            }
                        }),
                    )
                    .keep_touches(true)
                    .on_responder_grant(move |ev: &ResponderEvent| {
                        hlock.hold();
                        cap_drag.set_track_page_x(panel_x.get_untracked());
                        cap_drag.on_drag_start(ev.page.x.0, ev.gesture.delta.x.0);
                    })
                    .on_responder_move(move |ev: &ResponderEvent| {
                        cap_drag.on_drag_move(ev.page.x.0);
                    })
                    .on_responder_release(move |ev: &ResponderEvent| {
                        hlock.release();
                        if let Some(slot_id) = cap_drag.on_drag_end(ev.page.x.0, false) {
                            let idx = (slot_id as usize).saturating_sub(1);
                            let prim = items_prop.get_untracked();
                            if let Some(dest) = prim.get(idx) {
                                let win = window();
                                let (_, slots) = compute_collapsed_slots(
                                    &prim,
                                    show_badges_prop.get_untracked(),
                                    win.width.0.max(360.0),
                                    untracked(|| t.scale_factor()),
                                );
                                if let Some(&(sx, sw)) = slots.get(idx) {
                                    anim.with(|a| {
                                        a.ind_x.snap(sx);
                                        a.ind_y.snap(3.0);
                                        a.ind_w.snap(sw);
                                        a.ind_h.snap(38.0);
                                    });
                                }
                                if dest.id != active_prop.get_untracked() {
                                    cx.emit(GlassNavigationRailEvent::Select(dest.id.clone()));
                                }
                            }
                        }
                    })
                    .on_responder_terminate(move |ev: &ResponderEvent| {
                        hlock.release();
                        let _ = cap_drag.on_drag_end(ev.page.x.0, true);
                    })
                    // Zero-Taffy-relayout 3-piece GPU pill for collapsed top capsule
                    .child(
                        cap_drag
                            .render_gpu_pill(3.0, None, use_cap_drag, move || {
                                glass_nav_indicator_fill(
                                    t,
                                    indicator_pressed.get()
                                        || cap_drag.pressed.get()
                                        || cap_drag.dragging.get(),
                                )
                            })
                            .opacity(move || ind_alpha.get()),
                    )
                    // Persistent morph/sidebar indicator (also serves as settled-only `test_id`
                    // bounds anchor in collapsed mode with zero mid-flight layout mutations)
                    .child(
                        view()
                            .test_id("glass-rail-indicator")
                            .absolute()
                            .left(move || {
                                px(if use_cap_drag() {
                                    cap_drag.layout_x.get()
                                } else {
                                    ind_x.get()
                                })
                            })
                            .top(move || px(if use_cap_drag() { 3.0 } else { ind_y.get() }))
                            .w(move || {
                                px(if use_cap_drag() {
                                    cap_drag.layout_w.get()
                                } else {
                                    ind_w.get()
                                })
                            })
                            .h(move || px(if use_cap_drag() { 38.0 } else { ind_h.get() }))
                            .rounded_full()
                            .pointer_events(PointerEvents::None)
                            .accessibility_elements_hidden(true)
                            .opacity(move || ind_alpha.get())
                            .bg(move || {
                                if use_cap_drag() {
                                    AdaptiveColor::TRANSPARENT
                                } else if indicator_pressed.get() {
                                    t.color(GLASS_NAV_INDICATOR_PRESSED)
                                } else {
                                    t.color(GLASS_NAV_INDICATOR_BACKGROUND)
                                }
                            }),
                    )
                    .child(rows_layer)
                    .child(toggle_btn)
                    .child(
                        view()
                            .absolute()
                            .inset_0()
                            .rounded(move || px(panel_r.get()))
                            .border(px(0.8))
                            .border_color(move || t.color(GLASS_EDGE_STROKE))
                            .pointer_events(PointerEvents::None)
                            .accessibility_elements_hidden(true),
                    )
            },
        ))
}
