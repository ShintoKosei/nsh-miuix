//! `Scaffold`: Miuix viewport-locked adaptive application shell that coordinates
//! `NavigationRail`, `TopAppBar` (docked or progressive-blur overlay),
//! `NavigationBar` / floating `GlassNavigationBar` (with native `Presence` spring
//! rise/drop across responsive breakpoints), `FloatingActionButton`,
//! `FloatingToolbar`, `Snackbar`, and a constrained (`flex-1 min-h-0`) main body.

use std::time::Duration;

use nsh_core::{
    TransformKind,
    element::{LayoutTransition, animated_value},
    prelude::*,
};

use crate::{
    foundation::motion::{EASE_DECELERATE, EASE_STANDARD, MotionTokens, Presence},
    theme::{
        semantic::{ON_SURFACE, SURFACE},
        theme,
    },
};

/// Live bounds of [`Scaffold`]'s right main content pane (`main_column`),
/// consumed by content-anchored [`crate::Dialog`], [`crate::Snackbar`], [`crate::Toaster`],
/// [`crate::TopAppBar`], and [`crate::ScrollArea`] so pages clear the floating glass sidebar
/// while sliding full-viewport underneath it (`AppContent.kt:338-412`).
#[derive(Clone, Copy)]
pub(crate) struct ScaffoldContentContext {
    pub left: Signal<f32>,
    pub width: Signal<f32>,
    pub bottom_clearance: Memo<f32>,
    /// Live bottom navigation bar clearance excluding FAB height (for `FloatingToolbar` `Bottom*`).
    pub bar_clearance: Memo<f32>,
    /// Left clearance inset (`262px` when floating glass sidebar overlays full-viewport content, else `0px`).
    pub overlay_start: Memo<f32>,
    /// True when unified `GlassNavigationRail` is driving `overlay_start` smoothly per frame
    /// (consumers MUST apply `overlay_start` directly without restarting `LayoutTransition` each frame).
    pub live_morph_active: Memo<bool>,
    /// Window X start of a visible collapsed centered top navigation capsule (`LocalTopAppBarCenterObstructionStart`),
    /// `None` when the rail is expanded or hidden.
    pub collapsed_capsule_start: Signal<Option<f32>>,
    /// Extra top clearance for floating search overlays below a collapsed centered top capsule (`AppContent.kt:267`).
    pub search_top: Signal<f32>,
    /// Live measured height of the active page's `TopAppBar` (for `FloatingToolbar` `Top*` safe clearance).
    pub top_bar_height: Signal<f32>,
    /// Owner token of the `TopAppBar` instance currently publishing `top_bar_height`.
    pub top_bar_owner: Stored<u64>,
    /// True when a docked (non-floating) bottom navigation bar is mounted and already consumes `safe_area().bottom`.
    pub docked_bottom_bar: Memo<bool>,
    /// True when the top app bar overlays the scrollable body content.
    pub overlay_top_bar: Memo<bool>,
}

/// Live fractional page index published by [`crate::TabDeck`] while dragging or springing across
/// top-level pages so [`crate::NavigationBar`] and [`crate::GlassNavigationRail`] indicators
/// track the gesture continuously (`AppContent.kt` `PagerState`).
#[derive(Clone, Copy)]
pub(crate) struct PagerProgressContext {
    pub progress: Signal<Option<f32>>,
    pub cancelled_tick: Signal<u64>,
}

/// Internal morph flag read by [`crate::NavigationRailItem`] during
/// `NavigationRail <-> TopNavigationCapsule` transitions.
#[derive(Clone, Copy)]
pub(crate) struct ScaffoldMorphContext {
    pub morphing_nav: Signal<bool>,
}

/// Live horizontal clearance override published by unified [`crate::GlassNavigationRail`]
/// so right-pane `TopAppBar` and `ScrollArea` smoothly track `262 * morph_progress`.
#[derive(Clone, Copy)]
pub(crate) struct ScaffoldRailInsetContext {
    pub live_overlay_start: Signal<Option<f32>>,
    pub collapsed_capsule_start: Signal<Option<f32>>,
    pub search_top: Signal<f32>,
}

