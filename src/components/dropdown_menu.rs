//! `DropdownMenu`, `DropdownMenuItem`, `DropdownMenuSeparator`, `DropdownMenuSub`,
//! and `DropdownMenuSubTrigger`: Miuix OS4 frosted glass dropdown menu with
//! in-place cascading submenu morph (`GlassSecondaryPopup`), `MiuixIndication`
//! hover/press overlay, and anchor closing rebound (`GlassTransformPopup.kt`).

use std::sync::atomic::{AtomicU64, Ordering};

use nsh_base::{OpenChangeReason, button as base_button};
use nsh_core::{element::animated_value, prelude::*};

use crate::{
    components::{
        glass_popup::{GlassPopupConfig, GlassPopupContext, GlassPopupController, PopupMotionMode},
        scroll_area::popup_scrollbar,
    },
    foundation::{
        checkmark::animated_checkmark_view,
        icon::{IconName, icon_view, provide_text_color},
        motion::{
            FrameDriver, MotionTokens, SpringChannel, SpringSpec, apply_element_blur,
            compose_blur_to_d2d_sigma,
        },
        press::PressController,
        typography::{line_height, medium},
    },
    theme::{
        capture_scope,
        seeds::SPACING,
        semantic::{
            DISABLED_ON_SURFACE, DIVIDER_LINE, ERROR, ON_SURFACE_CONTAINER, ON_TERTIARY_CONTAINER,
            OUTLINE, PRIMARY, RADIUS_LG, RADIUS_MD, SURFACE_CONTAINER, SURFACE_CONTAINER_HIGH,
            TERTIARY_CONTAINER, TEXT_BODY1,
        },
        theme,
    },
    tokens,
};

static NEXT_SUBMENU_ID: AtomicU64 = AtomicU64::new(1);

tokens! {
    /// DropdownMenu surface fill (`surface-container`).
    MENU_BACKGROUND: Color = "menu-background" => |t| t.color(SURFACE_CONTAINER),
    /// DropdownMenu border color (`outline`).
    MENU_BORDER: Color = "menu-border" => |t| t.color(OUTLINE),
    /// DropdownMenu corner radius (`radius-lg`, `16px`).
    MENU_RADIUS: Length = "menu-radius" => |t| t.length(RADIUS_LG),
    /// DropdownMenuItem hover/focus highlight (`surface-container-high`).
    MENU_ITEM_HOVER: Color = "menu-item-hover" => |t| t.color(SURFACE_CONTAINER_HIGH),
    /// DropdownMenuItem selected fill (`tertiary-container`).
    MENU_ITEM_SELECTED: Color = "menu-item-selected" => |t| t.color(TERTIARY_CONTAINER),
    /// DropdownMenuItem selected foreground (`on-tertiary-container`).
    MENU_ITEM_SELECTED_FOREGROUND: Color = "menu-item-selected-foreground" => |t| t.color(ON_TERTIARY_CONTAINER),
    /// DropdownMenuItem destructive foreground (`error`).
    MENU_ITEM_DESTRUCTIVE: Color = "menu-item-destructive" => |t| t.color(ERROR),
    /// DropdownMenuItem corner radius (`radius-md`, `12px`).
    MENU_ITEM_RADIUS: Length = "menu-item-radius" => |t| t.length(RADIUS_MD),
    /// DropdownMenu inner padding (`6px`).
    MENU_PADDING: Length = "menu-padding" => |t| t.length(SPACING) * 1.5,
}

#[derive(Clone, Copy)]
struct CascadingMenuContext {
    active_sub: Signal<Option<u64>>,
}

#[derive(Clone, Copy)]
struct InSubmenuContext;

/// Context exposed to [`DropdownMenu`]'s trigger subtree so attached [`crate::Tooltip`]s
/// dismiss instantaneously (zero lingering pill behind the morphing glass menu).
#[derive(Clone, Copy)]
pub(crate) struct DropdownTriggerOpenContext {
    pub open: Memo<bool>,
}

