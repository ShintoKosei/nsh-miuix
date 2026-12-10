//! `TabRow` and `Tab`: Miuix segmented & floating tab selector aligned 1:1 with
//! `compose-miuix-ui/miuix` `TabRow.kt` and `GlassTabRow.kt`:
//! - Standard borderless `TabRow` (`outline` border on unselected tabs, click-only, zero gray hover),
//!   `TabRowWithContour` (`8px` inner / `13px` outer radii), `GlassTabRow` (primary & neutral
//!   individual pills), and `GlassSegmentedTabRow` (`40px` full-pill track).
//! - Unified dual-edge horizontal liquid drag-scrub (`GlassDragPill`, `NavigationDragTarget.kt`):
//!   press shrinks pill (`0.90`, `folme(0.99, 0.15)`); horizontal pan past `4px` (`fail_offset_y: 10px`
//!   so vertical page scroll stays smooth) latches `grabOffset` and drives independent `left`/`right`
//!   springs with velocity rubber-band tail stretching (`lead (0.70, 0.40)` / `trail (0.75, 0.50)`).

use std::sync::atomic::{AtomicU64, Ordering};

use nsh_base::{tab as base_tab, tabs as base_tabs};
use nsh_core::{PanActivation, element::ElementRef, prelude::*};

use crate::{
    components::nav_transition::HorizontalLockGuard,
    foundation::{
        drag_pill::{DragSlot, GlassDragPill},
        icon::provide_text_color,
        motion::MotionTokens,
        press::PressController,
        typography::{bold, line_height},
    },
    theme::{
        TRANSPARENT,
        seeds::SPACING,
        semantic::{
            GLASS_EDGE_STROKE, GLASS_NAV_BAR_BACKGROUND, GLASS_NAV_INDICATOR_BACKGROUND,
            GLASS_NAV_INDICATOR_PRESSED, ON_PRIMARY, ON_SURFACE, ON_SURFACE_VARIANT_SUMMARY,
            OPACITY_DISABLED, OUTLINE, PRIMARY, RADIUS_FULL, RADIUS_MD, RADIUS_SM, SURFACE,
            SURFACE_CONTAINER, TEXT_BODY1, TEXT_BODY2,
        },
        theme,
    },
    tokens,
};

static NEXT_TAB_ID: AtomicU64 = AtomicU64::new(1);

tokens! {
    /// TabRow contour track background (`surface`, exact `TabRow.kt:202, 613`).
    TAB_ROW_BACKGROUND: Color = "tab-row-background" => |t| t.color(SURFACE),
    /// Selected Tab sliding indicator background (`surface-container`).
    TAB_SELECTED_BACKGROUND: Color = "tab-selected-background" => |t| t.color(SURFACE_CONTAINER),
    /// Selected Tab label color (`on-surface`).
    TAB_SELECTED_FOREGROUND: Color = "tab-selected-foreground" => |t| t.color(ON_SURFACE),
    /// Unselected Tab label color (`on-surface-variant-summary`).
    TAB_FOREGROUND: Color = "tab-foreground" => |t| t.color(ON_SURFACE_VARIANT_SUMMARY),
    /// TabRow outer corner radius (`13px`, exact `TabRowWithContour` 8 + 5).
    TAB_ROW_RADIUS: Length = "tab-row-radius" => |t| t.length(RADIUS_MD) + 1.0,
    /// Individual Tab indicator corner radius (`8px`, exact `TabRow.kt:586`).
    TAB_RADIUS: Length = "tab-radius" => |t| t.max(t.length(RADIUS_SM) - 2.0, t.px(0.0)),
    /// TabRow inner contour padding (`5px`, exact `TabRowWithContour`).
    TAB_ROW_PADDING: Length = "tab-row-padding" => |t| t.length(SPACING) * 1.25,
    /// Tab height in contour mode (`35px`, giving `45px` total height matching `TabRow.kt:576`).
    TAB_HEIGHT: Length = "tab-height" => |t| t.px(35.0),
    /// Tab label font size (`14px`, `TabRow.kt` `body2`).
    TAB_FONT_SIZE: Length = "tab-font-size" => |t| t.length(TEXT_BODY2),
}