/// Placement of the [`Scaffold`] floating action button (`FabPosition`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FabPosition {
    /// Bottom-start corner.
    Start,
    /// Bottom-center.
    Center,
    /// Bottom-end corner (`default`).
    #[default]
    End,
    /// Bottom-end corner overlaying edge padding.
    EndOverlay,
}

nsh_core::static_reactive!(FabPosition: FabPosition);

/// The props of [`Scaffold`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScaffoldProps {
    /// Optional top bar slot (`TopAppBar`).
    pub top_bar: Prop<Option<Slot>>,
    /// When `true`, floats `topBar` above the scrollable body so content blurs cleanly beneath it.
    #[prop(default)]
    pub overlay_top_bar: Prop<bool>,
    /// Optional leading side navigation rail (`NavigationRail`).
    pub navigation_rail: Prop<Option<Slot>>,
    /// Controls animated `Presence` visibility of `navigationRail` (`true` by default).
    #[prop(default = true)]
    pub show_navigation_rail: Prop<bool>,
    /// When `true` (OS4 Glass sidebar), floats `navigationRail` ABOVE a 100% full-viewport
    /// content layer (`AppContent.kt:338-412`) so page slides & dim scrims glide behind the glass.
    #[prop(default)]
    pub floating_navigation_rail: Prop<bool>,
    /// Optional centered top floating frosted glass capsule (`TopNavigationCapsule`) shown when desktop sidebar is hidden.
    pub top_capsule: Prop<Option<Slot>>,
    /// Controls animated `Presence` spring drop-down visibility of `topCapsule` (`false` by default).
    #[prop(default)]
    pub show_top_capsule: Prop<bool>,
    /// Optional unified single-container morphing [`crate::GlassNavigationRail`] slot spanning
    /// expanded floating left sidebar <-> collapsed centered top capsule across the full viewport.
    pub glass_rail: Prop<Option<Slot>>,
    /// Optional bottom navigation bar (`NavigationBar` / floating `GlassNavigationBar`).
    pub bottom_bar: Prop<Option<Slot>>,
    /// Controls animated `Presence` visibility of `bottomBar` (`true` by default).
    #[prop(default = true)]
    pub show_bottom_bar: Prop<bool>,
    /// When `true`, floats `bottomBar` over the bottom of the main column (for `GlassNavigationBar`).
    #[prop(default)]
    pub floating_bottom_bar: Prop<bool>,
    /// Optional floating action button (`FloatingActionButton`).
    pub floating_action_button: Prop<Option<Slot>>,
    /// Placement of `floatingActionButton` (`"end"` default, `"start"`, `"center"`, `"endOverlay"`).
    #[prop(default)]
    pub fab_position: Prop<FabPosition>,
    /// Optional floating toolbar overlay slot.
    pub floating_toolbar: Prop<Option<Slot>>,
    /// Optional snackbar host slot (`Snackbar` / `Toaster`).
    pub snackbar: Prop<Option<Slot>>,
    /// Main body content (e.g. a `ScrollArea` or `NavStack`).
    pub children: Prop<Children>,
}

