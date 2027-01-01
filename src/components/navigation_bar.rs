//! `NavigationBar` and `NavigationBarItem`: Miuix docked `NavigationBar`,
//! `FloatingNavigationBar`, and OS4 frosted capsule `GlassNavigationBar`
//! (with unified `GlassDragPill` dual-edge horizontal liquid drag-scrub,
//! lockstep `trailing_action` spring contraction (`folme(1.0, 0.30)`),
//! `ScaffoldContentContext.overlay_start` clearance, specular rim border,
//! soft float shadow, and optional badges), aligned 1:1 with `NavigationBar.kt`,
//! `GlassNavigationBar.kt`, and `GlassNavigationIndicator.kt`.

use std::{
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

use nsh_base::button as base_button;
use nsh_core::{PanActivation, element::animated_value, prelude::*};

use crate::{
    components::{
        nav_transition::HorizontalLockGuard,
        scaffold::{PagerProgressContext, ScaffoldContentContext},
    },
    foundation::{
        drag_pill::{DragSlot, GlassDragPill, glass_nav_indicator_fill},
        icon::{IconName, icon_view, provide_text_color},
        motion::{EASE_NAV_CONTENT, FrameDriver, SpringChannel, SpringSpec},
        press::PressController,
        typography::{bold, line_height, medium},
    },
    theme::{
        semantic::{
            DIVIDER_LINE, GLASS_EDGE_STROKE, GLASS_NAV_BAR_BACKGROUND, ON_SURFACE,
            ON_SURFACE_CONTAINER, PRIMARY, RADIUS_FULL, SURFACE, SURFACE_CONTAINER, TEXT_FOOTNOTE2,
        },
        theme,
    },
    tokens,
};

static NEXT_NAV_ITEM_ID: AtomicU64 = AtomicU64::new(1);

tokens! {
    /// Docked NavigationBar background fill (`surface`).
    NAV_BAR_BACKGROUND: Color = "nav-bar-background" => |t| t.color(SURFACE),
    /// Floating original NavigationBar capsule fill (`surface-container`).
    NAV_BAR_FLOATING_BACKGROUND: Color = "nav-bar-floating-background" => |t| t.color(SURFACE_CONTAINER),
    /// NavigationBar top divider color (`divider-line`).
    NAV_BAR_DIVIDER: Color = "nav-bar-divider" => |t| t.color(DIVIDER_LINE),
    /// NavigationBarItem foreground (`on-surface-container`).
    NAV_BAR_FOREGROUND: Color = "nav-bar-foreground" => |t| t.color(ON_SURFACE_CONTAINER),
    /// Docked NavigationBar height (`64px`, exact `NavigationBar.kt`).
    NAV_BAR_HEIGHT: Length = "nav-bar-height" => |t| t.px(64.0),
    /// Floating GlassNavigationBar height (`54px`, exact `GlassNavigationBarDefaults.Height`).
    GLASS_NAV_BAR_HEIGHT: Length = "glass-nav-bar-height" => |t| t.px(54.0),
}

/// Label visibility mode for [`NavigationBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NavigationBarDisplayMode {
    /// Shows both icon and label on every item.
    #[default]
    IconAndText,
    /// Shows icons only.
    IconOnly,
    /// Shows label only for the selected item.
    IconWithSelectedLabel,
}

nsh_core::static_reactive!(NavigationBarDisplayMode: NavigationBarDisplayMode);

#[derive(Clone)]
struct NavItemMeta {
    id: u64,
    disabled: bool,
    on_select: Rc<dyn Fn()>,
}

#[derive(Clone, Copy)]
struct NavBarContext {
    floating: Memo<bool>,
    glass: Memo<bool>,
    display_mode: Memo<NavigationBarDisplayMode>,
    drag_pill: GlassDragPill,
    items_meta: Stored<Vec<NavItemMeta>>,
}

