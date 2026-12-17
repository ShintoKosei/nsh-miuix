//! `TabRow` and `Tab`: Miuix segmented & floating tab selector aligned 1:1 with
//! `compose-miuix-ui/miuix` `TabRow.kt` and `GlassTabRow.kt`:
//! - Exact `calculateTabWidth` (`TabRow.kt:533-564`) adaptive equal-width filling on wide tracks
//!   and automatic minimum-width horizontal overflow scrolling on narrow viewports (`Default`:
//!   `min_w = 76dp, spacing = 9dp`; `Contour`: `min_w = 62dp, spacing = 5dp`).
//! - Automatic wheel-centering (`scrollToSelected`, `TabRow.kt:481-502`), desktop mouse left-drag
//!   & touch drag scrolling with inertia decay, horizontal wheel support, and `overscroll_damped`
//!   rubber-band boundary bounce (`overScrollHorizontal`).
//! - Unified OS4 `GlassSegmentedTabRow` dual-edge liquid drag-scrub (`GlassDragPill`).

use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use nsh_base::{tab as base_tab, tabs as base_tabs};
use nsh_core::{
    PanActivation,
    element::ElementRef,
    prelude::*,
    time::{Instant, now},
};

use crate::{
    components::{nav_transition::HorizontalLockGuard, scroll_area::overscroll_damped},
    foundation::{
        drag_pill::{DragSlot, GlassDragPill, glass_nav_indicator_fill},
        icon::provide_text_color,
        motion::{FrameDriver, MotionTokens, SpringChannel, SpringSpec},
        press::PressController,
        typography::{bold, line_height},
    },
    theme::{
        TRANSPARENT,
        seeds::SPACING,
        semantic::{
            GLASS_EDGE_STROKE, GLASS_NAV_BAR_BACKGROUND, ON_PRIMARY, ON_SURFACE,
            ON_SURFACE_VARIANT_SUMMARY, OPACITY_DISABLED, OUTLINE, PRIMARY, RADIUS_FULL, RADIUS_MD,
            RADIUS_SM, SURFACE, SURFACE_CONTAINER, TEXT_BODY1, TEXT_BODY2,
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

    fn is_adaptive_scrollable(self) -> bool {
        matches!(self, Self::Default | Self::Contour)
    }

    /// Exact `TabRow.kt` vs `GlassTabRow.kt`: ONLY OS4 `GlassSegmentedTabRow` supports
    /// continuous horizontal drag-scrubbing; standard `TabRow` & `TabRowWithContour` use
    /// click selection + horizontal track scroll when overflowing.
    fn supports_drag_scrub(self) -> bool {
        matches!(self, Self::GlassSegmented)
    }

    fn is_individual_pills(self) -> bool {
        matches!(self, Self::Glass | Self::GlassNeutral)
    }
}

/// Exact `TabRow.kt:533-564` `calculateTabWidth` helper: equal-width fill when `ideal >= min_w`,
/// clamped at `min_w` (triggering smooth horizontal overflow scroll) when narrow.
#[inline]
fn compute_adaptive_metrics(
    mode: TabRowVariant,
    tab_count: usize,
    inner_w: f32,
    scale: f32,
) -> (f32, f32, f32, f32) {
    let (min_w, spacing) = match mode {
        TabRowVariant::Default => (76.0 * scale, 9.0 * scale),
        TabRowVariant::Contour => (62.0 * scale, 5.0 * scale),
        _ => (62.0 * scale, 8.0 * scale),
    };
    if tab_count == 0 {
        return (min_w, spacing, 0.0, 0.0);
    }
    let total_spacing = (tab_count.saturating_sub(1) as f32) * spacing;
    let tab_w = if inner_w <= 1.0 {
        min_w
    } else {
        let avail = inner_w - total_spacing;
        if avail <= 0.0 {
            min_w
        } else {
            (avail / (tab_count as f32)).max(min_w)
        }
    };
    let content_w = (tab_count as f32) * tab_w + total_spacing;
    let max_scroll = if inner_w > 1.0 {
        (content_w - inner_w).max(0.0)
    } else {
        0.0
    };
    (tab_w, spacing, content_w, max_scroll)
}

#[derive(Clone)]
struct TabSlotMeta {
    id: u64,
    order: usize,
    value: SharedString,
    x: f32,
}

#[derive(Clone, Copy)]
struct TabRowCtx {
    value: Prop<SharedString>,
    mode: Memo<TabRowVariant>,
    viewport_w: Signal<f32>,
    tab_count: Signal<usize>,
    adaptive_tab_w: Memo<f32>,
    active: Signal<Option<(u64, ElementRef)>>,
    meta: Stored<Vec<TabSlotMeta>>,
    order_seq: Stored<usize>,
    drag_pill: GlassDragPill,
    scroll_dragging: Signal<bool>,
    scroll_drag_claimed: Stored<bool>,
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

    fn index_for_value(self, val: &str) -> Option<usize> {
        self.meta.with(|list| {
            let mut ordered: Vec<(usize, &str)> =
                list.iter().map(|m| (m.order, m.value.as_str())).collect();
            ordered.sort_by_key(|(o, _)| *o);
            ordered.iter().position(|(_, v)| *v == val)
        })
    }

    fn take_scroll_drag_claimed(self) -> bool {
        self.scroll_drag_claimed.replace(false)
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
    /// Retained for backward compatibility; `Default` and `Contour` automatically fill available
    /// width when wide and enable smooth centered horizontal scrolling when narrow (`TabRow.kt`).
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

/// Miuix segmented & glass tab row with exact `calculateTabWidth` adaptive filling,
/// wheel-centered overflow scrolling with drag/inertia/rubber-band bounce (`TabRow.kt`),
/// and continuous horizontal liquid drag-scrub (`GlassTabRow.kt`).
#[component]
pub fn TabRow(props: TabRowProps, cx: Scope<TabRowEvent>) -> impl IntoElement {
    let t = theme();
    let _legacy_scrollable = props.scrollable;
    let active = signal(None::<(u64, ElementRef)>);
    let contour = props.contour;
    let variant_prop = props.variant;
    let mode = computed(move || {
        variant_prop.get().unwrap_or_else(|| {
            if contour.get() {
                TabRowVariant::Contour
            } else {
                TabRowVariant::Default
            }
        })
    });

    let viewport_w = signal(0.0_f32);
    let tab_count = signal(0_usize);
    let meta = stored(Vec::<TabSlotMeta>::new());
    let order_seq = stored(0_usize);
    let drag_pill = GlassDragPill::new(34.0);

    let metrics = computed(move || {
        compute_adaptive_metrics(
            mode.get(),
            tab_count.get(),
            viewport_w.get(),
            t.scale_factor(),
        )
    });
    let adaptive_tab_w = computed(move || metrics.get().0);

    // Controlled horizontal overflow scroll + rubber-band overscroll state for `Default`/`Contour`.
    let scroll_x_sig = signal(0.0_f32);
    let overscroll_sig = signal(0.0_f32);
    let scroll_dragging = signal(false);
    let scroll_drag_claimed = stored(false);
    let scroll_ch = stored(SpringChannel::settled(0.0).with_threshold(0.25));
    let overscroll_ch = stored(SpringChannel::settled(0.0).with_threshold(0.25));
    let inertia_vel = stored(0.0_f32);
    let inertia_active = stored(false);
    let scroll_driver = FrameDriver::new();

    let drag_start_scroll = stored(0.0_f32);
    let drag_start_os = stored(0.0_f32);
    let drag_last_move_at = stored(None::<Instant>);

    let ctx = TabRowCtx {
        value: props.value,
        mode,
        viewport_w,
        tab_count,
        adaptive_tab_w,
        active,
        meta,
        order_seq,
        drag_pill,
        scroll_dragging,
        scroll_drag_claimed,
        cx,
    };
    provide_context(ctx);

    let apply_scroll_pos = move |sx: f32, os: f32| {
        if (scroll_x_sig.get_untracked() - sx).abs() > 0.15 {
            scroll_x_sig.set(sx);
        }
        if (overscroll_sig.get_untracked() - os).abs() > 0.15 {
            overscroll_sig.set(os);
        }
    };

    let run_scroll_driver = move || {
        scroll_driver.start(move |dt| {
            let max_s = metrics.get_untracked().3;
            let vw = viewport_w.get_untracked().max(180.0);
            let mut moving = false;

            if inertia_active.get() {
                let v = inertia_vel.get();
                let next_v = v * (-4.8 * dt).exp();
                let cur_s = scroll_ch.with(|c| c.value);
                let next_s = cur_s + v * dt;
                if next_s < 0.0 {
                    scroll_ch.with(|c| c.snap(0.0));
                    inertia_active.replace(false);
                    inertia_vel.replace(0.0);
                    overscroll_ch.with(|c| {
                        c.value = 0.0;
                        c.velocity = (-v * 0.28).clamp(0.0, 900.0);
                        c.set_target(0.0, SpringSpec::folme(0.85, 0.35));
                    });
                    moving = true;
                } else if next_s > max_s {
                    scroll_ch.with(|c| c.snap(max_s));
                    inertia_active.replace(false);
                    inertia_vel.replace(0.0);
                    overscroll_ch.with(|c| {
                        c.value = 0.0;
                        c.velocity = (-v * 0.28).clamp(-900.0, 0.0);
                        c.set_target(0.0, SpringSpec::folme(0.85, 0.35));
                    });
                    moving = true;
                } else if next_v.abs() < 18.0 {
                    scroll_ch.with(|c| c.snap(next_s.clamp(0.0, max_s)));
                    inertia_active.replace(false);
                    inertia_vel.replace(0.0);
                } else {
                    scroll_ch.with(|c| c.snap(next_s));
                    inertia_vel.replace(next_v);
                    moving = true;
                }
            } else {
                let s_moving = scroll_ch.with(|c| {
                    let m = c.step(dt);
                    c.value = c.value.clamp(0.0, max_s);
                    m
                });
                moving |= s_moving;
            }

            let os_moving = overscroll_ch.with(|c| {
                let m = c.step(dt);
                let limit = vw * 0.45;
                c.value = c.value.clamp(-limit, limit);
                m
            });
            moving |= os_moving;

            let sx = scroll_ch.with(|c| c.value.clamp(0.0, max_s));
            let os = overscroll_ch.with(|c| c.value);
            if !moving {
                scroll_x_sig.set(sx);
                overscroll_sig.set(os);
            } else {
                apply_scroll_pos(sx, os);
            }
            moving
        });
    };

    // Wheel-centering auto-scroll (`TabRow.kt:481-502`) whenever selection, width, or count changes.
    let scroll_sync_key = computed(move || {
        (
            props.value.get(),
            viewport_w.get().round() as i32,
            tab_count.get(),
            mode.get(),
        )
    });
    let prev_sel_val = stored(Option::<SharedString>::None);
    let prev_vw_i = stored(0_i32);
    effect(move || {
        let (sel_val, vw_i, _cnt, cur_mode) = scroll_sync_key.get();
        let vw_changed = prev_vw_i.replace(vw_i) != vw_i;
        let sel_changed = prev_sel_val.with(|prev| prev.as_deref() != Some(sel_val.as_str()));
        prev_sel_val.replace(Some(sel_val.clone()));

        if !cur_mode.is_adaptive_scrollable() || scroll_dragging.get_untracked() {
            return;
        }
        let (tab_w, spacing, _content_w, max_s) = metrics.get_untracked();
        let inner_w = viewport_w.get_untracked();
        untracked(|| {
            if max_s <= 0.5 || inner_w <= 1.0 {
                scroll_driver.stop();
                inertia_active.replace(false);
                scroll_ch.with(|c| c.snap(0.0));
                overscroll_ch.with(|c| c.snap(0.0));
                scroll_x_sig.set(0.0);
                overscroll_sig.set(0.0);
                return;
            }
            let target = ctx
                .index_for_value(sel_val.as_str())
                .map(|idx| {
                    let center = (idx as f32) * (tab_w + spacing) + tab_w * 0.5;
                    (center - inner_w * 0.5).clamp(0.0, max_s)
                })
                .unwrap_or_else(|| scroll_x_sig.get_untracked().clamp(0.0, max_s));

            let snap_now = !sel_changed || vw_changed || reduce_motion();
            inertia_active.replace(false);
            inertia_vel.replace(0.0);
            overscroll_ch.with(|c| c.snap(0.0));
            overscroll_sig.set(0.0);

            if snap_now {
                scroll_driver.stop();
                scroll_ch.with(|c| c.snap(target));
                scroll_x_sig.set(target);
            } else {
                scroll_ch.with(|c| c.set_target(target, SpringSpec::folme(0.95, 0.32)));
                run_scroll_driver();
            }
        });
    });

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
    let row_content_h = move || match mode.get() {
        TabRowVariant::Default => px(42.0 * t.scale_factor()),
        TabRowVariant::Contour => t.length(TAB_HEIGHT),
        _ => px(0.0),
    };

    // Standard `Default` & `Contour` click-only sliding indicator (`.follow()` inside the
    // scrolling track so it stays glued to the selected tab and clips cleanly inside Contour's 5px pad).
    let follow_indicator = view()
        .test_id("tab-row-indicator")
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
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

    // OS4 `GlassSegmentedTabRow` zero-Taffy-relayout 3-piece GPU liquid pill indicator.
    let glass_drag_indicator = drag_pill.render_gpu_pill(
        3.0,
        Some("tab-row-glass-indicator"),
        move || mode.get() == TabRowVariant::GlassSegmented,
        move || glass_nav_indicator_fill(t, drag_pill.pressed.get() || drag_pill.dragging.get()),
    );

    let is_adaptive = move || mode.get().is_adaptive_scrollable();
    let track_gap = move || match mode.get() {
        TabRowVariant::Contour => px(5.0 * t.scale_factor()),
        TabRowVariant::GlassSegmented => px(8.0),
        TabRowVariant::Glass | TabRowVariant::GlassNeutral => px(12.0),
        TabRowVariant::Default => px(9.0 * t.scale_factor()),
    };

    // Inner track carrying tabs + sliding indicator:
    // - In `Default`/`Contour`: positioned horizontally by `(-scroll_x + overscroll_x)` inside the
    //   `overflow_hidden()` viewport so clipped tabs & rubber-band bounce never leak outside `Contour`.
    // - In `Glass*`: normal full-width flex row.
    let inner_track = view()
        .test_id("tab-row-track")
        .relative()
        .flex_row()
        .items_center()
        .gap(track_gap)
        .style_when(move || !is_adaptive(), |s| s.w_full())
        .style_when(is_adaptive, move |s| {
            s.absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(move || px(-scroll_x_sig.get() + overscroll_sig.get()))
                .w(move || {
                    let (_, _, content_w, _) = metrics.get();
                    let vw = viewport_w.get();
                    if vw > 1.0 && content_w > 1.0 {
                        px(content_w.max(vw))
                    } else {
                        px(vw.max(1.0))
                    }
                })
        })
        .child(follow_indicator)
        .child(props.children);

    let viewport_box = view()
        .test_id("tab-row-viewport")
        .relative()
        .w_full()
        .style_when(is_adaptive, move |s| s.h(row_content_h).overflow_hidden())
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 1.0 && (viewport_w.get_untracked() - b.size.width.0).abs() > 0.5 {
                viewport_w.set(b.size.width.0);
            }
        })
        .child(inner_track);

    let hlock = HorizontalLockGuard::new();
    let can_overflow_scroll =
        move || mode.get_untracked().is_adaptive_scrollable() && metrics.get_untracked().3 > 0.5;

    let tabs_outer = base_tabs()
        .accessibility_label(props.accessibility_label)
        .relative()
        .w_full()
        .p(padding)
        .rounded(move || match mode.get() {
            TabRowVariant::Contour => t.length(TAB_ROW_RADIUS),
            TabRowVariant::GlassSegmented => t.length(RADIUS_FULL),
            _ => t.length(RADIUS_MD),
        })
        .style_when(is_adaptive, |s| s.overflow_hidden())
        .bg(move || match mode.get() {
            TabRowVariant::Contour => t.color(TAB_ROW_BACKGROUND),
            TabRowVariant::GlassSegmented => AdaptiveColor::TRANSPARENT,
            TabRowVariant::Default => t.color(SURFACE),
            TabRowVariant::Glass | TabRowVariant::GlassNeutral => t.eval_color(&TRANSPARENT),
        })
        .child(when(
            move || mode.get() == TabRowVariant::GlassSegmented,
            move || {
                view()
                    .absolute()
                    .inset_0()
                    .rounded(move || t.length(RADIUS_FULL))
                    .overflow_hidden()
                    .pointer_events(PointerEvents::None)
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
                        move || t.is_dark(),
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
                    .border(px(0.8))
                    .border_color(move || t.color(GLASS_EDGE_STROKE))
            },
        ))
        .child(glass_drag_indicator)
        .child(viewport_box);

    view()
        .w_full()
        .on_wheel(move |ev: &WheelEvent| {
            if !can_overflow_scroll() {
                return;
            }
            let dx = ev.delta.points(px(36.0)).x.0;
            if dx.abs() < 0.5 {
                return;
            }
            let max_s = metrics.get_untracked().3;
            scroll_driver.stop();
            inertia_active.replace(false);
            let next = (scroll_x_sig.get_untracked() + dx).clamp(0.0, max_s);
            scroll_ch.with(|c| c.snap(next));
            overscroll_ch.with(|c| c.snap(0.0));
            scroll_x_sig.set(next);
            overscroll_sig.set(0.0);
        })
        .on_touch(move |ev: &nsh_core::TouchEvent| {
            let can_lock = can_overflow_scroll() || mode.get_untracked().supports_drag_scrub();
            hlock.on_touch(ev.phase, can_lock);
            if ev.phase == nsh_core::TouchPhase::Start {
                scroll_drag_claimed.replace(false);
            }
            if !mode.get_untracked().supports_drag_scrub() {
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
                    .fail_offset_y(px(10.0)),
            )
            .ask(move |req: &ClaimRequest| {
                if mode.get_untracked().supports_drag_scrub() || can_overflow_scroll() {
                    req.claim();
                }
            }),
        )
        .keep_touches(true)
        .on_responder_grant(move |ev: &ResponderEvent| {
            if mode.get_untracked().supports_drag_scrub() {
                let start_local = ev.location.x.0 - ev.gesture.delta.x.0;
                drag_pill.on_drag_start_local(start_local, ev.gesture.delta.x.0, Some(ev.page.x.0));
            } else if can_overflow_scroll() {
                scroll_driver.stop();
                inertia_active.replace(false);
                inertia_vel.replace(0.0);
                drag_start_scroll.replace(scroll_x_sig.get_untracked());
                drag_start_os.replace(overscroll_sig.get_untracked());
                drag_last_move_at.replace(Some(now()));
                scroll_drag_claimed.replace(true);
                scroll_dragging.set(true);
            }
        })
        .on_responder_move(move |ev: &ResponderEvent| {
            if mode.get_untracked().supports_drag_scrub() {
                drag_pill.on_drag_move_local(ev.gesture.delta.x.0);
            } else if scroll_dragging.get_untracked() {
                drag_last_move_at.replace(Some(now()));
                let max_s = metrics.get_untracked().3;
                let vw = viewport_w.get_untracked().max(180.0);
                let desired = drag_start_scroll.get() - ev.gesture.delta.x.0 - drag_start_os.get();
                let (sx, os) = if desired < 0.0 {
                    (0.0, overscroll_damped(-desired, vw))
                } else if desired > max_s {
                    (max_s, -overscroll_damped(desired - max_s, vw))
                } else {
                    (desired, 0.0)
                };
                scroll_ch.with(|c| c.snap(sx));
                overscroll_ch.with(|c| c.snap(os));
                apply_scroll_pos(sx, os);
            }
        })
        .on_responder_release(move |ev: &ResponderEvent| {
            if mode.get_untracked().supports_drag_scrub() {
                if let Some(dest_id) = drag_pill.on_drag_end_local(ev.gesture.delta.x.0, false)
                    && let Some(dest_val) = ctx.value_for_id(dest_id)
                    && dest_val != ctx.value.get_untracked()
                {
                    ctx.cx.emit(TabRowEvent::Change(dest_val));
                }
            } else if scroll_dragging.get_untracked() {
                scroll_dragging.set(false);
                let cur_os = overscroll_sig.get_untracked();
                let stale = drag_last_move_at.get().is_some_and(|at| {
                    now().saturating_duration_since(at) > Duration::from_millis(80)
                });
                let vx = if stale { 0.0 } else { ev.gesture.vx };
                if cur_os.abs() > 0.5 {
                    if reduce_motion() {
                        overscroll_ch.with(|c| c.snap(0.0));
                        overscroll_sig.set(0.0);
                    } else {
                        overscroll_ch.with(|c| {
                            c.value = cur_os;
                            c.velocity = 0.0;
                            c.set_target(0.0, SpringSpec::folme(0.85, 0.35));
                        });
                        run_scroll_driver();
                    }
                } else if !reduce_motion() && vx.abs() > 40.0 {
                    inertia_vel.replace((-vx).clamp(-2600.0, 2600.0));
                    inertia_active.replace(true);
                    run_scroll_driver();
                }
            }
        })
        .on_responder_terminate(move |ev: &ResponderEvent| {
            if mode.get_untracked().supports_drag_scrub() {
                let _ = drag_pill.on_drag_end_local(ev.gesture.delta.x.0, true);
            } else if scroll_dragging.get_untracked() {
                scroll_dragging.set(false);
                let cur_os = overscroll_sig.get_untracked();
                if cur_os.abs() > 0.5 {
                    if reduce_motion() {
                        overscroll_ch.with(|c| c.snap(0.0));
                        overscroll_sig.set(0.0);
                    } else {
                        overscroll_ch.with(|c| {
                            c.value = cur_os;
                            c.velocity = 0.0;
                            c.set_target(0.0, SpringSpec::folme(0.85, 0.35));
                        });
                        run_scroll_driver();
                    }
                }
            }
        })
        .child(tabs_outer)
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
    let target = element_ref();
    let id = NEXT_TAB_ID.fetch_add(1, Ordering::Relaxed);
    // Exact `MiuixIndication.kt`: zero press-shrink bounce on Tab pills.
    let press_ctrl = PressController::indication();

    if let Some(r) = row {
        let ord = r.order_seq.with(|n| {
            let cur = *n;
            *n += 1;
            cur
        });
        r.meta.with(|list| {
            list.push(TabSlotMeta {
                id,
                order: ord,
                value: value.get_untracked(),
                x: 0.0,
            });
        });
    }

    // Keep slot count/value synced and register active ref + settled `GlassDragPill` id.
    effect(move || {
        let val = value.get();
        let _dis = disabled.get();
        let is_sel = selected();
        if let Some(r) = row {
            untracked(|| {
                let next_count = r.meta.with(|list| {
                    if let Some(slot) = list.iter_mut().find(|s| s.id == id) {
                        slot.value = val.clone();
                    }
                    list.len()
                });
                if r.tab_count.get_untracked() != next_count {
                    r.tab_count.set(next_count);
                }
                if is_sel {
                    r.active.set(Some((id, target)));
                    r.drag_pill.set_settled(id, false);
                }
            });
        }
    });
    cleanup(move || {
        if let Some(r) = row {
            let next_count = r.meta.with(|list| {
                list.retain(|s| s.id != id);
                list.len()
            });
            let _ = r.tab_count.try_set(next_count);
            r.drag_pill.remove_slot(id);
            if r.active.get_untracked().is_some_and(|(cur, _)| cur == id) {
                let _ = r.active.try_set(None);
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
        TabRowVariant::Default => px(42.0 * t.scale_factor()),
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

    let uses_adaptive_width =
        move || mode().is_adaptive_scrollable() && row.is_some_and(|r| r.viewport_w.get() > 1.0);

    // Wrapper `view()` captures touch-start immediately (even when `base_tab()` owns press)
    // so horizontal drag-scrub always has the exact slot-local `down_x`.
    view()
        .element_ref(&target)
        .style_when(
            move || !uses_adaptive_width(),
            |s| s.flex_1().min_w(px(0.0)),
        )
        .style_when(uses_adaptive_width, move |s| {
            s.flex_shrink_0()
                .w(move || px(row.map_or(62.0, |r| r.adaptive_tab_w.get())))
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
                // For `GlassSegmented` outer container (`p = 3px`), slots sit inside `viewport_box`
                // shifted by +3px relative to `tabs_outer`.
                let pad_off = if r.mode.get_untracked() == TabRowVariant::GlassSegmented {
                    3.0
                } else {
                    0.0
                };
                r.drag_pill.upsert_slot(DragSlot {
                    id,
                    x: b.origin.x.0 + pad_off,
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
                            .on_touch_start(r.slot_x_for_id(id) + 3.0 + p.location.x.0, p.page.x.0);
                    }
                }
                nsh_core::TouchPhase::End | nsh_core::TouchPhase::Cancel => {
                    if is_pill {
                        press_ctrl.up();
                    }
                    if let Some(r) = row {
                        r.drag_pill
                            .on_touch_end_without_drag(ev.phase == nsh_core::TouchPhase::Cancel);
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
                                || r.scroll_dragging.get_untracked()
                                || r.take_scroll_drag_claimed()
                            {
                                return;
                            }
                            r.drag_pill.on_touch_end_without_drag(false);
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