/// Visual presentation mode of [`TabRow`] (`TabRow.kt` + `GlassTabRow.kt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TabRowVariant {
    /// Borderless `TabRow` (`outline` border on unselected tabs, `42px` height).
    Default,
    /// Contoured `TabRowWithContour` (`45px` outer pill track, `8px` inner pill).
    #[default]
    Contour,
    /// OS4 `GlassTabRow` primary individual floating pills (`40px`, no track).
    Glass,
    /// OS4 `GlassTabRow` neutral individual floating pills (`35px`, no track).
    GlassNeutral,
    /// OS4 `GlassSegmentedTabRow` (`40px` full-pill track with continuous drag scrub).
    GlassSegmented,
}

nsh_core::static_reactive!(TabRowVariant: TabRowVariant);

impl TabRowVariant {
    fn uses_sliding_indicator(self) -> bool {
        matches!(self, Self::Default | Self::Contour | Self::GlassSegmented)
    }

    /// Exact `TabRow.kt` vs `GlassTabRow.kt`: ONLY OS4 `GlassSegmentedTabRow` supports
    /// continuous horizontal drag-scrubbing; standard `TabRow` & `TabRowWithContour` are click-only.
    fn supports_drag_scrub(self) -> bool {
        matches!(self, Self::GlassSegmented)
    }

    fn is_individual_pills(self) -> bool {
        matches!(self, Self::Glass | Self::GlassNeutral)
    }
}

#[derive(Clone)]
struct TabSlotMeta {
    id: u64,
    value: SharedString,
    x: f32,
}

#[derive(Clone, Copy)]
struct TabRowCtx {
    value: Prop<SharedString>,
    mode: Memo<TabRowVariant>,
    scrollable: Prop<bool>,
    active: Signal<Option<(u64, ElementRef)>>,
    meta: Stored<Vec<TabSlotMeta>>,
    drag_pill: GlassDragPill,
    cx: Scope<TabRowEvent>,
}

impl TabRowCtx {
    fn value_for_id(self, id: u64) -> Option<SharedString> {
        self.meta
            .with(|list| list.iter().find(|m| m.id == id).map(|m| m.value.clone()))
    }

    fn slot_x_for_id(self, id: u64) -> f32 {
        self.meta
            .with(|list| list.iter().find(|m| m.id == id).map_or(0.0, |m| m.x))
    }
}

/// The props of [`TabRow`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabRowProps {
    /// Currently selected tab value (controlled).
    pub value: Prop<SharedString>,
    /// Renders the Miuix `TabRowWithContour` outer pill container (`true` by default).
    /// Set to `false` for borderless `TabRow`, or override via `variant`.
    #[prop(default = true)]
    pub contour: Prop<bool>,
    /// Explicit visual presentation (`"default"`, `"contour"`, `"glass"`, `"glassNeutral"`, `"glassSegmented"`).
    pub variant: Prop<Option<TabRowVariant>>,
    /// Enables horizontal scrolling for long tab sets (e.g. 6+ tabs).
    #[prop(default)]
    pub scrollable: Prop<bool>,
    /// Accessible label for the tab list.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Child [`Tab`] items.
    pub children: Prop<Children>,
}

/// Events emitted by [`TabRow`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabRowEvent {
    /// Emitted when a tab is selected (on tap release, drag-scrub release, or keyboard activation).
    #[args(value)]
    Change(SharedString),
}