/// The props of [`NavigationBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationBarProps {
    /// Renders as a floating capsule above the bottom edge (`false` = docked full-width bar).
    #[prop(default)]
    pub floating: Prop<bool>,
    /// Enables OS4 frosted `GlassNavigationBar` style when `floating` is `true` (`true` by default).
    #[prop(default = true)]
    pub glass: Prop<bool>,
    /// Draws a hairline top divider in docked mode (`true` by default).
    #[prop(default = true)]
    pub show_divider: Prop<bool>,
    /// Controls icon/label display (`"iconAndText"`, `"iconOnly"`, `"iconWithSelectedLabel"`).
    #[prop(default)]
    pub display_mode: Prop<NavigationBarDisplayMode>,
    /// Horizontal alignment when floating (`"center"` default, `"start"`, `"end"`).
    #[prop(default)]
    pub floating_align: Prop<Align>,
    /// Optional maximum outer row width in floating mode (e.g. `480` on `GlassPage`).
    pub max_width: Prop<Option<f32>>,
    /// Optional maximum width of the navigation capsule itself, excluding `trailingAction`
    /// (`GlassNavigationBarDefaults.MaxWidth`).
    pub capsule_max_width: Prop<Option<f32>>,
    /// Smoothly animates [`Self::trailing_action`] in/out (`folme(1.0, 0.30)`) while contracting
    /// and expanding the left glass capsule width in lockstep (`true` by default).
    #[prop(default = true)]
    pub show_trailing_action: Prop<bool>,
    /// Optional trailing floating action slot beside the glass capsule (e.g. Search button).
    pub trailing_action: Prop<Option<Slot>>,
    /// `NavigationBarItem` children distributed evenly across the bar.
    pub children: Prop<Children>,
}

