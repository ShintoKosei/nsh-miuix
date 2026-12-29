//! `SearchBar`: Miuix capsule search field aligned 1:1 with `SearchBar.kt` and
//! `GlassSearchOverlay.kt`:
//! - `ElementRef::animate_layout` + `Presence` coordinates smooth capsule
//!   contraction with the `Cancel` button sliding in/out from the right.
//! - `Presence`-managed circular clear `×` button (`scale` + `opacity`).
//! - Native [`Collapsible`] (`Presence` + `animate_layout`) for the expanded
//!   suggestions/results panel (zero bare conditional mount/unmount).

use nsh_base::button as base_button;
use nsh_core::{
    element::{LayoutTransition, input as host_input},
    prelude::*,
};

use crate::{
    components::{collapsible::collapsible, nav_transition::claim_back_handler_scope},
    foundation::{
        icon::{IconName, icon_view, provide_text_color},
        motion::{MotionTokens, Presence},
        press::PressController,
        typography::{bold, line_height, miuix_font_family, miuix_input_font_family},
    },
    theme::{
        semantic::{
            ON_PRIMARY, ON_SURFACE, ON_SURFACE_CONTAINER_HIGH, ON_SURFACE_CONTAINER_HIGHEST,
            PRIMARY, RADIUS_FULL, SURFACE_CONTAINER_HIGH, TEXT_BODY1, TEXT_MAIN,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// SearchBar capsule fill (`surface-container-high`, exact `compose-miuix-ui/miuix`).
    SEARCH_BAR_BACKGROUND: Color = "search-bar-background" => |t| t.color(SURFACE_CONTAINER_HIGH),
    /// SearchBar text color (`on-surface`).
    SEARCH_BAR_FOREGROUND: Color = "search-bar-foreground" => |t| t.color(ON_SURFACE),
    /// SearchBar placeholder and leading icon color (`on-surface-container-high`).
    SEARCH_BAR_PLACEHOLDER: Color = "search-bar-placeholder" => |t| t.color(ON_SURFACE_CONTAINER_HIGH),
    /// SearchBar clear button color (`on-surface-container-highest`).
    SEARCH_BAR_CLEAR: Color = "search-bar-clear" => |t| t.color(ON_SURFACE_CONTAINER_HIGHEST),
    /// SearchBar cancel action color (`primary`).
    SEARCH_BAR_CANCEL: Color = "search-bar-cancel" => |t| t.color(PRIMARY),
    /// SearchBar capsule height (`45px`, exact `compose-miuix-ui/miuix` `SearchBar.kt`).
    SEARCH_BAR_HEIGHT: Length = "search-bar-height" => |t| t.px(45.0),
}

/// The props of [`SearchBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SearchBarProps {
    /// Controlled query string. Omit to manage text internally.
    pub value: Prop<Option<SharedString>>,
    /// Initial query string when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Controlled expanded state (reveals Cancel button and results slot).
    pub expanded: Prop<Option<bool>>,
    /// Initial expanded state when uncontrolled.
    #[prop(default)]
    pub default_expanded: Prop<bool>,
    /// Placeholder label (`"Search"` by default).
    #[prop(default = SharedString::from("Search"))]
    pub placeholder: Prop<SharedString>,
    /// Cancel button label (`"Cancel"` by default).
    #[prop(default = SharedString::from("Cancel"))]
    pub cancel_text: Prop<SharedString>,
    /// Disables editing and interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Suggestions or search results displayed when `expanded` is `true`.
    pub children: Prop<Children>,
}

/// Events emitted by [`SearchBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchBarEvent {
    /// Emitted when the query text changes.
    #[args(value)]
    Change(SharedString),
    /// Emitted when the expanded state changes.
    #[args(expanded)]
    ExpandedChange(bool),
    /// Emitted when Return/Submit is pressed.
    #[args(value)]
    Search(SharedString),
}