/// The props of [`DropdownMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuProps {
    /// Element that toggles the menu when pressed (e.g. an `IconButton` or `Button`).
    pub trigger: Prop<Option<Slot>>,
    /// Controlled open state (omit for uncontrolled behavior).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Preferred side of the trigger (`"bottom"` by default).
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along the trigger edge (`"start"` by default).
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Optional icon mirrored inside the morphing glass shell (`GlassTransformPopup` circular
    /// button shared-element morph echo, e.g. `"Tune"` or `"More"`).
    pub anchor_icon: Prop<Option<IconName>>,
    /// Menu items, separators, and in-place cascading submenus.
    pub children: Prop<Children>,
}

/// Events emitted by [`DropdownMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuEvent {
    /// Emitted when the menu opens or closes.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
}

/// Miuix OS4 frosted glass dropdown menu with native `GlassTransformPopup`
/// bounds/center morph, staggered real element-own Gaussian blur, anchor close
/// rebound, and in-place cascading submenus (`GlassSecondaryPopup`).
#[component]
pub fn DropdownMenu(props: DropdownMenuProps, cx: Scope<DropdownMenuEvent>) -> impl IntoElement {
    let t = theme();
    let scope = capture_scope();
    let placement_prop = props.placement;
    let align_prop = props.align;
    let active_sub = signal(None::<u64>);
    let trigger_ref = element_ref();
    let open_prop = props.open;
    let local_open = signal(props.default_open.get_untracked());
    let is_open = computed(move || open_prop.get().unwrap_or_else(|| local_open.get()));

    let cfg = GlassPopupConfig {
        mode: PopupMotionMode::Transform,
        placement: placement_prop.get_untracked(),
        align: align_prop.get_untracked(),
        offset: 0.0,
        min_width: 236.0,
        max_width: 288.0,
        max_height: 416.0,
        anchor_icon: props.anchor_icon.get_untracked(),
    };
    let popup = GlassPopupController::new(&cfg);

    effect(move || {
        popup.set_placement_align(placement_prop.get(), align_prop.get());
    });

    effect(move || {
        let open = is_open.get();
        let os4 = t.is_os4();
        untracked(|| {
            if !open {
                active_sub.set(None);
            }
            popup.sync_open(open, trigger_ref, os4);
        });
    });

    let set_menu_open = move |next: bool, reason: OpenChangeReason| {
        let was_open = is_open.get_untracked();
        if open_prop.get_untracked().is_none() {
            local_open.set(next);
        }
        if was_open && !next {
            active_sub.set(None);
        }
        if was_open != next {
            cx.emit(DropdownMenuEvent::OpenChange(next, reason));
        }
    };

    let max_menu_h = cfg.max_height;
    let overlay_node = popup.render_overlay(
        scope,
        cfg,
        move |reason| set_menu_open(false, reason),
        move || {
            provide_context(crate::components::scroll_area::ModalSurfaceContext);
            provide_context(CascadingMenuContext { active_sub });
            let menu_scroll_ref = element_ref();
            view()
                .relative()
                .w_full()
                .child(
                    scroll()
                        .element_ref(&menu_scroll_ref)
                        .w_full()
                        .max_h(px(max_menu_h))
                        .scrollbar(false)
                        .smooth_wheel(true)
                        .child(
                            view()
                                .w_full()
                                .flex_col()
                                .gap(px(0.0))
                                .child(props.children),
                        ),
                )
                .child(popup_scrollbar(t, menu_scroll_ref))
        },
    );

    view()
        .relative()
        .flex_shrink_0()
        .child({
            provide_context(DropdownTriggerOpenContext { open: is_open });
            view()
                .element_ref(&trigger_ref)
                .origin_center()
                .scale(move || popup.trigger_scale.get())
                .opacity(move || {
                    if popup.trigger_hidden.get() {
                        0.0_f32
                    } else {
                        1.0_f32
                    }
                })
                .pointer_events(move || {
                    if popup.trigger_hidden.get() {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    }
                })
                .child(props.trigger.place(move |s| {
                    s.on_press(move || {
                        let next = !is_open.get_untracked();
                        if next {
                            crate::foundation::haptics::haptic_menu_open();
                        }
                        set_menu_open(next, OpenChangeReason::TriggerPress);
                    })
                }))
        })
        .child(overlay_node)
}