/// Miuix docked or floating OS4 glass bottom navigation bar with unified
/// dual-edge horizontal liquid drag-scrub and lockstep trailing action spring.
#[component]
pub fn NavigationBar(props: NavigationBarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let content_ctx = use_context::<ScaffoldContentContext>();
    let floating = computed(move || props.floating.get());
    let glass = computed(move || props.glass.get());
    let display_mode = computed(move || props.display_mode.get());
    let floating_align = props.floating_align;
    let max_width = props.max_width;
    let capsule_max_width = props.capsule_max_width;
    let show_trailing = props.show_trailing_action;
    let trailing_action = props.trailing_action;
    let has_trailing = computed(move || trailing_action.get().is_some());

    let drag_pill = GlassDragPill::new(48.0);
    let hlock = HorizontalLockGuard::new();
    let items_meta = stored(Vec::<NavItemMeta>::new());
    let pager_progress = use_context::<PagerProgressContext>();
    if let Some(pager) = pager_progress {
        effect(move || {
            let pos = pager.progress.get();
            if !(floating.get_untracked() && glass.get_untracked())
                || drag_pill.dragging.get_untracked()
            {
                return;
            }
            if let Some(p) = pos {
                untracked(|| drag_pill.set_fractional_index(p));
            }
        });
        let last_cancel = stored(0_u64);
        effect(move || {
            let tick = pager.cancelled_tick.get();
            if tick == last_cancel.get() {
                return;
            }
            last_cancel.replace(tick);
            if floating.get_untracked()
                && glass.get_untracked()
                && !drag_pill.dragging.get_untracked()
            {
                untracked(|| drag_pill.resync_settled());
            }
        });
    }

    provide_context(NavBarContext {
        floating,
        glass,
        display_mode,
        drag_pill,
        items_meta,
    });

    // Lockstep trailing action spring (`GlassNavigationBar.kt`: `folme(1.0, 0.30)`):
    // contracts/expands the trailing `54px + 12px` slot simultaneously with the left capsule!
    let init_trail = if has_trailing.get_untracked() && show_trailing.get_untracked() {
        1.0_f32
    } else {
        0.0_f32
    };
    let trail_spring = stored(SpringChannel::settled(init_trail).with_threshold(0.002));
    let trail_driver = FrameDriver::new();
    let trail_f = signal(init_trail);

    let trail_memo = computed(move || has_trailing.get() && floating.get() && show_trailing.get());
    let first_trail = stored(true);
    effect(move || {
        let on = trail_memo.get();
        let target = if on { 1.0_f32 } else { 0.0_f32 };
        untracked(|| {
            if first_trail.get() {
                first_trail.replace(false);
                trail_spring.with(|s| s.snap(target));
                trail_f.set(target);
                return;
            }
            if reduce_motion() {
                trail_driver.stop();
                trail_spring.with(|s| s.snap(target));
                trail_f.set(target);
            } else {
                trail_spring.with(|s| s.set_target(target, SpringSpec::folme(1.0, 0.30)));
                trail_driver.start(move |dt| {
                    let (v, moving) = trail_spring.with(|s| {
                        let m = s.step(dt);
                        (s.value.clamp(0.0, 1.05), m)
                    });
                    trail_f.set(v);
                    moving
                });
            }
        });
    });

    // Exact `GlassShadows.Float` (`GlassShadow.kt:32, 52`): soft 0-offset 24dp halo (`5%` light).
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

    // Zero-Taffy-relayout 3-piece GPU compositor liquid capsule (`GlassNavigationBar.kt`).
    let sliding_pill = drag_pill.render_gpu_pill(
        3.0,
        Some("glass-nav-bar-indicator"),
        move || floating.get() && glass.get(),
        move || glass_nav_indicator_fill(t, drag_pill.pressed.get() || drag_pill.dragging.get()),
    );

    let rail_inset = move || {
        if floating.get() {
            content_ctx.map_or(0.0, |c| c.overlay_start.get())
        } else {
            0.0
        }
    };

    let capsule_rim = view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .rounded(move || {
            if floating.get() {
                t.length(RADIUS_FULL)
            } else {
                px(0.0)
            }
        })
        .style_when(
            move || floating.get() && glass.get() && t.is_os4(),
            move |s| {
                s.border(px(0.8))
                    .border_color(move || t.color(GLASS_EDGE_STROKE))
            },
        )
        .style_when(
            move || floating.get() && !(glass.get() && t.is_os4()),
            move |s| {
                s.border(px(0.75))
                    .border_color(move || t.color(NAV_BAR_DIVIDER))
            },
        );

    let bar_w_stored = stored(0.0_f32);
    let sync_bar_slots = move |w: f32, force_snap: bool| {
        if !(floating.get_untracked() && glass.get_untracked()) || w <= 20.0 {
            return;
        }
        let items: Vec<(u64, bool)> =
            items_meta.with(|list| list.iter().map(|m| (m.id, m.disabled)).collect());
        drag_pill.sync_equal_slots(w, &items, force_snap);
    };
    effect(move || {
        let on = floating.get() && glass.get();
        if on {
            let w = bar_w_stored.get();
            if w > 20.0 {
                untracked(|| sync_bar_slots(w, false));
            }
        }
    });

    let capsule = view()
        .test_id("glass-nav-bar-capsule")
        .on_layout(move |b: &Bounds<Points>| {
            let w = b.size.width.0;
            if w > 20.0 && (bar_w_stored.get() - w).abs() > 0.25 {
                bar_w_stored.replace(w);
                // Never force-snap on runtime width resize (`trail_driver` search icon contraction
                // must retarget the active pill spring while preserving velocity!).
                sync_bar_slots(w, false);
            }
        })
        .relative()
        // Original `FloatingNavigationBar` (`floating && !glass`) wraps content so
        // `floating_align` (`Start`/`Center`/`End`) positions the capsule (`NavigationBar.kt:342`).
        .style_when(
            move || !floating.get() || glass.get(),
            |s| s.flex_1().min_w(px(0.0)),
        )
        .style_with(move |s| {
            if floating.get()
                && let Some(cmw) = capsule_max_width.get()
            {
                s.max_w(px(cmw))
            } else {
                s
            }
        })
        .min_h(move || {
            if floating.get() {
                t.length(GLASS_NAV_BAR_HEIGHT)
            } else {
                t.length(NAV_BAR_HEIGHT)
            }
        })
        // Exact `GlassNavigationBar.kt:155-163`: `content_inset = 8dp` L/R, `3dp` T/B
        // (indicator overhangs `5dp` each side -> exact concentric `3dp` inset on all 4 sides!).
        .px(move || {
            if floating.get() && glass.get() {
                px(8.0)
            } else if floating.get() {
                px(3.0)
            } else {
                px(0.0)
            }
        })
        .py(move || if floating.get() { px(3.0) } else { px(0.0) })
        .rounded(move || {
            if floating.get() {
                t.length(RADIUS_FULL)
            } else {
                px(0.0)
            }
        })
        .overflow_hidden()
        .bg(move || {
            if !floating.get() {
                AdaptiveColor::TRANSPARENT
            } else if glass.get() && t.is_os4() {
                crate::components::blur::ios_glass_tint(t.color(GLASS_NAV_BAR_BACKGROUND), 0.35)
            } else {
                t.color(NAV_BAR_FLOATING_BACKGROUND)
            }
        })
        .backdrop_material(nsh_core::BackdropMaterial::Thin)
        // Exact `PuredThinGlass` (`GlassMaterials.kt:15-29`): 20dp blur + luminous saturation lift
        // on Web/Desktop/Android; full 30pt `BackdropMaterial::Thin` on iOS (`visual.rs:337`).
        .style_when(
            move || floating.get() && glass.get() && t.is_os4() && !t.is_dark(),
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
            move || floating.get() && glass.get() && t.is_os4() && t.is_dark(),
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
            move || floating.get() && !t.is_dark(),
            move |s| s.shadow(capsule_shadow_light.clone()),
        )
        .style_when(
            move || floating.get() && t.is_dark(),
            move |s| s.shadow(capsule_shadow_dark.clone()),
        )
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(0.0))
        .pointer_events(PointerEvents::Auto)
        .on_touch(move |ev: &nsh_core::TouchEvent| {
            let fg_glass = floating.get_untracked() && glass.get_untracked();
            hlock.on_touch(ev.phase, fg_glass);
            if !fg_glass {
                return;
            }
            match ev.phase {
                nsh_core::TouchPhase::End => drag_pill.on_touch_end_without_drag(false),
                nsh_core::TouchPhase::Cancel => drag_pill.on_touch_end_without_drag(true),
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
                if floating.get_untracked() && glass.get_untracked() {
                    req.claim();
                }
            }),
        )
        .keep_touches(true)
        .on_responder_grant(move |ev: &ResponderEvent| {
            hlock.hold();
            let start_local_x = ev.location.x.0 - ev.gesture.delta.x.0;
            drag_pill.on_drag_start_local(start_local_x, ev.gesture.delta.x.0, Some(ev.page.x.0));
        })
        .on_responder_move(move |ev: &ResponderEvent| {
            drag_pill.on_drag_move_local(ev.gesture.delta.x.0);
        })
        .on_responder_release(move |ev: &ResponderEvent| {
            hlock.release();
            if let Some(dest_id) = drag_pill.on_drag_end_local(ev.gesture.delta.x.0, false) {
                let cb = items_meta.with(|list| {
                    list.iter()
                        .find(|m| m.id == dest_id)
                        .map(|m| m.on_select.clone())
                });
                if let Some(f) = cb {
                    f();
                }
            }
        })
        .on_responder_terminate(move |ev: &ResponderEvent| {
            hlock.release();
            let _ = drag_pill.on_drag_end_local(ev.gesture.delta.x.0, true);
        })
        .child(sliding_pill)
        .child(props.children)
        .child(capsule_rim);

    let trailing_slot = when(
        move || has_trailing.get() && floating.get(),
        move || {
            view()
                .test_id("nav-bar-trailing-action")
                .flex_shrink_0()
                .h(px(54.0))
                .w(move || px((54.0 * trail_f.get().clamp(0.0, 1.0)).max(0.0)))
                .ml(move || px((12.0 * trail_f.get().clamp(0.0, 1.0)).max(0.0)))
                .items_center()
                .justify_center()
                .pointer_events(move || {
                    if trail_f.get() > 0.15 {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .child(
                    view()
                        .w(px(54.0))
                        .h(px(54.0))
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .origin_center()
                        .scale(move || 0.25 + 0.75 * trail_f.get().clamp(0.0, 1.05))
                        .opacity(move || trail_f.get().clamp(0.0, 1.0))
                        .child(trailing_action.place(|s| s)),
                )
        },
    );

    view()
        .w_full()
        .flex_shrink_0()
        .flex_col()
        .pl(move || px(rail_inset()))
        .pointer_events(move || {
            if floating.get() {
                PointerEvents::BoxNone
            } else {
                PointerEvents::Auto
            }
        })
        .bg(move || {
            if floating.get() {
                AdaptiveColor::TRANSPARENT
            } else {
                t.color(NAV_BAR_BACKGROUND)
            }
        })
        .child(when(
            move || !floating.get() && props.show_divider.get(),
            move || {
                view()
                    .w_full()
                    .h(px(0.75))
                    .bg(move || t.color(NAV_BAR_DIVIDER))
            },
        ))
        .child(
            view()
                .w_full()
                // Exact `AppContent.kt:818-819` & `GlassNavigationBar.kt:339`: compact 16dp on narrow (<480), 24dp wide, 20dp bottom margin + safe_area().
                .pl(move || {
                    let base = if !floating.get() {
                        0.0
                    } else if window().width.0 < 480.0 {
                        16.0
                    } else {
                        24.0
                    };
                    let ls = if rail_inset() <= 0.5 {
                        safe_area().left.0
                    } else {
                        0.0
                    };
                    px(base + ls)
                })
                .pr(move || {
                    let base = if !floating.get() {
                        0.0
                    } else if window().width.0 < 480.0 {
                        16.0
                    } else {
                        24.0
                    };
                    px(base + safe_area().right.0)
                })
                .pb(move || {
                    let sa_b = safe_area().bottom.0;
                    if floating.get() {
                        px(20.0 + sa_b)
                    } else {
                        px(sa_b)
                    }
                })
                .pt(move || if floating.get() { px(4.0) } else { px(0.0) })
                .flex_row()
                .items_center()
                .justify_center()
                .style_when(
                    move || floating.get() && floating_align.get() == Align::Start,
                    |s| s.justify_start(),
                )
                .style_when(
                    move || floating.get() && floating_align.get() == Align::End,
                    |s| s.justify_end(),
                )
                .pointer_events(move || {
                    if floating.get() {
                        PointerEvents::BoxNone
                    } else {
                        PointerEvents::Auto
                    }
                })
                .child(
                    view()
                        .w_full()
                        .style_with(move |s| {
                            if let Some(mw) = max_width.get() {
                                s.max_w(px(mw))
                            } else {
                                s
                            }
                        })
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .style_when(
                            move || floating.get() && floating_align.get() == Align::Start,
                            |s| s.justify_start(),
                        )
                        .style_when(
                            move || floating.get() && floating_align.get() == Align::End,
                            |s| s.justify_end(),
                        )
                        .pointer_events(move || {
                            if floating.get() {
                                PointerEvents::BoxNone
                            } else {
                                PointerEvents::Auto
                            }
                        })
                        .child(capsule)
                        .child(trailing_slot),
                ),
        )
}

/// The props of [`NavigationBarItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationBarItemProps {
    /// Short destination label.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Built-in official Miuix symbol icon name shown above the label.
    pub icon: Prop<Option<IconName>>,
    /// Whether this tab is currently selected.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Disables activating this item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional notification badge rendered on the icon corner.
    pub badge: Prop<Option<Slot>>,
}

/// Events emitted by [`NavigationBarItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavigationBarItemEvent {
    /// Emitted when the tab is pressed.
    Press,
}