/// Miuix capsule search bar with spring width contraction, `Presence`-driven
/// `Cancel` slide & circular clear button, and native [`Collapsible`] results panel.
#[component]
pub fn SearchBar(props: SearchBarProps, cx: Scope<SearchBarEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let internal_value = signal(props.default_value.get_untracked());
    let internal_expanded = signal(props.default_expanded.get_untracked());
    let disabled = props.disabled;
    let placeholder = props.placeholder;
    let cancel_text = props.cancel_text;

    let current_value = move || props.value.get().unwrap_or_else(|| internal_value.get());
    let is_expanded = computed(move || {
        props
            .expanded
            .get()
            .unwrap_or_else(|| internal_expanded.get())
    });
    let show_clear = computed(move || !current_value().is_empty() && !disabled.get());

    let set_value = move |next: SharedString| {
        if props.value.get_untracked().is_none() {
            internal_value.set(next.clone());
        }
        cx.emit(SearchBarEvent::Change(next));
    };

    let set_expanded = move |next: bool| {
        if is_expanded.get_untracked() == next {
            return;
        }
        if props.expanded.get_untracked().is_none() {
            internal_expanded.set(next);
        }
        cx.emit(SearchBarEvent::ExpandedChange(next));
    };

    // Coordinate row layout spring contraction whenever `expanded` flips.
    let row_ref = element_ref();
    let bar_spring = MotionTokens::search_bar();
    let cancel_presence = Presence::with_springs(move || is_expanded.get(), bar_spring, bar_spring);
    let first_expand = stored(true);
    effect(move || {
        let _ = is_expanded.get();
        if first_expand.get() {
            first_expand.replace(false);
            return;
        }
        if !reduce_motion() {
            row_ref.animate_layout(LayoutTransition::spring(bar_spring));
        }
    });

    // Presence-managed circular clear button.
    let capsule_ref = element_ref();
    let clear_presence = Presence::with_springs(
        move || show_clear.get(),
        MotionTokens::text_field(),
        MotionTokens::popup_exit(),
    );
    let first_clear = stored(true);
    effect(move || {
        let _ = show_clear.get();
        if first_clear.get() {
            first_clear.replace(false);
            return;
        }
        if !reduce_motion() {
            capsule_ref.animate_layout(LayoutTransition::spring(MotionTokens::text_field()));
        }
    });

    let font_size = move || t.length(TEXT_MAIN);
    let field = host_input()
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .bg(AdaptiveColor::TRANSPARENT)
        .text_color(move || t.color(SEARCH_BAR_FOREGROUND))
        .placeholder_color(move || {
            let c = t.color(SEARCH_BAR_PLACEHOLDER);
            if t.is_dark() { c.dark } else { c.light }
        })
        .placeholder(move || placeholder.get().to_string())
        .value(move || current_value().to_string())
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .font_family(miuix_input_font_family())
        .font_weight(FontWeight::NORMAL)
        .disabled(disabled)
        .label(move || placeholder.get())
        .on_focus(move || set_expanded(true))
        .on_change(move |v: &str| set_value(v.to_owned().into()))
        .on_submit(move |v: &str| cx.emit(SearchBarEvent::Search(v.to_owned().into())));

    let clear_scale = clear_presence
        .progress
        .interpolate(&[0.0, 1.0], &[0.55, 1.0]);
    let clear_press = PressController::indication();
    let clear_btn = when(
        move || clear_presence.mounted.get(),
        move || {
            view()
                .flex_shrink_0()
                .h_full()
                .w(px(36.0))
                .flex_row()
                .items_center()
                .justify_center()
                .pointer_events(move || {
                    if clear_presence.closing.get() {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    }
                })
                .bind_opacity(&clear_presence.progress)
                .bind_scale(&clear_scale)
                .child(
                    clear_press.bind(
                        base_button()
                            .accessibility_label(Some(SharedString::from("Clear")))
                            .hit_slop(move || crate::foundation::size::hit_slop(t, px(28.0)))
                            .on_layout(move |b: &Bounds<Points>| clear_press.record_layout(b))
                            .on_press_down(move |_: &_| clear_press.down(true))
                            .on_press_up(move |_: &_| clear_press.up())
                            .on_press(move |_: &_| set_value(SharedString::default()))
                            .w(px(36.0))
                            .h_full()
                            .pr(px(6.0))
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .child(
                                view()
                                    .w(px(19.0))
                                    .h(px(19.0))
                                    .rounded(move || t.length(RADIUS_FULL))
                                    .bg(move || t.color(SEARCH_BAR_CLEAR).opacity(0.36))
                                    .items_center()
                                    .justify_center()
                                    .text_color(move || t.color(ON_PRIMARY))
                                    .child(icon_view(t, || IconName::Close1, || px(11.0))),
                            ),
                    ),
                )
        },
    );

    let cancel_width = move || {
        let chars = cancel_text.get().chars().count().max(2) as f32;
        px((chars * 10.0 + 22.0).clamp(58.0, 120.0))
    };
    let cancel_tx = cancel_presence
        .progress
        .interpolate(&[0.0, 1.0], &[36.0, 0.0]);
    let cancel_scale = cancel_presence
        .progress
        .interpolate(&[0.0, 1.0], &[0.86, 1.0]);
    let cancel_press = PressController::indication();

    let cancel_wrap = view()
        .overflow_hidden()
        .flex_shrink_0()
        .h(move || t.length(SEARCH_BAR_HEIGHT))
        .w(move || {
            if is_expanded.get() {
                cancel_width()
            } else {
                px(0.0)
            }
        })
        .flex_row()
        .items_center()
        .justify_end()
        .child(when(
            move || cancel_presence.mounted.get(),
            move || {
                view()
                    .h_full()
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .pointer_events(move || {
                        if cancel_presence.closing.get() {
                            PointerEvents::None
                        } else {
                            PointerEvents::Auto
                        }
                    })
                    .bind_opacity(&cancel_presence.progress)
                    .bind_translate_x(&cancel_tx)
                    .bind_scale(&cancel_scale)
                    .child(
                        cancel_press.bind(
                            base_button()
                                .disabled(disabled)
                                .accessibility_label(move || Some(cancel_text.get()))
                                .on_layout(move |b: &Bounds<Points>| cancel_press.record_layout(b))
                                .on_press_down(move |_: &_| {
                                    cancel_press.down(!disabled.get_untracked())
                                })
                                .on_press_up(move |_: &_| cancel_press.up())
                                .on_press(move |_: &_| {
                                    set_value(SharedString::default());
                                    set_expanded(false);
                                })
                                .pl(px(12.0))
                                .pr(px(4.0))
                                .h_full()
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .child(
                                    text(move || cancel_text.get())
                                        .text_size(font_size)
                                        .line_height(move || line_height(font_size()))
                                        .font_weight(bold(t))
                                        .text_color(move || t.color(SEARCH_BAR_CANCEL)),
                                ),
                        ),
                    )
            },
        ));

    let capsule = view()
        .element_ref(&capsule_ref)
        .flex_1()
        .min_w(px(0.0))
        .h(move || t.length(SEARCH_BAR_HEIGHT))
        .rounded(move || t.length(RADIUS_FULL))
        .bg(move || t.color(SEARCH_BAR_BACKGROUND))
        .flex_row()
        .items_center()
        .child(
            view()
                .pl(px(16.0))
                .pr(px(8.0))
                .items_center()
                .justify_center()
                .text_color(move || t.color(SEARCH_BAR_PLACEHOLDER))
                .child(icon_view(t, || IconName::Search, || px(18.0))),
        )
        .child(field)
        .child(clear_btn);

    let results = collapsible()
        .open(move || is_expanded.get())
        .child(view().w_full().pt(px(8.0)).flex_col().child(props.children));

    view()
        .w_full()
        .flex_col()
        .child(
            view()
                .element_ref(&row_ref)
                .w_full()
                .flex_row()
                .items_center()
                .child(capsule)
                .child(cancel_wrap),
        )
        .child(results)
        .child(when(
            move || is_expanded.get(),
            move || {
                let _token = claim_back_handler_scope();
                on_back_press(move || {
                    if !is_expanded.get_untracked() {
                        return false;
                    }
                    set_expanded(false);
                    true
                });
                None::<View>
            },
        ))
}