/// Miuix viewport-locked adaptive application shell with native `Presence`
/// transitions for responsive `NavigationRail` and floating `GlassNavigationBar`.
#[component]
pub fn Scaffold(props: ScaffoldProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let overlay_top = props.overlay_top_bar;
    let floating_rail = props.floating_navigation_rail;
    let floating_bottom = props.floating_bottom_bar;
    let fab_pos = props.fab_position;
    let show_rail =
        computed(move || props.navigation_rail.get().is_some() && props.show_navigation_rail.get());
    let show_capsule =
        computed(move || props.top_capsule.get().is_some() && props.show_top_capsule.get());
    let show_bar =
        computed(move || props.bottom_bar.get().is_some() && props.show_bottom_bar.get());

    let shell_ref = element_ref();
    let rail_presence = Presence::with_springs(
        move || show_rail.get(),
        MotionTokens::rail_expand(),
        MotionTokens::rail_expand(),
    );
    let capsule_presence = Presence::with_springs(
        move || show_capsule.get(),
        MotionTokens::nav_bar_show_hide(),
        MotionTokens::nav_bar_show_hide(),
    );
    let bar_presence = Presence::with_springs(
        move || show_bar.get(),
        MotionTokens::nav_bar_show_hide(),
        MotionTokens::nav_bar_show_hide(),
    );

    let viewport_w = signal(window().width.0.max(360.0));
    let capsule_w = signal(440.0_f32);
    let rail_slot_w = signal(262.0_f32);

    // Legacy dual-slot morph state (`NavigationRail` <-> `TopNavigationCapsule`) with ZERO invented blur veils
    // (upstream `GlassNavigationRail.kt` applies NO content blur during rail morph).
    let morphing_nav = signal(false);
    let morph_gen = stored(0_u64);
    provide_context(ScaffoldMorphContext { morphing_nav });
    let live_overlay_start = signal(None::<f32>);
    let collapsed_capsule_start = signal(None::<f32>);
    let search_top = signal(0.0_f32);
    provide_context(ScaffoldRailInsetContext {
        live_overlay_start,
        collapsed_capsule_start,
        search_top,
    });

    let init_rail = show_rail.get_untracked();
    let init_cap = show_capsule.get_untracked();
    let rail_tx = animated_value(if init_rail { 0.0 } else { -262.0 });
    let rail_sx = animated_value(1.0);
    let rail_sy = animated_value(1.0);
    let rail_alpha = animated_value(if init_rail { 1.0 } else { 0.0 });

    let cap_tx = animated_value(0.0);
    let cap_ty = animated_value(if init_cap { 0.0 } else { -54.0 });
    let cap_sx = animated_value(if init_cap { 1.0 } else { 0.86 });
    let cap_sy = animated_value(if init_cap { 1.0 } else { 0.86 });
    let cap_alpha = animated_value(if init_cap { 1.0 } else { 0.0 });

    let nav_pair = computed(move || (show_rail.get(), show_capsule.get()));
    let prev_nav_pair = stored((init_rail, init_cap));
    effect(move || {
        let (now_rail, now_cap) = nav_pair.get();
        let (was_rail, was_cap) = prev_nav_pair.get();
        if (now_rail, now_cap) == (was_rail, was_cap) {
            return;
        }
        prev_nav_pair.replace((now_rail, now_cap));

        let animate = !reduce_motion();
        let vw = viewport_w.get_untracked().max(360.0);
        let cw = capsule_w.get_untracked().clamp(240.0, vw - 24.0);
        let rw = rail_slot_w.get_untracked().max(200.0);
        let cap_left = ((vw - cw) * 0.5).max(12.0);
        let delta_x = (cap_left - 12.0).max(0.0);

        untracked(|| {
            if animate && !floating_rail.get_untracked() && now_rail != was_rail {
                shell_ref.animate_layout(LayoutTransition::spring(MotionTokens::rail_expand()));
            }

            let is_collapse_morph = was_rail && !now_rail && now_cap;
            let is_expand_morph = was_cap && !now_cap && now_rail;

            if !animate {
                morphing_nav.set(false);
                rail_tx.set(if now_rail { 0.0 } else { -rw });
                rail_sx.set(1.0);
                rail_sy.set(1.0);
                rail_alpha.set(if now_rail { 1.0 } else { 0.0 });
                cap_tx.set(0.0);
                cap_ty.set(if now_cap { 0.0 } else { -54.0 });
                cap_sx.set(1.0);
                cap_sy.set(1.0);
                cap_alpha.set(if now_cap { 1.0 } else { 0.0 });
                return;
            }

            if is_collapse_morph {
                let token = morph_gen.get().wrapping_add(1);
                morph_gen.replace(token);
                morphing_nav.set(true);

                let _ = rail_tx.spring(delta_x * 0.65, MotionTokens::rail_panel_x_collapse());
                let _ = rail_sx.timing(1.12, 260.0, EASE_STANDARD);
                let _ = rail_sy.spring(0.16, MotionTokens::rail_panel_h_collapse());
                let _ = rail_alpha.timing(0.0, 160.0, EASE_STANDARD);

                cap_tx.set(-delta_x * 0.62);
                cap_ty.set(6.0);
                cap_sx.set(0.68);
                cap_sy.set(1.45);
                cap_alpha.set(0.0);
                let _ = cap_tx.spring(0.0, MotionTokens::rail_panel_x_collapse());
                let _ = cap_ty.timing(0.0, 280.0, EASE_STANDARD);
                let _ = cap_sx.timing(1.0, 300.0, EASE_STANDARD);
                let _ = cap_sy.spring(1.0, MotionTokens::rail_panel_h_collapse());
                let _ = cap_alpha.timing(1.0, 180.0, EASE_DECELERATE);

                set_timeout(Duration::from_millis(340), move || {
                    if morph_gen.get() == token {
                        morphing_nav.set(false);
                    }
                });
            } else if is_expand_morph {
                let token = morph_gen.get().wrapping_add(1);
                morph_gen.replace(token);
                morphing_nav.set(true);

                let _ = cap_tx.timing(-delta_x * 0.62, 280.0, EASE_STANDARD);
                let _ = cap_ty.timing(10.0, 280.0, EASE_STANDARD);
                let _ = cap_sx.timing(0.68, 280.0, EASE_STANDARD);
                let _ = cap_sy.spring(1.50, MotionTokens::rail_panel_h_expand());
                let _ = cap_alpha.timing(0.0, 150.0, EASE_STANDARD);

                rail_tx.set(delta_x * 0.55);
                rail_sx.set(1.12);
                rail_sy.set(0.22);
                rail_alpha.set(0.0);
                let _ = rail_tx.timing(0.0, 300.0, EASE_STANDARD);
                let _ = rail_sx.timing(1.0, 300.0, EASE_STANDARD);
                let _ = rail_sy.spring(1.0, MotionTokens::rail_panel_h_expand());
                let _ = rail_alpha.timing(1.0, 180.0, EASE_DECELERATE);

                set_timeout(Duration::from_millis(340), move || {
                    if morph_gen.get() == token {
                        morphing_nav.set(false);
                    }
                });
            } else {
                morphing_nav.set(false);
                if now_rail != was_rail {
                    let s = MotionTokens::rail_expand();
                    rail_sx.set(1.0);
                    rail_sy.set(1.0);
                    if now_rail {
                        rail_tx.set(-rw);
                        rail_alpha.set(0.0);
                        let _ = rail_tx.spring(0.0, s);
                        let _ = rail_alpha.spring(1.0, s);
                    } else {
                        let _ = rail_tx.spring(-rw, s);
                        let _ = rail_alpha.spring(0.0, s);
                    }
                }
                if now_cap != was_cap {
                    let s = MotionTokens::nav_bar_show_hide();
                    cap_tx.set(0.0);
                    if now_cap {
                        cap_ty.set(-54.0);
                        cap_sx.set(0.86);
                        cap_sy.set(0.86);
                        cap_alpha.set(0.0);
                        let _ = cap_ty.spring(0.0, s);
                        let _ = cap_sx.spring(1.0, s);
                        let _ = cap_sy.spring(1.0, s);
                        let _ = cap_alpha.spring(1.0, s);
                    } else {
                        let _ = cap_ty.spring(-54.0, s);
                        let _ = cap_sx.spring(0.86, s);
                        let _ = cap_sy.spring(0.86, s);
                        let _ = cap_alpha.spring(0.0, s);
                    }
                }
            }
        });
    });

    // Exact `GlassNavigationBar.kt:278`: `0.60 -> 1.0` scale + alpha spring (zero translateY).
    let bar_scale = bar_presence.progress.interpolate(&[0.0, 1.0], &[0.60, 1.0]);
    let bar_slide_y = bar_presence.progress.interpolate(&[0.0, 1.0], &[34.0, 0.0]);
    let bar_opacity = bar_presence.progress.interpolate(&[0.0, 1.0], &[0.0, 1.0]);

    let overlay_start = computed(move || {
        if let Some(live) = live_overlay_start.get() {
            live
        } else if floating_rail.get() && show_rail.get() {
            rail_slot_w.get()
        } else {
            0.0_f32
        }
    });

    let outer_col_x = signal(0.0_f32);
    let content_left = signal(overlay_start.get_untracked());
    let content_w = signal((window().width.0 - overlay_start.get_untracked()).max(360.0));
    let bar_h = signal(0.0_f32);
    let fab_h = signal(0.0_f32);
    let bar_clearance = computed(move || if show_bar.get() { bar_h.get() } else { 0.0 });
    let docked_bottom_bar = computed(move || show_bar.get() && !floating_bottom.get());
    let overlay_top_bar = computed(move || overlay_top.get());
    // Exact `Scaffold.kt:265-273, 313-330`: live-measured clearance above bottom bar + FAB + safe area.
    let bottom_clearance = computed(move || {
        let b = bar_clearance.get();
        let sa_b = safe_area().bottom.0;
        let base_b = if b > 4.0 { b } else { sa_b };
        if fab_h.get() > 4.0 {
            if fab_pos.get() == FabPosition::EndOverlay {
                base_b.max(fab_h.get() + 16.0 + sa_b)
            } else {
                base_b + fab_h.get() + 12.0
            }
        } else {
            base_b
        }
    });
    let live_morph_active = computed(move || live_overlay_start.get().is_some());
    let top_bar_height = signal(0.0_f32);
    let top_bar_owner = stored(0_u64);
    provide_context(PagerProgressContext {
        progress: signal(None),
        cancelled_tick: signal(0),
    });
    provide_context(ScaffoldContentContext {
        left: content_left,
        width: content_w,
        bottom_clearance,
        bar_clearance,
        overlay_start,
        live_morph_active,
        collapsed_capsule_start,
        search_top,
        top_bar_height,
        top_bar_owner,
        docked_bottom_bar,
        overlay_top_bar,
    });

    let fab_ref = element_ref();
    let fab_layout_key = computed(move || (fab_pos.get(), show_bar.get()));
    let first_fab_layout = stored(true);
    effect(move || {
        let _ = fab_layout_key.get();
        if first_fab_layout.get() {
            first_fab_layout.replace(false);
            return;
        }
        if !reduce_motion() {
            fab_ref.animate_layout(LayoutTransition::spring(MotionTokens::nav_bar_show_hide()));
        }
    });

    let fab_bottom = move || {
        let sa_b = safe_area().bottom.0;
        if fab_pos.get() == FabPosition::EndOverlay {
            return px(16.0 + sa_b);
        }
        if show_bar.get() && bar_h.get() > 4.0 {
            px(bar_h.get() + 12.0)
        } else {
            px(16.0 + sa_b)
        }
    };

    let fab_layer = view()
        .element_ref(&fab_ref)
        .absolute()
        .left(move || {
            let ls = if overlay_start.get() <= 0.5 {
                safe_area().left.0
            } else {
                0.0
            };
            px(12.0 + ls)
        })
        .right(move || px(12.0 + safe_area().right.0))
        .bottom(fab_bottom)
        .flex_row()
        .justify_end()
        .style_when(
            move || fab_pos.get() == FabPosition::Start,
            |s| s.justify_start(),
        )
        .style_when(
            move || fab_pos.get() == FabPosition::Center,
            |s| s.justify_center(),
        )
        .pointer_events(PointerEvents::BoxNone)
        .child(
            view()
                .pointer_events(PointerEvents::Auto)
                .on_layout(move |b: &Bounds<Points>| {
                    if (fab_h.get_untracked() - b.size.height.0).abs() > 0.5 {
                        fab_h.set(b.size.height.0);
                    }
                })
                .child(props.floating_action_button.place(|s| s)),
        );

    let toolbar_layer = view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::BoxNone)
        .child(props.floating_toolbar.place(|s| {
            s.absolute()
                .inset_0()
                .pointer_events(PointerEvents::BoxNone)
        }));

    let docked_top = when(
        move || !overlay_top.get(),
        move || {
            view()
                .w_full()
                .flex_shrink_0()
                .child(props.top_bar.place(|s| s))
        },
    );

    let overlaid_top = when(
        move || overlay_top.get(),
        move || {
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .pointer_events(PointerEvents::BoxNone)
                .child(
                    view()
                        .w_full()
                        .pointer_events(PointerEvents::Auto)
                        .child(props.top_bar.place(|s| s)),
                )
        },
    );

    let docked_bottom = when(
        move || !floating_bottom.get() && bar_presence.mounted.get(),
        move || {
            view()
                .w_full()
                .flex_shrink_0()
                .on_layout(move |b: &Bounds<Points>| {
                    if (bar_h.get_untracked() - b.size.height.0).abs() > 0.5 {
                        bar_h.set(b.size.height.0);
                    }
                })
                .pointer_events(move || {
                    if bar_presence.closing.get() {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    }
                })
                .bind_translate_y(&bar_slide_y)
                .bind_opacity(&bar_opacity)
                .child(props.bottom_bar.place(|s| s))
        },
    );

    // Exact `GlassNavigationBar.kt:278` spring scale(0.6 -> 1.0) + opacity(0 -> 1.0), no translateY.
    // Engine boundary (`nsh-core 0.8.1`): `NAV_HIDE_BLUR_DP = 18.dp` animated exit blur is
    // omitted because `AnimatedValue` cannot drive `Styled::blur` per frame.
    let overlaid_bottom = when(
        move || floating_bottom.get() && bar_presence.mounted.get(),
        move || {
            view()
                .absolute()
                .bottom(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .pointer_events(move || {
                    if bar_presence.closing.get() {
                        PointerEvents::None
                    } else {
                        PointerEvents::BoxNone
                    }
                })
                .on_layout(move |b: &Bounds<Points>| {
                    if (bar_h.get_untracked() - b.size.height.0).abs() > 0.5 {
                        bar_h.set(b.size.height.0);
                    }
                })
                .bind_scale(&bar_scale)
                .bind_opacity(&bar_opacity)
                .child(props.bottom_bar.place(|s| s))
        },
    );

    // Centered top floating frosted glass capsule (`GlassNavigationRail.kt:371`: `top = 4dp`)
    // with diagonal cross-space morph + GPU Gaussian blur veil.
    let top_capsule_layer = when(
        move || capsule_presence.mounted.get(),
        move || {
            view()
                .absolute()
                .top(move || px(4.0 + safe_area().top.0))
                .left(px(0.0))
                .right(px(0.0))
                .items_center()
                .pointer_events(move || {
                    if capsule_presence.closing.get() {
                        PointerEvents::None
                    } else {
                        PointerEvents::BoxNone
                    }
                })
                .child(
                    view()
                        .relative()
                        .origin_top()
                        .on_layout(move |b: &Bounds<Points>| {
                            if b.size.width.0 > 80.0
                                && (capsule_w.get_untracked() - b.size.width.0).abs() > 1.0
                            {
                                capsule_w.set(b.size.width.0);
                            }
                        })
                        .bind_translate_x(&cap_tx)
                        .bind_translate_y(&cap_ty)
                        .bind_transform(TransformKind::ScaleX, &cap_sx)
                        .bind_transform(TransformKind::ScaleY, &cap_sy)
                        .bind_opacity(&cap_alpha)
                        .child(props.top_capsule.place(|s| s)),
                )
        },
    );

    let rail_panel = move || {
        view()
            .absolute()
            .top(px(0.0))
            .bottom(px(0.0))
            .left(px(0.0))
            .w(move || px(rail_slot_w.get()))
            .flex_shrink_0()
            .flex_row()
            .items_stretch()
            .origin_top()
            .on_layout(move |b: &Bounds<Points>| {
                if show_rail.get_untracked()
                    && b.size.width.0 > 60.0
                    && (rail_slot_w.get_untracked() - b.size.width.0).abs() > 1.0
                {
                    rail_slot_w.set(b.size.width.0);
                }
            })
            .pointer_events(move || {
                if rail_presence.closing.get() {
                    PointerEvents::None
                } else {
                    PointerEvents::Auto
                }
            })
            .bind_translate_x(&rail_tx)
            .bind_transform(TransformKind::ScaleX, &rail_sx)
            .bind_transform(TransformKind::ScaleY, &rail_sy)
            .bind_opacity(&rail_alpha)
            .child(props.navigation_rail.place(|s| s))
    };

    // Single persistent `Scaffold` tree (never remounts `props.children` when toggling
    // `Sidebar Style` between floating OS4 Glass and docked Original):
    // - Docked Original rail takes width in `scaffold-rail-slot`;
    // - Floating OS4 Glass rail collapses `scaffold-rail-slot` to 0px so `props.children`
    //   (`NavStack` & pages) renders 100% full-viewport underneath the frosted glass sidebar,
    //   while `scaffold-main-content` tracks the visible right pane (`left = overlay_start`).
    view()
        .element_ref(&shell_ref)
        .relative()
        .w_full()
        .h_full()
        .flex_1()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .flex_row()
        .overflow_hidden()
        .bg(move || t.color(SURFACE))
        .text_color(move || t.color(ON_SURFACE))
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 1.0 {
                viewport_w.set(b.size.width.0);
            }
        })
        .child(
            view()
                .test_id("scaffold-rail-slot")
                .relative()
                .h_full()
                .flex_shrink_0()
                .overflow_hidden()
                .w(move || {
                    if !floating_rail.get() && show_rail.get() {
                        px(rail_slot_w.get())
                    } else {
                        px(0.0)
                    }
                })
                .child(when(
                    move || !floating_rail.get() && rail_presence.mounted.get(),
                    rail_panel,
                )),
        )
        .child(
            view()
                .relative()
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .h_full()
                .flex_col()
                .overflow_hidden()
                .on_layout(move |b: &Bounds<Points>| {
                    outer_col_x.set(b.origin.x.0);
                    content_left.set(b.origin.x.0 + overlay_start.get_untracked());
                })
                .child(docked_top)
                .child(
                    view()
                        .flex_1()
                        .min_h(px(0.0))
                        .min_w(px(0.0))
                        .flex_col()
                        .overflow_hidden()
                        .child(props.children),
                )
                .child(docked_bottom)
                .child(overlaid_top)
                // Z-order: floating bottom bar sits BELOW `scaffold-main-content` so
                // `FloatingToolbar`, `FAB` (`EndOverlay`), and `Snackbar` render cleanly on top.
                .child(overlaid_bottom)
                .child(
                    view()
                        .test_id("scaffold-main-content")
                        .absolute()
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .left(move || px(overlay_start.get()))
                        .right(px(0.0))
                        .pointer_events(PointerEvents::BoxNone)
                        .on_layout(move |b: &Bounds<Points>| {
                            // `b.origin.x` is parent-relative (`0` in docked mode, `overlay_start`
                            // in floating mode); add `outer_col_x` to recover exact window X.
                            content_left.set(outer_col_x.get_untracked() + b.origin.x.0);
                            if b.size.width.0 > 1.0 {
                                content_w.set(b.size.width.0);
                            }
                        })
                        .child(toolbar_layer)
                        .child(fab_layer)
                        .child(
                            props
                                .snackbar
                                .place(|s| s.pointer_events(PointerEvents::BoxNone)),
                        ),
                ),
        )
        .child(when(
            move || floating_rail.get() && rail_presence.mounted.get(),
            rail_panel,
        ))
        .child(top_capsule_layer)
        .child(
            view()
                .absolute()
                .inset_0()
                .pointer_events(PointerEvents::BoxNone)
                .child(props.glass_rail.place(|s| {
                    s.absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::BoxNone)
                })),
        )
}