/// Single destination tab inside a [`NavigationBar`] (tracks the shared liquid
/// capsule indicator via `View::follow`).
#[component]
pub fn NavigationBarItem(
    props: NavigationBarItemProps,
    cx: Scope<NavigationBarItemEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let ctx = use_context::<NavBarContext>();
    let selected = props.selected;
    let disabled = props.disabled;
    let label = props.label;
    let icon = props.icon;
    let font_size = move || t.length(TEXT_FOOTNOTE2);
    let id = NEXT_NAV_ITEM_ID.fetch_add(1, Ordering::Relaxed);
    let press_ctrl = PressController::indication();
    let item_x = stored(0.0_f32);

    if let Some(c) = ctx {
        c.items_meta.with(|list| {
            list.push(NavItemMeta {
                id,
                disabled: disabled.get_untracked(),
                on_select: Rc::new(move || cx.emit(NavigationBarItemEvent::Press)),
            });
        });
    }

    // Cancel held press state immediately if the item becomes disabled.
    effect(move || {
        if disabled.get() {
            untracked(|| {
                press_ctrl.up();
                if let Some(c) = ctx {
                    c.drag_pill.on_slot_press_up();
                }
            });
        }
    });

    // Register with parent's unified `GlassDragPill` (never clear on deselect!).
    effect(move || {
        let is_sel = selected.get();
        if let Some(c) = ctx
            && is_sel
        {
            untracked(|| c.drag_pill.set_settled(id, false));
        }
    });
    cleanup(move || {
        if let Some(c) = ctx {
            c.items_meta.with(|list| list.retain(|m| m.id != id));
            c.drag_pill.remove_slot(id);
        }
    });

    let is_floating_glass = move || {
        ctx.map(|c| c.floating.get() && c.glass.get())
            .unwrap_or(false)
    };
    let is_floating = move || ctx.map(|c| c.floating.get()).unwrap_or(false);
    let show_label = move || {
        // Exact `NavigationBar.kt:412-456`: Original `FloatingNavigationBar` is icon-only (`28dp`).
        if is_floating() && !is_floating_glass() {
            return false;
        }
        let mode = ctx
            .map(|c| c.display_mode.get())
            .unwrap_or(NavigationBarDisplayMode::IconAndText);
        match mode {
            NavigationBarDisplayMode::IconAndText => true,
            NavigationBarDisplayMode::IconOnly => false,
            NavigationBarDisplayMode::IconWithSelectedLabel => selected.get(),
        }
    };

    // Exact `GlassNavigationBar.kt:232`: unselected items in floating glass bar have 1.0 alpha (no extra dimming).
    let content_alpha = animated_value(1.0);
    let sel_memo = computed(move || (selected.get(), is_floating_glass()));
    effect(move || {
        let (sel, fg_glass) = sel_memo.get();
        let target_alpha = if sel || fg_glass { 1.0 } else { 0.42 };
        untracked(|| {
            if reduce_motion() {
                content_alpha.set(target_alpha);
            } else {
                let _ = content_alpha.timing(target_alpha, 150.0, EASE_NAV_CONTENT);
            }
        });
    });

    // Exact `GlassNavigationBar.kt:176-202, 255`: Monet uses `primary` on selected tab,
    // non-Monet uses `onSurface` / `nav-bar-foreground`.
    let fg = move || {
        if selected.get() && t.is_monet() {
            t.color(PRIMARY)
        } else if is_floating_glass() {
            t.color(ON_SURFACE)
        } else {
            t.color(NAV_BAR_FOREGROUND)
        }
    };

    let icon_with_badge = view()
        .relative()
        .items_center()
        .justify_center()
        .child(dynamic(move || {
            let icon_px = if is_floating() && !is_floating_glass() {
                28.0
            } else if is_floating() {
                25.0
            } else {
                26.0
            };
            icon.get()
                .map(|name| icon_view(t, move || name.clone(), move || px(icon_px)))
        }))
        .child(
            view()
                .test_id("nav-bar-item-badge")
                .absolute()
                .top(px(-2.0))
                .right(px(-4.0))
                .pointer_events(PointerEvents::None)
                .child(props.badge.place(|s| s)),
        );

    let inner = view()
        .pointer_events(PointerEvents::None)
        .flex_col()
        .items_center()
        .justify_center()
        .gap(move || if is_floating() { px(1.0) } else { px(3.0) })
        .child(icon_with_badge)
        .child(when(show_label, move || {
            text(move || label.get())
                .text_size(font_size)
                .line_height(move || line_height(font_size()))
                .font_weight(medium(t))
                .style_when(
                    move || selected.get() && !is_floating_glass(),
                    move |s| s.font_weight(bold(t)),
                )
                .text_color(fg)
                .truncate()
        }));

    view()
        .style_when(
            move || !is_floating() || is_floating_glass(),
            |s| s.flex_1().min_w(px(0.0)),
        )
        .on_layout(move |b: &Bounds<Points>| {
            press_ctrl.record_layout(b);
            item_x.replace(b.origin.x.0);
            if let Some(c) = ctx
                && !(c.floating.get_untracked() && c.glass.get_untracked())
            {
                c.drag_pill.upsert_slot(DragSlot {
                    id,
                    x: b.origin.x.0,
                    w: b.size.width.0,
                    disabled: disabled.get_untracked(),
                });
            }
        })
        .on_touch(move |ev: &nsh_core::TouchEvent| {
            if ev.phase == nsh_core::TouchPhase::Start
                && is_floating_glass()
                && !disabled.get_untracked()
                && let Some(c) = ctx
                && let Some(p) = ev.points.first()
            {
                c.drag_pill
                    .on_touch_start(item_x.get() + p.location.x.0, p.page.x.0);
            }
        })
        .child(
            press_ctrl.bind(
                base_button()
                    .disabled(disabled)
                    .selected(selected)
                    .role(Some(AccessibilityRole::Tab))
                    .accessibility_label(move || Some(label.get()))
                    .on_mouse_enter(move |_: &MouseEvent| {
                        press_ctrl.hover_enter(!disabled.get_untracked() && !is_floating_glass());
                    })
                    .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
                    .on_press_down(move |_: &_| {
                        let enabled = !disabled.get_untracked();
                        if is_floating_glass() {
                            if enabled && let Some(c) = ctx {
                                c.drag_pill.on_slot_press_down(id);
                            }
                        } else {
                            press_ctrl.down(enabled);
                        }
                    })
                    .on_press_up(move |_: &_| {
                        press_ctrl.up();
                        if let Some(c) = ctx {
                            // Never clear active pointer anchor (`nsh-platform-web` fires `pressOut`
                            // right before `on_responder_grant` when crossing the 4px pan gate).
                            c.drag_pill.on_slot_press_up();
                        }
                    })
                    .on_press(move |_: &_| {
                        if let Some(c) = ctx
                            && (c.drag_pill.dragging.get_untracked()
                                || c.drag_pill.take_drag_claimed())
                        {
                            return;
                        }
                        cx.emit(NavigationBarItemEvent::Press);
                    })
                    .relative()
                    .style_when(
                        move || !is_floating() || is_floating_glass(),
                        |s| s.w_full(),
                    )
                    .h(move || if is_floating() { px(48.0) } else { px(64.0) })
                    .px(move || {
                        if is_floating() && !is_floating_glass() {
                            px(14.0)
                        } else {
                            px(4.0)
                        }
                    })
                    .rounded(move || {
                        if is_floating() {
                            t.length(RADIUS_FULL)
                        } else {
                            px(0.0)
                        }
                    })
                    .overflow_hidden()
                    .bg(AdaptiveColor::TRANSPARENT)
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .text_color(fg)
                    .bind_opacity(&content_alpha)
                    .child(press_ctrl.indication_overlay())
                    .child(inner),
            ),
        )
}