/// Miuix segmented & glass tab row with persistent spring indicator and continuous
/// horizontal drag-scrub selection (`GlassTabRow.kt:863-1060`).
#[component]
pub fn TabRow(props: TabRowProps, cx: Scope<TabRowEvent>) -> impl IntoElement {
    let t = theme();
    let active = signal(None::<(u64, ElementRef)>);
    let contour = props.contour;
    let variant_prop = props.variant;
    let scrollable = props.scrollable;
    let mode = computed(move || {
        variant_prop.get().unwrap_or_else(|| {
            if contour.get() {
                TabRowVariant::Contour
            } else {
                TabRowVariant::Default
            }
        })
    });

    let meta = stored(Vec::<TabSlotMeta>::new());
    let drag_pill = GlassDragPill::new();

    let ctx = TabRowCtx {
        value: props.value,
        mode,
        scrollable,
        active,
        meta,
        drag_pill,
        cx,
    };
    provide_context(ctx);

    let padding = move || match mode.get() {
        TabRowVariant::Contour => t.length(TAB_ROW_PADDING),
        TabRowVariant::GlassSegmented => px(3.0),
        _ => px(0.0),
    };
    let indicator_radius = move || match mode.get() {
        TabRowVariant::Contour => t.length(TAB_RADIUS),
        TabRowVariant::GlassSegmented => t.length(RADIUS_FULL),
        _ => t.length(RADIUS_MD),
    };

    // Standard `Default` & `Contour` click-only sliding indicator (`.follow()`).
    let follow_indicator = view()
        .test_id("tab-row-indicator")
        .absolute()
        .top(padding)
        .bottom(padding)
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .follow(move || active.get().map(|(_, el)| el))
        .follow_transition(move || {
            (!reduce_motion()).then_some(MotionTokens::tab_indicator_transition())
        })
        .style_when(
            move || {
                let m = mode.get();
                !m.uses_sliding_indicator()
                    || m == TabRowVariant::GlassSegmented
                    || active.get().is_none()
            },
            |s| s.hidden(),
        )
        .rounded(indicator_radius)
        .bg(move || t.color(TAB_SELECTED_BACKGROUND));

    // OS4 `GlassSegmentedTabRow` dual-edge liquid pill indicator driven by shared `GlassDragPill`.
    let glass_drag_indicator = view()
        .test_id("tab-row-glass-indicator")
        .absolute()
        .top(px(3.0))
        .bottom(px(3.0))
        .left(move || px(drag_pill.pill_x.get()))
        .w(move || px(drag_pill.pill_w.get()))
        .origin_center()
        .scale(move || drag_pill.pill_scale.get())
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .style_when(
            move || mode.get() != TabRowVariant::GlassSegmented || drag_pill.pill_w.get() < 1.0,
            |s| s.hidden(),
        )
        .rounded(move || t.length(RADIUS_FULL))
        .bg(move || {
            if drag_pill.pressed.get() || drag_pill.dragging.get() {
                t.color(GLASS_NAV_INDICATOR_PRESSED)
            } else {
                t.color(GLASS_NAV_INDICATOR_BACKGROUND)
            }
        });

    let tabs_ref = element_ref();
    let tabs_inner = base_tabs()
        .element_ref(&tabs_ref)
        .accessibility_label(props.accessibility_label)
        .on_layout(move |_: &Bounds<Points>| {
            spawn(async move {
                if let Some(m) = tabs_ref.measure().await {
                    drag_pill.set_track_page_x(m.page.x.0);
                }
            });
        })
        .relative()
        .w_full()
        .flex_row()
        .items_center()
        .gap(move || match mode.get() {
            TabRowVariant::Contour => px(5.0),
            TabRowVariant::GlassSegmented => px(8.0),
            TabRowVariant::Glass | TabRowVariant::GlassNeutral => px(12.0),
            TabRowVariant::Default => px(9.0),
        })
        .p(padding)
        .rounded(move || match mode.get() {
            TabRowVariant::Contour => t.length(TAB_ROW_RADIUS),
            TabRowVariant::GlassSegmented => t.length(RADIUS_FULL),
            _ => t.length(RADIUS_MD),
        })
        .bg(move || match mode.get() {
            TabRowVariant::Contour => t.color(TAB_ROW_BACKGROUND),
            TabRowVariant::GlassSegmented => t.color(GLASS_NAV_BAR_BACKGROUND),
            TabRowVariant::Default => t.color(SURFACE),
            TabRowVariant::Glass | TabRowVariant::GlassNeutral => t.eval_color(&TRANSPARENT),
        })
        .style_when(
            move || mode.get() == TabRowVariant::GlassSegmented,
            move |s| {
                s.backdrop_blur(px(22.0))
                    .backdrop_saturate(1.35)
                    .border(px(1.0))
                    .border_color(move || t.color(GLASS_EDGE_STROKE))
            },
        )
        .child(follow_indicator)
        .child(glass_drag_indicator)
        .child(props.children);

    let hlock = HorizontalLockGuard::new();
    let track_host = view()
        .w_full()
        .on_touch(move |ev: &nsh_core::TouchEvent| {
            let can_lock = scrollable.get_untracked() || mode.get_untracked().supports_drag_scrub();
            hlock.on_touch(ev.phase, can_lock);
            if !mode.get_untracked().supports_drag_scrub() {
                return;
            }
            if matches!(
                ev.phase,
                nsh_core::TouchPhase::End | nsh_core::TouchPhase::Cancel
            ) {
                drag_pill.on_touch_end_without_drag();
            }
        })
        .claim_touches(
            TouchClaim::on_pan(
                PanActivation::default()
                    .active_offset_x(px(4.0))
                    .fail_offset_y(px(10.0)),
            )
            .ask(move |req: &ClaimRequest| {
                if !scrollable.get_untracked() && mode.get_untracked().supports_drag_scrub() {
                    req.claim();
                }
            }),
        )
        .keep_touches(true)
        .on_responder_grant(move |ev: &ResponderEvent| {
            drag_pill.on_drag_start(ev.page.x.0, ev.gesture.delta.x.0);
        })
        .on_responder_move(move |ev: &ResponderEvent| {
            drag_pill.on_drag_move(ev.page.x.0);
        })
        .on_responder_release(move |ev: &ResponderEvent| {
            if let Some(dest_id) = drag_pill.on_drag_end(ev.page.x.0, false)
                && let Some(dest_val) = ctx.value_for_id(dest_id)
                && dest_val != ctx.value.get_untracked()
            {
                ctx.cx.emit(TabRowEvent::Change(dest_val));
            }
        })
        .on_responder_terminate(move |ev: &ResponderEvent| {
            let _ = drag_pill.on_drag_end(ev.page.x.0, true);
        })
        .child(tabs_inner);

    if scrollable.get_untracked() {
        scroll()
            .horizontal()
            .scrollbar(false)
            .w_full()
            .child(track_host)
            .into_element()
    } else {
        track_host.into_element()
    }
}