/// The props of [`GlassSearchOverlay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GlassSearchOverlayProps {
    /// Controls animated `Presence` visibility of the search overlay.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Current search query string.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Placeholder text shown inside the floating glass search pill.
    #[prop(default = SharedString::from("Search"))]
    pub placeholder: Prop<SharedString>,
    /// When `true` (e.g. non-empty query), reveals the search results slot with a frosted surface;
    /// when `false`, keeps the underlying page visible through a soft translucent blur backdrop.
    #[prop(default)]
    pub show_results: Prop<bool>,
    /// Optional vertical scroll offset of search results used to fade the header blur on short scrolls.
    #[prop(default)]
    pub scroll_offset: Prop<f32>,
    /// Filtered search results rendered beneath the floating glass search bar.
    pub children: Prop<Children>,
}

/// Events emitted by [`GlassSearchOverlay`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GlassSearchOverlayEvent {
    /// Emitted when the user edits the search query.
    #[args(value)]
    Change(SharedString),
    /// Emitted when the search overlay requests closing (`×` button, `Escape`, or empty backdrop tap).
    #[args(open)]
    OpenChange(bool),
}

/// Floating OS4 frosted glass search overlay aligned 1:1 with `GlassSearchOverlay.kt`:
/// preserves the underlying content visibly beneath a smooth frosted backdrop instead of flashing
/// a solid white screen, slides the search pill + circular close button in smoothly on `Presence`,
/// and clears both the floating sidebar (`overlay_start`) and collapsed top capsule (`search_top`).
#[component]
pub fn GlassSearchOverlay(
    props: GlassSearchOverlayProps,
    cx: Scope<GlassSearchOverlayEvent>,
) -> impl IntoElement {
    let t = theme();
    let open = props.open;
    let value = props.value;
    let placeholder = props.placeholder;
    let show_results = props.show_results;
    let scroll_offset = props.scroll_offset;
    let scaffold_ctx = use_context::<crate::components::scaffold::ScaffoldContentContext>();

    // Exact `GlassSearchOverlay.kt:223-230`: critically-damped smooth 400ms enter / 260ms exit.
    let presence = Presence::new(
        move || open.get(),
        Spring::from_stiffness(320.0).damping_ratio(0.96),
        240.0,
    );

    let bar_ty = presence.progress.interpolate(&[0.0, 1.0], &[-20.0, 0.0]);
    let bar_scale = presence.progress.interpolate(&[0.0, 1.0], &[0.96, 1.0]);
    let close_alpha = presence
        .progress
        .interpolate(&[0.0, 0.25, 1.0], &[0.0, 0.0, 1.0]);
    let close_scale = presence.progress.interpolate(&[0.0, 1.0], &[0.78, 1.0]);

    let bar_shadow = vec![BoxShadow {
        offset_x: px(0.0),
        offset_y: px(2.0),
        blur: px(16.0),
        spread: px(0.0),
        color: rgba(0x00000014).into(),
        inset: false,
    }];

    when(
        move || presence.mounted.get(),
        move || {
            provide_text_color();
            let start_inset = move || scaffold_ctx.map_or(0.0, |c| c.overlay_start.get());
            let top_clear = move || scaffold_ctx.map_or(0.0, |c| c.search_top.get());

            view()
                .test_id("glass-search-overlay-root")
                .absolute()
                .inset_0()
                .pl(move || px(start_inset()))
                .flex_col()
                .font_family(miuix_font_family())
                .pointer_events(move || {
                    if presence.closing.get() {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    }
                })
                .on_key_down(move |e: &KeyEvent| {
                    if e.key.as_str() == "Escape" {
                        cx.emit(GlassSearchOverlayEvent::OpenChange(false));
                    }
                })
                // Soft translucent frosted backdrop keeping underlying icons visible (zero 0ms white flash!)
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .bg(move || {
                            let has_q = show_results.get();
                            if t.is_dark() {
                                if has_q {
                                    AdaptiveColor::from(rgba(0x0a0a0ce0))
                                } else {
                                    AdaptiveColor::from(rgba(0x0a0a0c78))
                                }
                            } else if has_q {
                                AdaptiveColor::from(rgba(0xf7f7f7e0))
                            } else {
                                AdaptiveColor::from(rgba(0xf7f7f772))
                            }
                        })
                        .backdrop_material(nsh_core::BackdropMaterial::Regular)
                        .style_when(
                            || nsh_core::element::os() == nsh_core::platform::Os::Ios,
                            |s| s.backdrop_blur(px(30.0)),
                        )
                        .style_when(
                            || nsh_core::element::os() != nsh_core::platform::Os::Ios,
                            |s| s.backdrop_blur(px(22.0)).backdrop_saturate(1.25),
                        )
                        .bind_opacity(&presence.progress)
                        .on_press_down(move |_: &PressEvent| {
                            if !show_results.get_untracked() {
                                cx.emit(GlassSearchOverlayEvent::OpenChange(false));
                            }
                        }),
                )
                // Floating glass search pill + circular close `×` button (`44dp`)
                .child(
                    view()
                        .relative()
                        .w_full()
                        .pt(move || px(top_clear() + safe_area().top.0 + 6.0))
                        .pb(px(8.0))
                        .pl(move || {
                            let ls = if start_inset() <= 0.5 {
                                safe_area().left.0
                            } else {
                                0.0
                            };
                            px(12.0 + ls)
                        })
                        .pr(move || px(12.0 + safe_area().right.0))
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .bind_opacity(&presence.progress)
                        .bind_translate_y(&bar_ty)
                        .bind_scale(&bar_scale)
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.0))
                                .h(px(44.0))
                                .rounded_full()
                                .bg(move || {
                                    crate::components::blur::ios_glass_tint(
                                        t.color(crate::theme::semantic::GLASS_NAV_BAR_BACKGROUND),
                                        0.35,
                                    )
                                })
                                .backdrop_material(nsh_core::BackdropMaterial::Regular)
                                .style_when(
                                    || nsh_core::element::os() == nsh_core::platform::Os::Ios,
                                    |s| s.backdrop_blur(px(30.0)),
                                )
                                .style_when(
                                    || nsh_core::element::os() != nsh_core::platform::Os::Ios,
                                    |s| s.backdrop_blur(px(28.0)).backdrop_saturate(1.38),
                                )
                                .border(px(1.0))
                                .border_color(move || {
                                    t.color(crate::theme::semantic::GLASS_EDGE_STROKE)
                                })
                                .opacity(move || {
                                    let _ = scroll_offset.get();
                                    1.0_f32
                                })
                                .shadow(bar_shadow.clone())
                                .flex_row()
                                .items_center()
                                .child(
                                    view()
                                        .pl(px(14.0))
                                        .pr(px(8.0))
                                        .items_center()
                                        .justify_center()
                                        .text_color(move || t.color(SEARCH_BAR_PLACEHOLDER))
                                        .child(icon_view(t, || IconName::Search, || px(18.0))),
                                )
                                .child(
                                    host_input()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .h_full()
                                        .pr(px(8.0))
                                        .bg(AdaptiveColor::TRANSPARENT)
                                        .text_color(move || t.color(SEARCH_BAR_FOREGROUND))
                                        .text_size(move || t.length(TEXT_BODY1))
                                        .font_family(miuix_input_font_family())
                                        .font_weight(FontWeight::NORMAL)
                                        .placeholder_color(move || {
                                            let c = t.color(SEARCH_BAR_PLACEHOLDER);
                                            if t.is_dark() { c.dark } else { c.light }
                                        })
                                        .value(move || value.get().to_string())
                                        .placeholder(move || placeholder.get().to_string())
                                        .on_change(move |next: &str| {
                                            cx.emit(GlassSearchOverlayEvent::Change(
                                                SharedString::from(next.to_owned()),
                                            ));
                                        }),
                                )
                                .child(when(
                                    move || !value.get().is_empty(),
                                    move || {
                                        view().pr(px(10.0)).child(
                                            base_button()
                                                .accessibility_label(Some(SharedString::from(
                                                    "Clear search",
                                                )))
                                                .on_press(move |_: &_| {
                                                    cx.emit(GlassSearchOverlayEvent::Change(
                                                        SharedString::default(),
                                                    ));
                                                })
                                                .w(px(20.0))
                                                .h(px(20.0))
                                                .rounded_full()
                                                .items_center()
                                                .justify_center()
                                                .bg(move || {
                                                    t.color(SEARCH_BAR_PLACEHOLDER).opacity(0.28)
                                                })
                                                .text_color(move || t.color(SEARCH_BAR_BACKGROUND))
                                                .child(icon_view(t, || IconName::X, || px(11.0))),
                                        )
                                    },
                                )),
                        )
                        .child(
                            view()
                                .w(px(44.0))
                                .h(px(44.0))
                                .flex_shrink_0()
                                .rounded_full()
                                .overflow_hidden()
                                .bg(move || {
                                    crate::components::blur::ios_glass_tint(
                                        t.color(crate::theme::semantic::GLASS_NAV_BAR_BACKGROUND),
                                        0.35,
                                    )
                                })
                                .backdrop_material(nsh_core::BackdropMaterial::Regular)
                                .style_when(
                                    || nsh_core::element::os() == nsh_core::platform::Os::Ios,
                                    |s| s.backdrop_blur(px(30.0)),
                                )
                                .style_when(
                                    || nsh_core::element::os() != nsh_core::platform::Os::Ios,
                                    |s| s.backdrop_blur(px(28.0)).backdrop_saturate(1.38),
                                )
                                .border(px(1.0))
                                .border_color(move || {
                                    t.color(crate::theme::semantic::GLASS_EDGE_STROKE)
                                })
                                .opacity(move || {
                                    let _ = scroll_offset.get();
                                    1.0_f32
                                })
                                .shadow(bar_shadow.clone())
                                .items_center()
                                .justify_center()
                                .bind_opacity(&close_alpha)
                                .bind_scale(&close_scale)
                                .child(
                                    base_button()
                                        .w_full()
                                        .h_full()
                                        .items_center()
                                        .justify_center()
                                        .accessibility_label(Some(SharedString::from(
                                            "Close search",
                                        )))
                                        .text_color(move || t.color(SEARCH_BAR_FOREGROUND))
                                        .on_press(move |_: &_| {
                                            cx.emit(GlassSearchOverlayEvent::Change(
                                                SharedString::default(),
                                            ));
                                            cx.emit(GlassSearchOverlayEvent::OpenChange(false));
                                        })
                                        .child(icon_view(t, || IconName::Close1, || px(20.0))),
                                ),
                        ),
                )
                // Filtered search results container (mounted cleanly only while query has text)
                .child(when(
                    move || show_results.get(),
                    move || {
                        view()
                            .relative()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .pb(move || safe_area().bottom)
                            .flex_col()
                            .bind_opacity(&presence.progress)
                            .child(props.children)
                    },
                ))
                // Android system back dismisses active search overlay before underlying pages.
                .child(when(
                    move || open.get() && !presence.closing.get(),
                    move || {
                        let _token = claim_back_handler_scope();
                        on_back_press(move || {
                            if !open.get_untracked() || presence.closing.get_untracked() {
                                return false;
                            }
                            cx.emit(GlassSearchOverlayEvent::OpenChange(false));
                            true
                        });
                        None::<View>
                    },
                ))
        },
    )
}