/// The props of [`DropdownMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuItemProps {
    /// Optional leading built-in icon.
    pub icon: Prop<Option<IconName>>,
    /// Optional checked state (renders blue primary text + checkmark in OS4 when `true`).
    pub checked: Prop<Option<bool>>,
    /// Styles the item as a destructive action (`error`).
    #[prop(default)]
    pub destructive: Prop<bool>,
    /// Disables selecting this item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Whether choosing this item closes the menu (`true` by default).
    #[prop(default = true)]
    pub close_on_select: Prop<bool>,
    /// Item label text or children.
    pub children: Prop<Children>,
}

/// Events emitted by [`DropdownMenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuItemEvent {
    /// Emitted when the item is activated.
    Select,
}

/// Single option row inside a [`DropdownMenu`] or [`DropdownMenuSub`].
#[component]
pub fn DropdownMenuItem(
    props: DropdownMenuItemProps,
    cx: Scope<DropdownMenuItemEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let cascade = use_context::<CascadingMenuContext>();
    let in_sub = use_context::<InSubmenuContext>();
    let disabled = props.disabled;
    let destructive = props.destructive;
    let checked = props.checked;
    let is_checked = move || checked.get() == Some(true);

    // Top-level sibling items STAY visibly mounted above/below an expanded cascading submenu
    // and smoothly dim to disabled translucency (`GlassTransformPopup.kt:809-814`) — NEVER hidden!
    let dimmed = move || match (cascade, in_sub) {
        (_, Some(_)) => false,
        (Some(c), None) => c.active_sub.get().is_some(),
        _ => false,
    };

    let fg = move || {
        if disabled.get() {
            t.color(DISABLED_ON_SURFACE)
        } else if destructive.get() {
            t.color(MENU_ITEM_DESTRUCTIVE)
        } else if is_checked() {
            if t.is_os4() {
                t.color(PRIMARY)
            } else {
                t.color(MENU_ITEM_SELECTED_FOREGROUND)
            }
        } else {
            t.color(ON_SURFACE_CONTAINER)
        }
    };

    let font_size = move || t.length(TEXT_BODY1);
    let press_ctrl = PressController::indication();
    let popup_ctx = use_context::<GlassPopupContext>();
    let close_on_select = props.close_on_select;

    press_ctrl.bind(
        base_button()
            .disabled(move || disabled.get() || dimmed())
            .role(AccessibilityRole::Menuitem)
            .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
            .on_mouse_enter(move |_: &MouseEvent| {
                press_ctrl.hover_enter(!disabled.get_untracked() && !untracked(dimmed))
            })
            .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
            .on_press_down(move |_: &_| {
                press_ctrl.down(!disabled.get_untracked() && !untracked(dimmed));
            })
            .on_press_up(move |_: &_| press_ctrl.up())
            .on_press(move |_: &_| {
                if disabled.get_untracked() || untracked(dimmed) {
                    return;
                }
                crate::foundation::haptics::haptic_selection();
                cx.emit(DropdownMenuItemEvent::Select);
                if close_on_select.get_untracked()
                    && let Some(p) = popup_ctx
                {
                    p.close(OpenChangeReason::Select);
                }
            })
            .relative()
            .w_full()
            .min_h(px(46.0))
            .flex_row()
            .items_center()
            .gap(px(10.0))
            .px(px(20.0))
            .py(px(12.0))
            .rounded(px(0.0))
            .overflow_hidden()
            .transition_opacity()
            .duration(200.0)
            .opacity(move || if dimmed() { 0.36_f32 } else { 1.0_f32 })
            .pointer_events(move || {
                if dimmed() {
                    PointerEvents::None
                } else {
                    PointerEvents::Auto
                }
            })
            .bg(move || {
                if is_checked() && !t.is_os4() {
                    t.color(MENU_ITEM_SELECTED)
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .text_color(fg)
            .child(press_ctrl.indication_overlay())
            .child(dynamic(move || {
                props
                    .icon
                    .get()
                    .map(|name| icon_view(t, move || name.clone(), || px(16.0)))
            }))
            .children_each(props.children, move |child, _| {
                if child.is_text() {
                    text("")
                        .flex_1()
                        .min_w(px(0.0))
                        .text_size(font_size)
                        .line_height(move || line_height(font_size()))
                        .font_weight(medium(t))
                        .text_color(fg)
                        .child(child)
                        .into_element()
                } else {
                    child.into_element()
                }
            })
            .child(
                view()
                    .w(px(20.0))
                    .h(px(20.0))
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .child(animated_checkmark_view(is_checked, || false, 20.0, 2.5)),
            ),
    )
}

/// The props of [`DropdownMenuSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSeparatorProps {}

/// Hairline separator between groups inside a [`DropdownMenu`].
#[component]
pub fn DropdownMenuSeparator(
    _props: DropdownMenuSeparatorProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = theme();
    let cascade = use_context::<CascadingMenuContext>();
    let in_sub = use_context::<InSubmenuContext>();
    let dimmed = move || match (cascade, in_sub) {
        (_, Some(_)) => false,
        (Some(c), None) => c.active_sub.get().is_some(),
        _ => false,
    };

    // Exact `GlassPopup.kt:101-107`: inset `20px` horizontal padding with crisp `0.5px` hairline.
    view()
        .accessible(false)
        .w_full()
        .px(px(20.0))
        .py(px(2.0))
        .transition_opacity()
        .duration(200.0)
        .opacity(move || if dimmed() { 0.36_f32 } else { 1.0_f32 })
        .child(view().w_full().h(px(0.5)).bg(move || t.color(DIVIDER_LINE)))
}

/// The props of [`DropdownMenuSub`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSubProps {
    /// The trigger row (`DropdownMenuSubTrigger`) that opens/collapses this in-place submenu.
    pub trigger: Prop<Option<Slot>>,
    /// Controlled open state (omit for in-place click toggling inside `DropdownMenu`).
    pub open: Prop<Option<bool>>,
    /// Disables opening this submenu.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Label for the back row when used in compact sheets (`"Back"` by default).
    #[prop(default = SharedString::from("Back"))]
    pub back_label: Prop<SharedString>,
    /// Nested menu items and separators shown in-place inside the same frosted glass panel.
    pub children: Prop<Children>,
}

/// Events emitted by [`DropdownMenuSub`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuSubEvent {
    /// Emitted when the submenu expands or collapses in-place.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
}

/// In-place cascading submenu inside a [`DropdownMenu`], aligned 1:1 with
/// `GlassSecondaryPopup` (`folmeSpring(0.95, 0.35)` enter / `(0.95, 0.20)` exit).
#[component]
pub fn DropdownMenuSub(
    props: DropdownMenuSubProps,
    cx: Scope<DropdownMenuSubEvent>,
) -> impl IntoElement {
    let t = theme();
    let sub_id = NEXT_SUBMENU_ID.fetch_add(1, Ordering::Relaxed);
    let cascade = use_context::<CascadingMenuContext>();
    // Provide `InSubmenuContext` in this component's root owner so TSX `props.children`
    // (`DropdownMenuItem`s) always inherit it instead of hiding when `active_sub` is set.
    provide_context(InSubmenuContext);
    let disabled = props.disabled;
    let local_open = signal(false);

    let is_open = computed(move || {
        if let Some(controlled) = props.open.get() {
            controlled
        } else if let Some(c) = cascade {
            c.active_sub.get() == Some(sub_id)
        } else {
            local_open.get()
        }
    });
    let is_other_open = computed(move || {
        cascade.is_some_and(|c| c.active_sub.get().is_some_and(|id| id != sub_id))
    });

    // Continuous native height spring + element-own Gaussian blur (`folme(0.95, 0.35)` enter /
    // `folme(0.95, 0.22)` exit) starting immediately at `t = 0ms` on both expand and collapse so
    // the outer `GlassPopupController` follows height smoothly with zero 240ms delay snap-cut.
    let measured_sub_h = stored(96.0_f32);
    let sub_h_ch = stored(SpringChannel::settled(0.0).with_threshold(0.5));
    let sub_p_ch = stored(SpringChannel::settled(0.0).with_threshold(0.005));
    let sub_driver = FrameDriver::new();
    let sub_h_sig = signal(0.0_f32);
    let sub_alpha_sig = signal(0.0_f32);
    let sub_blur_sig = signal(0.0_f32);
    let sub_visible = signal(false);
    let sub_settled_open = signal(false);
    let max_sub_sigma = compose_blur_to_d2d_sigma(18.0);
    let chevron_rot = animated_value(0.0);

    let drive_sub_spring = move || {
        sub_driver.start(move |dt| {
            let want_open = untracked(|| is_open.try_get()).unwrap_or(false);
            let Some((h_val, p_val, active)) = sub_h_ch.try_with(|hc| {
                sub_p_ch
                    .try_with(|pc| {
                        let m = hc.step(dt) | pc.step(dt);
                        (hc.value.max(0.0), pc.value.clamp(0.0, 1.0), m)
                    })
                    .unwrap_or((0.0, 0.0, false))
            }) else {
                return false;
            };
            if (untracked(|| sub_h_sig.try_get()).unwrap_or(0.0) - h_val).abs() > 0.25 {
                let _ = sub_h_sig.try_set(h_val);
            }
            if (untracked(|| sub_alpha_sig.try_get()).unwrap_or(0.0) - p_val).abs() > 0.005 {
                let _ = sub_alpha_sig.try_set(p_val);
            }
            let raw_sigma = if active {
                (1.0 - p_val) * max_sub_sigma
            } else {
                0.0
            };
            let q_sigma = if raw_sigma <= 0.1 {
                0.0
            } else {
                (raw_sigma / 0.35).round() * 0.35
            };
            if let Some(cur_b) = untracked(|| sub_blur_sig.try_get())
                && ((cur_b - q_sigma).abs() >= 0.34 || (q_sigma == 0.0 && cur_b != 0.0))
            {
                let _ = sub_blur_sig.try_set(q_sigma);
            }
            if !active {
                let _ = sub_blur_sig.try_set(0.0);
                if want_open {
                    let _ = sub_alpha_sig.try_set(1.0);
                    let _ = sub_settled_open.try_set(true);
                } else {
                    let _ = sub_alpha_sig.try_set(0.0);
                    let _ = sub_h_sig.try_set(0.0);
                    let _ = sub_settled_open.try_set(false);
                    let _ = sub_visible.try_set(false);
                }
            }
            active
        });
    };

    let first_open = stored(true);
    effect(move || {
        let open = is_open.get();
        untracked(|| {
            if first_open.get() {
                first_open.replace(false);
                chevron_rot.set(if open { 90.0 } else { 0.0 });
                if open {
                    let h = measured_sub_h.get();
                    let _ = sub_h_ch.try_with(|c| c.snap(h));
                    let _ = sub_p_ch.try_with(|c| c.snap(1.0));
                    sub_h_sig.set(h);
                    sub_alpha_sig.set(1.0);
                    sub_blur_sig.set(0.0);
                    sub_visible.set(true);
                    sub_settled_open.set(true);
                }
                return;
            }
            // Smoothly rotate `>` -> `⌄` (`0° -> +90°`) on expand, back to `0°` on collapse.
            let target_rot = if open { 90.0 } else { 0.0 };
            if reduce_motion() {
                sub_driver.stop();
                chevron_rot.set(target_rot);
                if open {
                    let h = measured_sub_h.get();
                    let _ = sub_h_ch.try_with(|c| c.snap(h));
                    let _ = sub_p_ch.try_with(|c| c.snap(1.0));
                    sub_h_sig.set(h);
                    sub_alpha_sig.set(1.0);
                    sub_blur_sig.set(0.0);
                    sub_visible.set(true);
                    sub_settled_open.set(true);
                } else {
                    let _ = sub_h_ch.try_with(|c| c.snap(0.0));
                    let _ = sub_p_ch.try_with(|c| c.snap(0.0));
                    sub_h_sig.set(0.0);
                    sub_alpha_sig.set(0.0);
                    sub_blur_sig.set(0.0);
                    sub_settled_open.set(false);
                    sub_visible.set(false);
                }
                return;
            }
            let rot_s = if open {
                MotionTokens::submenu_arrow_enter()
            } else {
                MotionTokens::submenu_arrow_exit()
            };
            let _ = chevron_rot.spring(target_rot, rot_s);

            if open {
                let target_h = measured_sub_h.get();
                let spec = SpringSpec::folme(0.95, 0.35);
                sub_visible.set(true);
                sub_settled_open.set(false);
                let _ = sub_h_ch.try_with(|c| c.set_target(target_h, spec));
                let _ = sub_p_ch.try_with(|c| c.set_target(1.0, spec));
                drive_sub_spring();
            } else {
                let spec = SpringSpec::folme(0.95, 0.22);
                if sub_settled_open.get_untracked() {
                    let cur_h = measured_sub_h.get();
                    let _ = sub_h_ch.try_with(|c| c.snap(cur_h));
                    sub_h_sig.set(cur_h);
                }
                sub_settled_open.set(false);
                let _ = sub_h_ch.try_with(|c| c.set_target(0.0, spec));
                let _ = sub_p_ch.try_with(|c| c.set_target(0.0, spec));
                drive_sub_spring();
            }
        });
    });

    let press_ctrl = PressController::indication();

    let toggle = move || {
        if disabled.get_untracked() {
            return;
        }
        let next = !is_open.get_untracked();
        if let Some(c) = cascade {
            c.active_sub.set(if next { Some(sub_id) } else { None });
        } else {
            local_open.set(next);
        }
        cx.emit(DropdownMenuSubEvent::OpenChange(
            next,
            OpenChangeReason::TriggerPress,
        ));
    };

    let trigger_row = press_ctrl.bind(
        view()
            .test_id("dropdown-menu-sub-trigger")
            .relative()
            .w_full()
            .min_h(px(46.0))
            .flex_row()
            .items_center()
            .rounded(px(0.0))
            .overflow_hidden()
            .accessible(true)
            .role(AccessibilityRole::Menuitem)
            .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
            .on_mouse_enter(move |_: &MouseEvent| press_ctrl.hover_enter(!disabled.get_untracked()))
            .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
            .on_press_down(move |_: &PressEvent| press_ctrl.down(!disabled.get_untracked()))
            .on_press_up(move |_: &PressEvent| press_ctrl.up())
            .on_press(move |_: &PressEvent| toggle())
            .child(press_ctrl.indication_overlay())
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .child(props.trigger.place(|s| s)),
            )
            .child(
                // Keep trailing `20px` padding on an outer non-rotating wrapper and lock the
                // rotating child to exact `14×14` with `.origin_center()` so `>` rotates cleanly
                // in-place into a vertically centered `⌄` instead of swinging upward.
                view()
                    .pr(px(20.0))
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .child(
                        view()
                            .w(px(14.0))
                            .h(px(14.0))
                            .items_center()
                            .justify_center()
                            .origin_center()
                            .text_color(move || {
                                if disabled.get() {
                                    t.color(DISABLED_ON_SURFACE)
                                } else {
                                    t.color(ON_SURFACE_CONTAINER)
                                }
                            })
                            .bind_rotate(&chevron_rot)
                            .child(icon_view(t, || IconName::Next, || px(14.0))),
                    ),
            ),
    );

    // Keep `props.children` persistently attached (`ElKind::Children` placed once) inside a
    // flush spring-height container with real element-own Gaussian blur so expand & collapse
    // glide smoothly from `t = 0ms` with zero 240ms delay snap-cut.
    let sub_body = view()
        .test_id("dropdown-menu-sub-body")
        .w_full()
        .flex_col()
        .overflow_hidden()
        .style_when(move || !sub_visible.get(), |s| s.hidden())
        .style_when(
            move || sub_visible.get() && !sub_settled_open.get(),
            move |s| s.h(move || px(sub_h_sig.get().max(0.0))),
        )
        .pointer_events(move || {
            if !is_open.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .opacity(move || sub_alpha_sig.get())
        .style_with(move |s| apply_element_blur(s, sub_blur_sig.get()))
        .child(
            view()
                .w_full()
                .flex_col()
                .on_layout(move |b: &Bounds<Points>| {
                    let h = b.size.height.0;
                    if h > 8.0 && (measured_sub_h.get() - h).abs() > 0.75 {
                        measured_sub_h.replace(h);
                        if untracked(|| is_open.try_get()) == Some(true)
                            && untracked(|| sub_settled_open.try_get()) == Some(false)
                        {
                            let _ = sub_h_ch
                                .try_with(|c| c.set_target(h, SpringSpec::folme(0.95, 0.35)));
                            drive_sub_spring();
                        }
                    }
                })
                .child(
                    view()
                        .w_full()
                        .px(px(20.0))
                        .py(px(2.0))
                        .child(view().w_full().h(px(0.5)).bg(move || t.color(DIVIDER_LINE))),
                )
                .child(props.children),
        );

    view()
        .w_full()
        .flex_col()
        .overflow_hidden()
        .transition_opacity()
        .duration(200.0)
        .opacity(move || {
            if is_other_open.get() {
                0.38_f32
            } else {
                1.0_f32
            }
        })
        .child(trigger_row)
        .child(sub_body)
}

/// The props of [`DropdownMenuSubTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSubTriggerProps {
    /// Optional leading built-in icon.
    pub icon: Prop<Option<IconName>>,
    /// Disables opening the submenu.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Trigger label text or children.
    pub children: Prop<Children>,
}

/// Label row placed inside [`DropdownMenuSub`]'s `trigger` slot (chevron and click
/// handling live on [`DropdownMenuSub`] so clicks never get swallowed).
#[component]
pub fn DropdownMenuSubTrigger(
    props: DropdownMenuSubTriggerProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let disabled = props.disabled;
    let font_size = move || t.length(TEXT_BODY1);
    let fg = move || {
        if disabled.get() {
            t.color(DISABLED_ON_SURFACE)
        } else {
            t.color(ON_SURFACE_CONTAINER)
        }
    };

    view()
        .w_full()
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .pl(px(20.0))
        .pr(px(8.0))
        .py(px(12.0))
        .text_color(fg)
        .child(dynamic(move || {
            props
                .icon
                .get()
                .map(|name| icon_view(t, move || name.clone(), || px(16.0)))
        }))
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_row()
                .items_center()
                .children_each(props.children, move |child, _| {
                    if child.is_text() {
                        text("")
                            .text_size(font_size)
                            .line_height(move || line_height(font_size()))
                            .font_weight(medium(t))
                            .text_color(fg)
                            .child(child)
                            .into_element()
                    } else {
                        child.into_element()
                    }
                }),
        )
}