/// The props of [`Tab`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabProps {
    /// Unique value identifying this tab within its [`TabRow`].
    pub value: Prop<SharedString>,
    /// Disables selecting this tab.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible label when no text child is supplied.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Tab label children.
    pub children: Prop<Children>,
}

/// Individual tab pill inside a [`TabRow`].
#[component]
pub fn Tab(props: TabProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let row = use_context::<TabRowCtx>();
    let value = props.value;
    let disabled = props.disabled;
    let selected = move || row.is_some_and(|r| r.value.get() == value.get());
    let mode = move || row.map_or(TabRowVariant::Contour, |r| r.mode.get());
    let is_scrollable = move || row.is_some_and(|r| r.scrollable.get());
    let target = element_ref();
    let id = NEXT_TAB_ID.fetch_add(1, Ordering::Relaxed);
    // Exact `MiuixIndication.kt`: zero press-shrink bounce on Tab pills.
    let press_ctrl = PressController::indication();

    if let Some(r) = row {
        r.meta.with(|list| {
            list.push(TabSlotMeta {
                id,
                value: value.get_untracked(),
                x: 0.0,
            });
        });
    }

    // Keep slot value/disabled synced and register active ref + settled `GlassDragPill` id.
    effect(move || {
        let val = value.get();
        let _dis = disabled.get();
        if let Some(r) = row {
            r.meta.with(|list| {
                if let Some(slot) = list.iter_mut().find(|s| s.id == id) {
                    slot.value = val.clone();
                }
            });
            if selected() {
                r.active.set(Some((id, target)));
                r.drag_pill.set_settled(id, false);
            }
        }
    });
    cleanup(move || {
        if let Some(r) = row {
            r.meta.with(|list| list.retain(|s| s.id != id));
            r.drag_pill.remove_slot(id);
            if r.active.get_untracked().is_some_and(|(cur, _)| cur == id) {
                r.active.set(None);
            }
        }
    });

    let is_pressed_here = move || {
        let Some(r) = row else {
            return false;
        };
        let Some(p_idx) = r.drag_pill.active_drag_idx.get() else {
            return false;
        };
        r.meta
            .with(|list| list.get(p_idx).is_some_and(|s| s.id == id))
    };

    let font_size = move || match mode() {
        TabRowVariant::Default => t.length(TEXT_BODY1),
        _ => t.length(TAB_FONT_SIZE),
    };
    let tab_height = move || match mode() {
        TabRowVariant::Default => px(42.0),
        TabRowVariant::Contour => t.length(TAB_HEIGHT),
        TabRowVariant::Glass => px(40.0),
        TabRowVariant::GlassNeutral => px(35.0),
        TabRowVariant::GlassSegmented => px(34.0),
    };
    let tab_radius = move || match mode() {
        TabRowVariant::Contour => t.length(TAB_RADIUS),
        TabRowVariant::Default => t.length(RADIUS_MD),
        TabRowVariant::Glass | TabRowVariant::GlassNeutral | TabRowVariant::GlassSegmented => {
            t.length(RADIUS_FULL)
        }
    };
    let pill_bg = move || match mode() {
        TabRowVariant::Glass => {
            if selected() {
                t.color(PRIMARY)
            } else {
                t.force_color(AdaptiveColor::new(rgba(0xffffffc8), rgba(0xffffff11)))
            }
        }
        TabRowVariant::GlassNeutral => {
            if selected() {
                t.force_color(AdaptiveColor::new(rgba(0x383838ff), rgba(0xe6e6e6ff)))
            } else {
                t.force_color(AdaptiveColor::new(rgba(0x0000000f), rgba(0xffffff11)))
            }
        }
        _ => AdaptiveColor::TRANSPARENT,
    };
    let fg = move || match mode() {
        TabRowVariant::Glass => {
            if selected() {
                t.color(ON_PRIMARY)
            } else {
                t.color(ON_SURFACE_VARIANT_SUMMARY)
            }
        }
        TabRowVariant::GlassNeutral => {
            if selected() {
                t.force_color(AdaptiveColor::new(rgba(0xffffffff), rgba(0x000000ff)))
            } else {
                t.color(ON_SURFACE)
            }
        }
        TabRowVariant::GlassSegmented => {
            if selected() && t.is_monet() {
                t.color(PRIMARY)
            } else {
                t.color(ON_SURFACE)
            }
        }
        TabRowVariant::Default | TabRowVariant::Contour => {
            if selected() {
                t.color(TAB_SELECTED_FOREGROUND)
            } else {
                t.color(TAB_FOREGROUND)
            }
        }
    };

    // Wrapper `view()` captures touch-start immediately (even when `base_tab()` owns press)
    // so horizontal drag-scrub always has the exact slot-local `down_x` and `down_page_x`.
    view()
        .element_ref(&target)
        .style_when(move || !is_scrollable(), |s| s.flex_1().min_w(px(0.0)))
        .style_when(is_scrollable, move |s| {
            s.flex_shrink_0().min_w(move || {
                if mode() == TabRowVariant::Default {
                    px(76.0)
                } else {
                    px(62.0)
                }
            })
        })
        .on_layout(move |b: &Bounds<Points>| {
            press_ctrl.record_layout(b);
            if let Some(r) = row {
                r.meta.with(|list| {
                    if let Some(slot) = list.iter_mut().find(|s| s.id == id) {
                        slot.x = b.origin.x.0;
                    }
                    list.sort_by(|a, b| a.x.total_cmp(&b.x));
                });
                r.drag_pill.upsert_slot(DragSlot {
                    id,
                    x: b.origin.x.0,
                    w: b.size.width.0,
                    disabled: disabled.get_untracked(),
                });
            }
        })
        .on_touch(move |ev: &nsh_core::TouchEvent| {
            let is_pill = mode().is_individual_pills();
            match ev.phase {
                nsh_core::TouchPhase::Start => {
                    if is_pill && !disabled.get_untracked() {
                        press_ctrl.down(true);
                    }
                    if let Some(r) = row
                        && r.mode.get_untracked().supports_drag_scrub()
                        && let Some(p) = ev.points.first()
                    {
                        r.drag_pill
                            .on_touch_start(r.slot_x_for_id(id) + p.location.x.0, p.page.x.0);
                    }
                }
                nsh_core::TouchPhase::End | nsh_core::TouchPhase::Cancel => {
                    if is_pill {
                        press_ctrl.up();
                    }
                    if let Some(r) = row {
                        r.drag_pill.on_touch_end_without_drag();
                    }
                }
                _ => {}
            }
        })
        .child(
            press_ctrl.bind(
                base_tab()
                    .w_full()
                    .selected(selected)
                    .disabled(disabled)
                    .accessibility_label(props.accessibility_label)
                    .on_mouse_enter(move |_: &MouseEvent| {
                        // Exact `TabRow.kt:100,211`: `indication = null` on standard `Default` &
                        // `Contour` tabs (only individual `Glass` / `GlassNeutral` pills hover).
                        if mode().is_individual_pills() {
                            press_ctrl.hover_enter(!disabled.get_untracked() && !selected());
                        }
                    })
                    .on_mouse_leave(move |_: &MouseEvent| {
                        if mode().is_individual_pills() {
                            press_ctrl.hover_leave();
                        }
                    })
                    .on_press(move || {
                        if disabled.get_untracked() {
                            return;
                        }
                        if let Some(r) = row {
                            if r.drag_pill.dragging.get_untracked()
                                || r.drag_pill.take_drag_claimed()
                            {
                                return;
                            }
                            r.drag_pill.on_touch_end_without_drag();
                            let next = value.get_untracked();
                            if next != r.value.get_untracked() {
                                r.cx.emit(TabRowEvent::Change(next));
                            }
                        }
                    })
                    .relative()
                    .overflow_hidden()
                    .h(tab_height)
                    .px(move || match mode() {
                        TabRowVariant::Contour => px(4.0),
                        TabRowVariant::Default => px(12.0),
                        _ => px(16.0),
                    })
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .rounded(tab_radius)
                    .bg(pill_bg)
                    // Exact `TabRow.kt:346-351`: 1dp `outline` border on unselected borderless tabs.
                    .border(move || {
                        if mode() == TabRowVariant::Default && !selected() {
                            px(1.0)
                        } else {
                            px(0.0)
                        }
                    })
                    .border_color(move || t.color(OUTLINE))
                    .text_color(fg)
                    .style_when(
                        move || mode() == TabRowVariant::GlassSegmented && is_pressed_here(),
                        |s| s.opacity(0.6_f32),
                    )
                    .disabled_style(move |s| s.opacity(move || t.number(OPACITY_DISABLED)))
                    .child(when(
                        move || {
                            let m = mode();
                            m.is_individual_pills() && !selected()
                        },
                        move || press_ctrl.indication_overlay(),
                    ))
                    .children_each(props.children, move |child, _| {
                        if child.is_text() {
                            text("")
                                .pointer_events(PointerEvents::None)
                                .text_size(font_size)
                                .line_height(move || line_height(font_size()))
                                .font_weight(FontWeight::NORMAL)
                                .style_when(selected, move |s| s.font_weight(bold(t)))
                                .text_color(fg)
                                .truncate()
                                .child(child)
                                .into_element()
                        } else {
                            child.into_element()
                        }
                    }),
            ),
        )
}
