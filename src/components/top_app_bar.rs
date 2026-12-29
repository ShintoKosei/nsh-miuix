//! `TopAppBar`: Miuix top navigation bar aligned 1:1 with `compose-miuix-ui/miuix`
//! `TopAppBar.kt` and `GlassTopAppBar.kt`:
//! - Connects directly to sibling [`crate::ScrollArea`] via Rust-side
//!   [`crate::ScrollSync`] with zero Rust→JS scroll bridge traffic.
//! - Single full-width GPU `backdrop_blur(28px)` + continuous vertical linear
//!   surface gradient (zero stepped seams, zero left-half clipping).
//! - Damped spring scroll smoothing (`folmeSpring(1.0, 0.14)`) + `180ms` idle
//!   half-collapse snap (`spring(1.0, 2500.0)`) + exact `1/3` mutually exclusive
//!   large-to-small title crossing.

use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use nsh_core::{
    element::{LayoutTransition, animated_value},
    prelude::*,
};

use crate::{
    components::{scaffold::ScaffoldContentContext, scroll_area::ScrollHeaderContext},
    foundation::{
        icon::provide_text_color,
        motion::{MotionTokens, NavTransitioningContext, PageActiveContext},
        responsive::is_wide_screen,
        typography::{line_height, medium},
    },
    theme::{
        semantic::{
            ON_SURFACE, ON_SURFACE_VARIANT_SUMMARY, SURFACE, TEXT_BODY2, TEXT_TITLE1, TEXT_TITLE3,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// TopAppBar solid background fill for Original style (`surface`).
    TOP_APP_BAR_BACKGROUND: Color = "top-app-bar-background" => |t| t.color(SURFACE),
    /// TopAppBar title text color (`on-surface`).
    TOP_APP_BAR_FOREGROUND: Color = "top-app-bar-foreground" => |t| t.color(ON_SURFACE),
    /// TopAppBar subtitle text color (`on-surface-variant-summary`).
    TOP_APP_BAR_SUBTITLE: Color = "top-app-bar-subtitle" => |t| t.color(ON_SURFACE_VARIANT_SUMMARY),
    /// TopAppBar collapsed row height (`52px`, exact `TopAppBarDefaults.CollapsedHeight`).
    TOP_APP_BAR_HEIGHT: Length = "top-app-bar-height" => |t| t.px(52.0),
}

/// Ambient context provided by [`TopAppBar`] so descendant [`crate::IconButton`]
/// action/navigation buttons automatically render OS4 floating frosted circular glass
/// capsules (`44×44`, `GlassIconButton.kt`) when page content scrolls underneath.
#[derive(Clone, Copy)]
pub(crate) struct TopAppBarGlassContext {
    pub(crate) glass: Memo<bool>,
    pub(crate) scrolled: Memo<bool>,
}

/// The props of [`TopAppBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TopAppBarProps {
    /// Title shown in the pinned 52px bar (and as the large title when `largeTitle` is omitted).
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Optional expanded large title text when `large` is `true` (defaults to `title`).
    pub large_title: Prop<Option<SharedString>>,
    /// Optional subtitle shown beneath the title.
    pub subtitle: Prop<Option<SharedString>>,
    /// Enables the Miuix collapsing large-title header that fades into the compact bar on scroll.
    #[prop(default)]
    pub large: Prop<bool>,
    /// Vertical scroll offset in points (optional when inside [`crate::ScrollSync`]).
    #[prop(default)]
    pub scroll_offset: Prop<f32>,
    /// Explicitly forces OS4 `GlassTopAppBar` (`true`) or `Original` (`false`); follows `ThemeStyle` when omitted.
    pub glass: Prop<Option<bool>>,
    /// Enables single-pass frosted backdrop blur (`true` by default).
    #[prop(default = true)]
    pub progressive_blur: Prop<bool>,
    /// Smoothly hides the centered compact title (e.g. when desktop `TopNavigationCapsule` occupies top center).
    #[prop(default)]
    pub hide_title: Prop<bool>,
    /// Renders a 100% transparent chromeless top bar (omits blur underlay, gradient, and solid
    /// surface fill while preserving `safe_area` / `overlay_start` alignment and navigation actions).
    #[prop(default)]
    pub chromeless: Prop<bool>,
    /// Leading navigation slot (e.g. back button).
    pub navigation: Prop<Option<Slot>>,
    /// Trailing actions slot (e.g. `IconButton`s with `Tooltip` / `DropdownMenu`).
    pub actions: Prop<Option<Slot>>,
    /// Controls alternate button slots (`None` replaces each slot independently when provided;
    /// `Some(false)` forces regular slots).
    pub show_alternate_buttons: Prop<Option<bool>>,
    /// Optional replacement leading navigation slot when `showAlternateButtons` is not `false`.
    pub alternate_navigation: Prop<Option<Slot>>,
    /// Optional replacement trailing actions slot when `showAlternateButtons` is not `false`.
    pub alternate_actions: Prop<Option<Slot>>,
    /// Optional bottom sub-toolbar slot (e.g. `SearchBar` or `TabRow`).
    pub bottom: Prop<Option<Slot>>,
}

static NEXT_TOP_BAR_ID: AtomicU64 = AtomicU64::new(1);

/// Miuix top app bar with single-pass full-width frosted blur, zero-bridge
/// [`crate::ScrollSync`] integration, damped spring collapse, and `1/3` title crossing.
#[component]
pub fn TopAppBar(props: TopAppBarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let my_bar_id = NEXT_TOP_BAR_ID.fetch_add(1, Ordering::Relaxed);
    let page_active_ctx = use_context::<PageActiveContext>();
    let nav_tx_ctx = use_context::<NavTransitioningContext>();
    provide_text_color();
    let t = theme();
    let title = props.title;
    let large_title = props.large_title;
    let subtitle = props.subtitle;
    let large = props.large;
    let scroll_offset = props.scroll_offset;
    let glass_prop = props.glass;
    let progressive_blur = props.progressive_blur;
    let hide_title = props.hide_title;
    let chromeless = props.chromeless;
    let effective_large = move || large.get() && !chromeless.get();
    let sync = use_context::<ScrollHeaderContext>();
    let scaffold_ctx = use_context::<ScaffoldContentContext>();
    let start_inset = move || scaffold_ctx.map_or(0.0, |c| c.overlay_start.get());
    let left_safe = move || {
        if start_inset() <= 0.5 {
            safe_area().left.0
        } else {
            0.0
        }
    };
    let right_safe = move || safe_area().right.0;

    let bar_inset_ref = element_ref();
    let inset_memo = computed(start_inset);
    let first_inset = stored(true);
    effect(move || {
        let _ = inset_memo.get();
        if first_inset.get() {
            first_inset.replace(false);
            return;
        }
        if !reduce_motion() && !scaffold_ctx.is_some_and(|c| c.live_morph_active.get_untracked()) {
            bar_inset_ref.animate_layout(LayoutTransition::spring(MotionTokens::rail_expand()));
        }
    });

    let is_glass = move || glass_prop.get().unwrap_or_else(|| t.is_os4());

    let effective_offset = move || {
        let prop_y = scroll_offset.get().max(0.0_f32);
        match sync {
            Some(ctx) => ctx.header_offset.get().max(prop_y),
            None => prop_y,
        }
    };

    let is_glass_memo = computed(is_glass);
    let is_scrolled_memo = computed(move || effective_offset() > 1.5);
    provide_context(TopAppBarGlassContext {
        glass: is_glass_memo,
        scrolled: is_scrolled_memo,
    });

    let raw_collapse = computed(move || (effective_offset() / 52.0_f32).clamp(0.0_f32, 1.0_f32));

    let init_frac = raw_collapse.get_untracked();
    let smooth_collapse = animated_value(init_frac);
    let settled_collapse = signal(init_frac);
    let large_ref = element_ref();
    let idle_gen = stored(0_u64);

    // Damped spring follower + 180ms idle half-collapse snap (`TopAppBar.kt:524`).
    let first_scroll = stored(true);
    effect(move || {
        let target = raw_collapse.get();
        let is_large = effective_large();
        if first_scroll.get() {
            first_scroll.replace(false);
            return;
        }
        let token = idle_gen.get().wrapping_add(1);
        idle_gen.replace(token);

        untracked(|| {
            if !is_large {
                smooth_collapse.set(1.0);
                settled_collapse.set(1.0);
                return;
            }
            if reduce_motion() {
                smooth_collapse.set(target);
                settled_collapse.set(target);
                return;
            }
            let follow_spring = MotionTokens::top_bar_scroll_follow();
            large_ref.animate_layout(LayoutTransition::spring(follow_spring));
            let _ = smooth_collapse.spring(target, follow_spring);
            settled_collapse.set(target);

            if target > 0.01 && target < 0.99 {
                let snap_to = if target < 0.5 { 0.0_f32 } else { 1.0_f32 };
                set_timeout(Duration::from_millis(180), move || {
                    if idle_gen.get() != token {
                        return;
                    }
                    let snap_spring = MotionTokens::top_bar_snap();
                    large_ref.animate_layout(LayoutTransition::spring(
                        MotionTokens::top_bar_scroll_follow(),
                    ));
                    let _ = smooth_collapse.spring(snap_to, snap_spring);
                    settled_collapse.set(snap_to);
                });
            }
        });
    });

    // Exact `TopAppBar.kt:728-788` 1/3 mutually exclusive crossing + zero-overlap top-capsule fade.
    let show_small = computed(move || {
        !hide_title.get() && (!effective_large() || settled_collapse.get() >= (1.0_f32 / 3.0_f32))
    });
    let init_small = show_small.get_untracked();
    let small_alpha = animated_value(if init_small { 1.0 } else { 0.0 });
    let small_ty = animated_value(if init_small { 0.0 } else { 20.0 });

    let first_small = stored(true);
    let was_capsule_covering = stored(hide_title.get_untracked());
    let title_reveal_gen = stored(0_u64);
    effect(move || {
        let visible = show_small.get();
        let capsule_covering = hide_title.get();
        let prev_covering = was_capsule_covering.get();
        was_capsule_covering.replace(capsule_covering);
        if first_small.get() {
            first_small.replace(false);
            return;
        }
        let token = title_reveal_gen.get().wrapping_add(1);
        title_reveal_gen.replace(token);
        untracked(|| {
            let target_alpha = if visible { 1.0 } else { 0.0 };
            let target_ty = if visible { 0.0 } else { 20.0 };
            if reduce_motion() {
                small_alpha.set(target_alpha);
                small_ty.set(target_ty);
            } else if !visible && capsule_covering {
                // Fast fade-out so the compact title clears immediately before TopNavigationCapsule arrives.
                let _ = small_alpha.timing(0.0, 90.0, Easing::EaseOut);
                let _ = small_ty.timing(-6.0, 90.0, Easing::EaseOut);
            } else if visible && prev_covering && !capsule_covering {
                // Brief 75ms clearance while TopNavigationCapsule retracts upward, preventing text overlap.
                small_alpha.set(0.0);
                small_ty.set(8.0);
                set_timeout(Duration::from_millis(75), move || {
                    if title_reveal_gen.get() != token {
                        return;
                    }
                    let spring = MotionTokens::top_bar_small_title_show();
                    let _ = small_alpha.spring(1.0, spring);
                    let _ = small_ty.spring(0.0, spring);
                });
            } else {
                let spring = if visible {
                    MotionTokens::top_bar_small_title_show()
                } else {
                    MotionTokens::top_bar_small_title_hide()
                };
                let _ = small_alpha.spring(target_alpha, spring);
                let _ = small_ty.spring(target_ty, spring);
            }
        });
    });

    let large_alpha = smooth_collapse.interpolate(&[0.0, 0.333, 1.0], &[1.0, 0.0, 0.0]);
    let large_ty = smooth_collapse.interpolate(&[0.0, 0.333, 1.0], &[0.0, -14.0, -14.0]);

    // Exact `TopAppBar.kt:972-1091` `centerObstructionStart`: when a centered collapsed
    // `GlassNavigationRail` occupies top-center on a subpage (`!hide_title`), smoothly glide the
    // compact title from horizontal center to right next to the leading `<` back button (`<  Title`).
    let bar_w = signal(window().width.0.max(360.0));
    let nav_w = signal(44.0_f32);
    let act_w = signal(44.0_f32);
    let title_w = signal(110.0_f32);
    let title_measured = stored(false);
    let pad_h = move || if is_wide_screen() { 16.0_f32 } else { 12.0_f32 };
    let obstruction_x = computed(move || {
        if hide_title.get() {
            None
        } else {
            scaffold_ctx.and_then(|c| c.collapsed_capsule_start.get())
        }
    });
    let is_obstructed = computed(move || obstruction_x.get().is_some());
    let centered_dx = move || {
        let inset = start_inset() + left_safe();
        let avail_w = (bar_w.get() - inset - right_safe()).max(200.0);
        let leading_edge = pad_h() + nav_w.get() + 8.0;
        ((avail_w * 0.5 - title_w.get() * 0.5) - leading_edge).max(0.0)
    };
    let title_tx = animated_value(if is_obstructed.get_untracked() {
        0.0
    } else {
        untracked(centered_dx)
    });
    let prev_obstructed = stored(is_obstructed.get_untracked());
    effect(move || {
        let obs = is_obstructed.get();
        let target = if obs { 0.0 } else { centered_dx() };
        let toggled = prev_obstructed.get() != obs;
        prev_obstructed.replace(obs);
        untracked(|| {
            if !toggled || reduce_motion() || !title_measured.get() {
                title_tx.set(target);
            } else {
                let _ = title_tx.spring(target, MotionTokens::rail_expand());
            }
        });
    });

    let small_title_el = view()
        .flex_1()
        .min_w(px(0.0))
        .flex_row()
        .items_center()
        .justify_start()
        .pl(px(8.0))
        .pr(px(8.0))
        .overflow_hidden()
        .child(
            view()
                .test_id("top-app-bar-title")
                .flex_col()
                .items_start()
                .justify_center()
                .max_w(move || {
                    if let Some(cap_x) = obstruction_x.get() {
                        let start_x = start_inset() + left_safe() + pad_h() + nav_w.get() + 8.0;
                        px((cap_x - start_x - 12.0).max(48.0))
                    } else {
                        let avail = bar_w.get()
                            - start_inset()
                            - left_safe()
                            - right_safe()
                            - pad_h() * 2.0
                            - nav_w.get()
                            - act_w.get()
                            - 16.0;
                        px(avail.max(80.0))
                    }
                })
                .on_layout(move |b: &Bounds<Points>| {
                    if b.size.width.0 > 4.0
                        && (title_w.get_untracked() - b.size.width.0).abs() > 0.75
                    {
                        title_measured.replace(true);
                        title_w.set(b.size.width.0);
                    }
                })
                .bind_opacity(&small_alpha)
                .bind_translate_x(&title_tx)
                .bind_translate_y(&small_ty)
                .child(
                    // Exact `TopAppBar.kt:839-847`: small title is `20sp` `Medium` (`500`).
                    text(move || title.get())
                        .text_size(move || t.length(TEXT_TITLE3))
                        .line_height(move || line_height(t.length(TEXT_TITLE3)))
                        .font_weight(medium(t))
                        .text_color(move || t.color(TOP_APP_BAR_FOREGROUND))
                        .truncate(),
                )
                .child(dynamic(move || {
                    subtitle.get().filter(|s| !s.is_empty()).map(|sub| {
                        // Exact `TopAppBar.kt:895`: subtitle is `14sp` `Normal` (`400`).
                        text(sub)
                            .text_size(move || t.length(TEXT_BODY2))
                            .line_height(move || line_height(t.length(TEXT_BODY2)))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(move || t.color(TOP_APP_BAR_SUBTITLE))
                            .truncate()
                    })
                })),
        );

    let show_alternate_buttons = props.show_alternate_buttons;
    let has_alt_nav = computed(move || {
        show_alternate_buttons.get() != Some(false) && props.alternate_navigation.get().is_some()
    });
    let has_alt_act = computed(move || {
        show_alternate_buttons.get() != Some(false) && props.alternate_actions.get().is_some()
    });
    let nav_alt_alpha = animated_value(if has_alt_nav.get_untracked() {
        1.0
    } else {
        0.0
    });
    let act_alt_alpha = animated_value(if has_alt_act.get_untracked() {
        1.0
    } else {
        0.0
    });
    let first_alt_nav = stored(true);
    effect(move || {
        let alt = has_alt_nav.get();
        if first_alt_nav.get() {
            first_alt_nav.replace(false);
            return;
        }
        let target = if alt { 1.0 } else { 0.0 };
        untracked(|| {
            if reduce_motion() {
                nav_alt_alpha.set(target);
            } else {
                let _ = nav_alt_alpha.spring(target, MotionTokens::rail_expand());
            }
        });
    });
    let first_alt_act = stored(true);
    effect(move || {
        let alt = has_alt_act.get();
        if first_alt_act.get() {
            first_alt_act.replace(false);
            return;
        }
        let target = if alt { 1.0 } else { 0.0 };
        untracked(|| {
            if reduce_motion() {
                act_alt_alpha.set(target);
            } else {
                let _ = act_alt_alpha.spring(target, MotionTokens::rail_expand());
            }
        });
    });
    let nav_reg_alpha = nav_alt_alpha.interpolate(&[0.0, 1.0], &[1.0, 0.0]);
    let act_reg_alpha = act_alt_alpha.interpolate(&[0.0, 1.0], &[1.0, 0.0]);

    let pinned_row = view()
        .w_full()
        .min_h(move || t.length(TOP_APP_BAR_HEIGHT))
        .pl(move || px(start_inset() + left_safe() + pad_h()))
        .pr(move || px(pad_h() + right_safe()))
        .flex_row()
        .items_center()
        .justify_between()
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 40.0 && (bar_w.get_untracked() - b.size.width.0).abs() > 0.75 {
                bar_w.set(b.size.width.0);
            }
        })
        .child(
            view()
                .relative()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .min_w(px(44.0))
                .flex_shrink_0()
                .on_layout(move |b: &Bounds<Points>| {
                    if b.size.width.0 > 1.0 && (nav_w.get_untracked() - b.size.width.0).abs() > 0.75
                    {
                        nav_w.set(b.size.width.0);
                    }
                })
                .child(
                    view()
                        .test_id("top-app-bar-nav-regular")
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .bind_opacity(&nav_reg_alpha)
                        .pointer_events(move || {
                            if has_alt_nav.get() {
                                PointerEvents::None
                            } else {
                                PointerEvents::Auto
                            }
                        })
                        .child(view().child(props.navigation.place(|s| s))),
                )
                .child(when(has_alt_nav, move || {
                    view()
                        .test_id("top-app-bar-nav-alternate")
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .bind_opacity(&nav_alt_alpha)
                        .pointer_events(move || {
                            if has_alt_nav.get() {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            }
                        })
                        .child(view().child(props.alternate_navigation.place(|s| s)))
                })),
        )
        .child(small_title_el)
        .child(
            view()
                .relative()
                .flex_row()
                .items_center()
                .justify_end()
                .gap(px(8.0))
                .min_w(px(44.0))
                .flex_shrink_0()
                .on_layout(move |b: &Bounds<Points>| {
                    if b.size.width.0 > 1.0 && (act_w.get_untracked() - b.size.width.0).abs() > 0.75
                    {
                        act_w.set(b.size.width.0);
                    }
                })
                .child(
                    view()
                        .test_id("top-app-bar-actions-regular")
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap(px(8.0))
                        .bind_opacity(&act_reg_alpha)
                        .pointer_events(move || {
                            if has_alt_act.get() {
                                PointerEvents::None
                            } else {
                                PointerEvents::Auto
                            }
                        })
                        .child(view().child(props.actions.place(|s| s))),
                )
                .child(when(has_alt_act, move || {
                    view()
                        .test_id("top-app-bar-actions-alternate")
                        .absolute()
                        .right(px(0.0))
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap(px(8.0))
                        .bind_opacity(&act_alt_alpha)
                        .pointer_events(move || {
                            if has_alt_act.get() {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            }
                        })
                        .child(view().child(props.alternate_actions.place(|s| s)))
                })),
        );

    let expanded_height = move || {
        if !effective_large() {
            return px(0.0);
        }
        let f = settled_collapse.get();
        let base = if subtitle.get().is_some_and(|s| !s.is_empty()) {
            68.0_f32
        } else {
            46.0_f32
        };
        px((base * (1.0_f32 - f)).max(0.0_f32))
    };

    let large_block = view()
        .element_ref(&large_ref)
        .w_full()
        .h(expanded_height)
        .overflow_hidden()
        .pl(move || px(start_inset() + left_safe() + if is_wide_screen() { 26.0 } else { 20.0 }))
        .pr(move || px((if is_wide_screen() { 26.0 } else { 20.0 }) + right_safe()))
        .flex_col()
        .justify_center()
        .bind_opacity(&large_alpha)
        .bind_translate_y(&large_ty)
        .child(when(effective_large, move || {
            view()
                .w_full()
                .flex_col()
                .child(
                    // Exact `TopAppBar.kt:888-893`: large title is `32sp` `Normal` (`400`).
                    text(move || large_title.get().unwrap_or_else(|| title.get()))
                        .text_size(move || t.length(TEXT_TITLE1))
                        .line_height(move || line_height(t.length(TEXT_TITLE1)))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(move || t.color(TOP_APP_BAR_FOREGROUND))
                        .truncate(),
                )
                .child(dynamic(move || {
                    subtitle.get().filter(|s| !s.is_empty()).map(|sub| {
                        text(sub)
                            .text_size(move || t.length(TEXT_BODY2))
                            .line_height(move || line_height(t.length(TEXT_BODY2)))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(move || t.color(TOP_APP_BAR_SUBTITLE))
                            .truncate()
                    })
                }))
        }));

    // Smooth scroll-reactive glass visibility across ALL platforms (`GlassTopAppBar.kt`):
    // skips offscreen blur sampling at resting large-title top (`scroll = 0`, solid `SURFACE`
    // underneath) and smoothly fades blur in over 180ms once content scrolls underneath.
    let top_blur_visible = computed(move || {
        !effective_large() || is_scrolled_memo.get() || settled_collapse.get() > 0.02
    });
    let top_blur_alpha = animated_value(if top_blur_visible.get_untracked() {
        1.0
    } else {
        0.0
    });
    let first_top_blur = stored(true);
    effect(move || {
        let show = top_blur_visible.get();
        if first_top_blur.get() {
            first_top_blur.replace(false);
            return;
        }
        untracked(|| {
            if !show {
                top_blur_alpha.set(0.0);
            } else if reduce_motion() {
                top_blur_alpha.set(1.0);
            } else {
                top_blur_alpha.set(0.0);
                let _ = top_blur_alpha.timing(1.0, 180.0, Easing::EaseOut);
            }
        });
    });

    // Platform-split progressive blur (`GlassTopAppBar.kt` + `nsh-platform-ios/src/visual.rs`):
    // - Covered/inactive pages (`!page_active`) & Android NavStack transitions (`~300ms`):
    //   skip all `.backdrop_blur` nodes to avoid redundant offscreen `Backdrop` re-recording.
    // - Resting large-title top (`!top_blur_visible`): skip offscreen blur over pure `SURFACE`.
    // - iOS/iPadOS (`os() == Os::Ios`): single unmasked full-size 30pt `BackdropMaterial::Thin`
    //   (`nsh 0.10.0 #6092` only fixes `NshScrollView` masks; non-scroll `UIVisualEffectView`
    //   still hits `UIView.layer.mask` backdrop sampling loss on iOS/iPadOS).
    // - Android (`os() == Os::Android`): 2 variance-aligned `mask_linear` bands.
    // - Web / Windows / Linux / macOS: 5 full-size `mask_linear` bands with `BandOverhang = 10px`.
    let blur_underlay = dynamic(move || {
        if chromeless.get() {
            return view()
                .absolute()
                .inset_0()
                .pointer_events(PointerEvents::None)
                .into_element();
        }
        let glass = is_glass();
        let enable_blur = progressive_blur.get();
        if glass && enable_blur {
            let page_active = page_active_ctx.is_none_or(|p| p.0.get());
            let is_android = nsh_core::element::os() == nsh_core::platform::Os::Android;
            let android_transitioning = is_android && nav_tx_ctx.is_some_and(|c| c.0.get());
            if !page_active || android_transitioning {
                return view()
                    .test_id("top-app-bar-transition-gradient")
                    .absolute()
                    .inset_0()
                    .w_full()
                    .pointer_events(PointerEvents::None)
                    .bg_linear_to_b()
                    .gradient_from(move || t.color(SURFACE).opacity(0.92))
                    .gradient_via(move || t.color(SURFACE).opacity(0.60))
                    .gradient_via_position(percentage(0.48))
                    .gradient_to(move || t.color(SURFACE).opacity(0.0))
                    .into_element();
            }
            if !top_blur_visible.get() {
                return view()
                    .test_id("top-app-bar-idle-underlay")
                    .absolute()
                    .inset_0()
                    .w_full()
                    .pointer_events(PointerEvents::None)
                    .into_element();
            }

            if nsh_core::element::os() == nsh_core::platform::Os::Ios {
                return view()
                    .test_id("top-app-bar-ios-blur")
                    .absolute()
                    .inset_0()
                    .w_full()
                    .pointer_events(PointerEvents::None)
                    .bind_opacity(&top_blur_alpha)
                    .child(
                        view()
                            .test_id("top-app-bar-ios-blur-layer")
                            .absolute()
                            .inset_0()
                            .w_full()
                            .pointer_events(PointerEvents::None)
                            .bg(move || {
                                if t.is_dark() {
                                    AdaptiveColor::from(rgba(0x12121638))
                                } else {
                                    AdaptiveColor::from(rgba(0xf7f7f72e))
                                }
                            })
                            .backdrop_material(nsh_core::BackdropMaterial::Thin)
                            .backdrop_blur(px(30.0)),
                    )
                    .child(
                        view()
                            .absolute()
                            .inset_0()
                            .w_full()
                            .pointer_events(PointerEvents::None)
                            .bg_linear_to_b()
                            .gradient_from(move || t.color(SURFACE).opacity(0.55))
                            .gradient_via(move || t.color(SURFACE).opacity(0.28))
                            .gradient_via_position(percentage(0.48))
                            .gradient_to(move || t.color(SURFACE).opacity(0.05)),
                    )
                    .into_element();
            }

            // 2 golden variance-matched `mask_linear` bands on Android (cutting full-page
            // Backdrop recordings in half); 5 bands on Web & Desktop, aligned with v0.9.5-rc07
            // `ProgressiveBlurOverhang = 18.dp` and `ProgressiveBlurRadius = 20.dp`.
            const BAND_OVERHANG: f32 = 18.0;
            const ANDROID_MASK_LAYERS: [(f32, f32, f32); 2] =
                [(7.0, 0.48, 1.00), (20.0, 0.12, 0.56)];
            const DESKTOP_WEB_MASK_LAYERS: [(f32, f32, f32); 5] = [
                (3.0, 0.62, 1.00),
                (6.0, 0.46, 0.88),
                (10.0, 0.30, 0.74),
                (15.0, 0.16, 0.58),
                (20.0, 0.06, 0.42),
            ];
            let layers: &[(f32, f32, f32)] = if is_android {
                &ANDROID_MASK_LAYERS
            } else {
                &DESKTOP_WEB_MASK_LAYERS
            };
            let black = Hsla::from(rgba(0x000000ff));
            let transparent = Hsla::from(rgba(0x00000000));
            let sa_top = safe_area().top.0.max(0.0);
            let ref_h = (if effective_large() { 104.0 } else { 56.0 }) + sa_top;
            let total_h = ref_h + BAND_OVERHANG;
            let sa_frac = (sa_top / total_h).clamp(0.0, 0.55);
            let content_end = (ref_h / total_h).clamp(0.75, 1.0);
            let map_stop =
                |u: f32| -> f32 { (sa_frac + (content_end - sa_frac) * u).clamp(0.0, 1.0) };

            let mut blur_stack = view()
                .test_id("top-app-bar-progressive-blur")
                .absolute()
                .inset_0()
                .w_full()
                .pointer_events(PointerEvents::None);
            for &(radius, hold, fade_end) in layers {
                let h_stop = map_stop(hold);
                let f_stop = map_stop(fade_end).max(h_stop);
                let q1 = h_stop + (f_stop - h_stop) * 0.25;
                let q2 = h_stop + (f_stop - h_stop) * 0.50;
                let q3 = h_stop + (f_stop - h_stop) * 0.75;
                // Smoothstep fade distribution matching `GlassTopAppBar.kt` quintic ramp.
                let ss = |t: f32| -> f32 {
                    let a = 1.0 - t * t * (3.0 - 2.0 * t);
                    a.clamp(0.0, 1.0)
                };
                blur_stack = blur_stack.child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .left(px(0.0))
                        .right(px(0.0))
                        .bottom(px(-BAND_OVERHANG))
                        .w_full()
                        .bg(AdaptiveColor::TRANSPARENT)
                        .pointer_events(PointerEvents::None)
                        .backdrop_blur(px(radius))
                        .mask_linear(
                            deg(180.0),
                            [
                                (black, percentage(0.0)),
                                (black, percentage(h_stop)),
                                (
                                    Hsla::from(rgba(0x000000ff)).opacity(ss(0.25)),
                                    percentage(q1),
                                ),
                                (
                                    Hsla::from(rgba(0x000000ff)).opacity(ss(0.50)),
                                    percentage(q2),
                                ),
                                (
                                    Hsla::from(rgba(0x000000ff)).opacity(ss(0.75)),
                                    percentage(q3),
                                ),
                                (transparent, percentage(f_stop)),
                            ],
                        ),
                );
            }
            view()
                .absolute()
                .inset_0()
                .w_full()
                .pointer_events(PointerEvents::None)
                .bind_opacity(&top_blur_alpha)
                .child(blur_stack)
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .w_full()
                        .pointer_events(PointerEvents::None)
                        .bg_linear_to_b()
                        .gradient_from(move || t.color(SURFACE).opacity(0.62))
                        .gradient_via(move || t.color(SURFACE).opacity(0.34))
                        .gradient_via_position(percentage(0.48))
                        .gradient_to(move || t.color(SURFACE).opacity(0.0)),
                )
                .into_element()
        } else if glass {
            view()
                .absolute()
                .inset_0()
                .w_full()
                .pointer_events(PointerEvents::None)
                .bg_linear_to_b()
                .gradient_from(move || t.color(SURFACE).opacity(0.92))
                .gradient_via(move || t.color(SURFACE).opacity(0.60))
                .gradient_via_position(percentage(0.48))
                .gradient_to(move || t.color(SURFACE).opacity(0.0))
                .into_element()
        } else {
            view()
                .absolute()
                .inset_0()
                .w_full()
                .pointer_events(PointerEvents::None)
                .bg(move || t.color(TOP_APP_BAR_BACKGROUND))
                .into_element()
        }
    });

    if let Some(sc) = scaffold_ctx {
        cleanup(move || {
            if sc.top_bar_owner.try_with(|v| *v) == Some(my_bar_id) {
                let _ = sc.top_bar_height.try_set(0.0);
            }
        });
    }

    view()
        .element_ref(&bar_inset_ref)
        .relative()
        .w_full()
        .pt(move || safe_area().top)
        .flex_col()
        .flex_shrink_0()
        // Only clip when large-title collapse is active (`large_block` also clips its own box),
        // keeping single-row glass `IconButton` shadows unclipped.
        .style_when(effective_large, |s| s.overflow_hidden())
        .on_layout(move |b: &Bounds<Points>| {
            if let Some(sc) = scaffold_ctx
                && page_active_ctx.is_none_or(|p| p.0.get_untracked())
                && b.size.height.0 > 1.0
            {
                let _ = sc.top_bar_owner.try_with(|v| *v = my_bar_id);
                if (sc.top_bar_height.get_untracked() - b.size.height.0).abs() > 0.5 {
                    let _ = sc.top_bar_height.try_set(b.size.height.0);
                }
            }
        })
        .child(blur_underlay)
        .child(pinned_row)
        .child(large_block)
        .child(
            view()
                .w_full()
                .pl(move || px(start_inset() + left_safe()))
                .pr(move || px(right_safe()))
                .child(props.bottom.place(|s| s)),
        )
}
