//! `ScrollArea` and `ScrollSync`: Miuix smooth native scroll container with
//! zero-bridge UI-thread `TopAppBar` scroll sync, desktop `smooth_wheel` gliding,
//! and vertical `OverScroll.kt` cubic-damped elastic rebound physics.

use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

pub use nsh_base::ScrollbarMode;
use nsh_base::{
    ScrollbarEntrance, ScrollbarLook, ScrollbarMotion, ScrollbarTarget, ScrollbarTheme,
    scrollbar as base_scrollbar,
};
use nsh_core::{
    Haptic, KeyboardDismissMode, TouchEvent, TouchPhase, WheelEvent,
    element::{
        AnimatedValue, ClaimRequest, ElementRef, LayoutTransition, ResponderEvent, ScrollEvent,
        TouchClaim, animated_value, dismiss_keyboard, haptic, os,
    },
    geometry::Axis,
    platform::Os,
    prelude::*,
    time::{Instant, now},
};

use crate::{
    components::{
        nav_transition::{HorizontalControlLock, HorizontalLockGuard},
        scaffold::ScaffoldContentContext,
    },
    foundation::{
        class::Classes,
        motion::{FrameDriver, MotionTokens},
    },
    theme::{TRANSPARENT, Theme, seeds::SPACING, semantic::ON_SURFACE, theme},
    tokens,
};

tokens! {
    /// Scrollbar track fill (`transparent` — Miuix draws the thumb only).
    SCROLLBAR_TRACK: Color = "scrollbar-track" => |_t| TRANSPARENT,
    /// Scrollbar hit strip thickness (`14px` so `4px -> 7px` thumb expands smoothly with `3.46px` end inset).
    SCROLLBAR_WIDTH: Length = "scrollbar-width" => |t| t.length(SPACING) * 3.5,
    /// Trailing edge padding of the scrollbar thumb (`3.46px`, exact `ScrollBarDefaults`).
    SCROLLBAR_PADDING: Length = "scrollbar-padding" => |t| t.length(SPACING) * 0.865,
    /// Resting Miuix scrollbar thumb fill (`on-surface` at 22% alpha for clear desktop legibility).
    SCROLLBAR_THUMB: Color = "scrollbar-thumb" => |t| t.color(ON_SURFACE).opacity(0.22),
    /// Hovered/dragged scrollbar thumb fill (`on-surface` at 48% alpha for crisp interactive feedback).
    SCROLLBAR_THUMB_HOVER: Color = "scrollbar-thumb-hover" => |t| t.color(ON_SURFACE).opacity(0.48),
    /// Pill corner radius for the scrollbar thumb.
    SCROLLBAR_THUMB_RADIUS: Length = "scrollbar-thumb-radius" => |t| t.length(SCROLLBAR_WIDTH) * 0.5,
}

/// Marker context provided inside modal/overlay surfaces (`Dialog`, `BottomSheet`,
/// `GlassPopup`, `DropdownMenu`) so nested [`ScrollArea`] views do not inherit
/// page-level [`ScaffoldContentContext`] chrome insets.
#[derive(Clone, Copy)]
pub(crate) struct ModalSurfaceContext;

/// Inherited toggle provided by [`crate::ThemeScope`] controlling boundary haptic feedback
/// on descendant [`ScrollArea`] views (`ScrollEndHaptic.kt`).
#[derive(Clone, Copy)]
pub(crate) struct ScrollEndHapticContext(pub Prop<bool>);

/// Inherited toggle provided by [`crate::ThemeScope`] enabling pointer/mouse drag-to-scroll
/// simulation with rubber-band overscroll and momentum fling on descendant [`ScrollArea`] views.
#[derive(Clone, Copy)]
pub(crate) struct GestureScrollContext(pub Prop<bool>);

/// Shared vertical-scroll activity tracker provided by [`crate::TabDeck`] so
/// `PagerGestureMode::Default` yields during active vertical scrolling or overscroll rebound,
/// whereas `PagerGestureMode::CrossAxis` immediately accepts horizontal page drags.
#[derive(Clone, Copy)]
pub(crate) struct ScrollActivityContext {
    pub last_vertical_scroll: Stored<Option<Instant>>,
    pub overscrolling: Signal<bool>,
}

impl ScrollActivityContext {
    pub(crate) fn new() -> Self {
        Self {
            last_vertical_scroll: stored(None),
            overscrolling: signal(false),
        }
    }

    pub(crate) fn record_vertical_scroll(self) {
        let _ = self.last_vertical_scroll.try_with(|v| *v = Some(now()));
    }

    pub(crate) fn set_overscrolling(self, active: bool) {
        let _ = self.overscrolling.try_set(active);
    }

    /// True while a child `ScrollArea` is actively rebounding or scrolled within the last `180ms`.
    pub(crate) fn is_blocking_pager(self) -> bool {
        if untracked(|| self.overscrolling.try_get()).unwrap_or(false) {
            return true;
        }
        self.last_vertical_scroll
            .try_with(|v| *v)
            .flatten()
            .is_some_and(|t| now().saturating_duration_since(t) < Duration::from_millis(180))
    }
}

static SCROLL_END_HAPTIC_COUNT: AtomicU64 = AtomicU64::new(0);

/// Returns how many scroll-end boundary haptics have fired (for deterministic Headless testing).
pub fn scroll_end_haptic_count() -> u64 {
    SCROLL_END_HAPTIC_COUNT.load(Ordering::SeqCst)
}

/// Resets the scroll-end boundary haptic counter to `0`.
pub fn reset_scroll_end_haptic_count() {
    SCROLL_END_HAPTIC_COUNT.store(0, Ordering::SeqCst);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HapticBoundaryState {
    Idle,
    TopHit,
    BottomHit,
}

/// Rust-internal context connecting [`ScrollArea`] directly to [`crate::TopAppBar`]
/// without firing per-pixel Rust→JS bridge callbacks or TSX re-renders.
#[derive(Clone, Copy)]
pub(crate) struct ScrollHeaderContext {
    /// UI-thread directly driven vertical scroll offset (`Scroll::scroll_value`).
    pub offset_y: AnimatedValue,
    /// Clamped `[0.0, 52.0]` offset signal updated only while inside the header collapse zone.
    pub header_offset: Signal<f32>,
}

/// The props of [`ScrollSync`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollSyncProps {
    /// Page subtree containing both [`crate::TopAppBar`] and [`ScrollArea`].
    pub children: Prop<Children>,
}

/// Zero-bridge page wrapper that connects a descendant [`ScrollArea`] directly
/// to a sibling [`crate::TopAppBar`] inside Rust so scrolling never triggers
/// TSX re-renders.
#[component]
pub fn ScrollSync(props: ScrollSyncProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let offset_y = animated_value(0.0);
    let header_offset = signal(0.0_f32);
    provide_context(ScrollHeaderContext {
        offset_y,
        header_offset,
    });
    view()
        .relative()
        .flex_1()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .flex_col()
        .overflow_hidden()
        .child(props.children)
}

/// Exact `OverScroll.kt:234-237` cubic rubber-band damping formula:
/// `x = min(|raw| / range, 1.0)`, `damped = sign(raw) * (x - x² + x³/3) * range`.
/// Maximum elastic displacement equals `range / 3`.
#[inline]
pub fn overscroll_damped(raw: f32, range: f32) -> f32 {
    let r = range.max(240.0);
    let clamped = raw.clamp(-r, r);
    let x = (clamped.abs() / r).min(1.0);
    let factor = x - x * x + (x * x * x) / 3.0;
    clamped.signum() * factor * r
}

/// Scroll axis of [`ScrollArea`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ScrollAreaOrientation {
    /// Vertical scrolling with a trailing overlay scrollbar.
    #[default]
    Vertical,
    /// Horizontal scrolling with a bottom overlay scrollbar.
    Horizontal,
    /// Vertical and horizontal scrolling with both overlay scrollbars.
    Both,
}

impl ScrollAreaOrientation {
    fn vertical(self) -> bool {
        self != Self::Horizontal
    }

    fn horizontal(self) -> bool {
        self != Self::Vertical
    }
}

/// The props of [`ScrollArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollAreaProps {
    /// Scroll orientation (`"vertical"`, `"horizontal"`, or `"both"`).
    #[prop(default)]
    pub orientation: Prop<ScrollAreaOrientation>,
    /// When the overlay scrollbar shows (`"hover"` default on desktop, `"scrolling"`, or `"always"`).
    #[prop(default = ScrollbarMode::Hover)]
    pub mode: Prop<ScrollbarMode>,
    /// Optional reset key: whenever this string changes, the scroll position resets to `(0, 0)`.
    pub reset_key: Prop<Option<SharedString>>,
    /// Extra top content inset in points (e.g. to clear an overlaid translucent `TopAppBar`).
    /// When omitted (`None`), page-level scroll areas inside `Scaffold` automatically clear an
    /// overlaid `TopAppBar` or `ScrollSync` header.
    pub top_inset: Prop<Option<f32>>,
    /// Extra bottom content inset in points (e.g. to clear a floating `GlassNavigationBar`).
    /// When omitted (`None`), page-level scroll areas inside `Scaffold` automatically clear the
    /// bottom navigation bar and safe area without double-counting.
    pub bottom_inset: Prop<Option<f32>>,
    /// Enables automatic page-level chrome insets inside `Scaffold` when `top_inset` / `bottom_inset`
    /// are not explicitly provided (`true` by default).
    #[prop(default = true)]
    pub auto_insets: Prop<bool>,
    /// Enables native pull-to-refresh gesture on vertical scroll views.
    #[prop(default)]
    pub pull_to_refresh: Prop<bool>,
    /// Shows the active pull-to-refresh loading state.
    #[prop(default)]
    pub refreshing: Prop<bool>,
    /// Enables desktop smooth wheel gliding & `OverScroll.kt` vertical elastic boundary feedback (`true` by default).
    #[prop(default = true)]
    pub overscroll: Prop<bool>,
    /// Per-container override for `ScrollEndHaptic.kt` boundary feedback (`None` inherits `ThemeScope::enable_scroll_end_haptic`).
    pub scroll_end_haptic: Prop<Option<bool>>,
    /// Emits `ScrollAreaEvent::Scroll` to JS listeners on offset change (`true` by default;
    /// set `false` when using Rust-only `ScrollSync` with no JS `onScroll` callback to avoid
    /// per-frame Wasm/JS bridge event serialization).
    #[prop(default = true)]
    pub emit_scroll: Prop<bool>,
    /// Symmetric scroll-edge fade length in points (`0.0` default disables fading edges).
    #[prop(default = 0.0)]
    pub fading_edge_length: Prop<f32>,
    /// Optional start-edge (top / left) fade length override in points.
    pub fading_edge_start: Prop<Option<f32>>,
    /// Optional end-edge (bottom / right) fade length override in points.
    pub fading_edge_end: Prop<Option<f32>>,
    /// Scrollable children.
    pub children: Prop<Children>,
}

/// Events emitted by [`ScrollArea`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScrollAreaEvent {
    /// Emitted whenever the scroll offset changes (`offsetX`, `offsetY` in points).
    #[args(offsetX, offsetY)]
    Scroll(f32, f32),
    /// Emitted when pull-to-refresh triggers.
    Refresh,
}

fn track_class(t: Theme, axis: Axis) -> Classes {
    let width = t.length(SCROLLBAR_WIDTH);
    let end_pad = t.length(SCROLLBAR_PADDING);
    let c = Classes::new().push("absolute");
    let c = match axis {
        Axis::Vertical => c
            .push("top-0 end-0 bottom-0 pl-[2px] py-[4px]")
            .length("", "w", width)
            .length("", "pr", end_pad),
        Axis::Horizontal => c
            .push("start-0 bottom-0 end-0 pt-[2px] px-[4px]")
            .length("", "h", width)
            .length("", "pb", end_pad),
    };
    c.color("", "bg", t.color(SCROLLBAR_TRACK))
}

fn thumb_class(t: Theme, axis: Axis) -> Classes {
    let resting = t.color(SCROLLBAR_THUMB);
    let hover = t.color(SCROLLBAR_THUMB_HOVER);
    let rest_thick = px(3.6 * t.scale_factor());
    let active_thick = px(6.5 * t.scale_factor());
    let c = match axis {
        Axis::Vertical => Classes::new()
            .push("self-end")
            .length("", "w", rest_thick)
            .length("group-hover", "w", active_thick)
            .length("hover", "w", active_thick)
            .length("active", "w", active_thick),
        Axis::Horizontal => Classes::new()
            .push("self-end")
            .length("", "h", rest_thick)
            .length("group-hover", "h", active_thick)
            .length("hover", "h", active_thick)
            .length("active", "h", active_thick),
    };
    c.length("", "rounded", t.length(SCROLLBAR_THUMB_RADIUS))
        .color("", "bg", resting)
        .color("group-hover", "bg", hover)
        .color("hover", "bg", hover)
        .color("active", "bg", hover)
        .push("transition-all")
        .push(if reduce_motion() {
            "duration-[0ms]"
        } else {
            "duration-[150ms]"
        })
}

fn popup_track_class(t: Theme) -> Classes {
    Classes::new()
        .push("absolute top-0 end-0 bottom-0 pl-[2px] py-[10px] pr-[3px]")
        .length("", "w", t.length(SCROLLBAR_WIDTH))
        .color("", "bg", t.color(SCROLLBAR_TRACK))
}

fn scrollbar_motion() -> ScrollbarMotion {
    let mut m = ScrollbarMotion::default();
    m.idle = 1200.0;
    if reduce_motion() {
        m.enter = 0.0;
        m.exit = 0.0;
        m.entrance = ScrollbarEntrance::Fade;
        m.thumb_hover_entrance = ScrollbarEntrance::Fade;
    } else {
        m.enter = 140.0;
        m.exit = 360.0;
        m.entrance = ScrollbarEntrance::SlideAndFade;
        m.thumb_hover_entrance = ScrollbarEntrance::SlideAndFade;
    }
    m
}

/// Builds a unified Miuix [`ScrollbarTheme`] so built-in `<List>` and `<Scroll>` views
/// (e.g. `IconPage`) inherit the same dynamic capsule scrollbar appearance & `SlideAndFade` motion.
pub(crate) fn miuix_scrollbar_theme(t: Theme) -> ScrollbarTheme {
    let mut v_look = ScrollbarLook::default();
    v_look.class = Some(track_class(t, Axis::Vertical).build());
    v_look.thumb_class = Some(thumb_class(t, Axis::Vertical).build());

    let mut h_look = ScrollbarLook::default();
    h_look.class = Some(track_class(t, Axis::Horizontal).build());
    h_look.thumb_class = Some(thumb_class(t, Axis::Horizontal).build());

    let mut theme = ScrollbarTheme::default();
    theme.mode = ScrollbarMode::Hover;
    theme.motion = scrollbar_motion();
    theme.min_thumb_length = px(36.0 * t.scale_factor());
    theme.vertical = Some(v_look);
    theme.horizontal = Some(h_look);
    theme
}

/// Interactive Miuix dynamic capsule scrollbar inset for `24px`–`32px` rounded popups, dropdowns,
/// dialogs, and bottom sheets (`GlassPopupSurface.kt:59` `verticalScrollBar`: `10px` top/bottom
/// corner clearance, `28px` min thumb, `SlideAndFade`, `3.6px -> 6.5px` hover/drag widening).
pub(crate) fn popup_scrollbar(t: Theme, target: ElementRef) -> impl IntoElement {
    let hovered = signal(false);
    let dragging = signal(false);
    let hlock = HorizontalLockGuard::new();

    let bar = base_scrollbar()
        .scroll(ScrollbarTarget::Ref(target))
        .axis(Axis::Vertical)
        .mode(ScrollbarMode::Hover)
        .min_thumb_length(move || px(28.0 * t.scale_factor()))
        .motion(scrollbar_motion)
        .thumb_class(move || Some(thumb_class(t, Axis::Vertical).build()))
        .thumb_style(move |s| {
            s.rounded(move || t.length(SCROLLBAR_THUMB_RADIUS))
                .bg(move || {
                    if hovered.get() || dragging.get() {
                        t.color(SCROLLBAR_THUMB_HOVER)
                    } else {
                        t.color(SCROLLBAR_THUMB)
                    }
                })
                .w(move || {
                    let active = hovered.get() || dragging.get();
                    px((if active { 6.5 } else { 3.6 }) * t.scale_factor())
                })
        })
        .app_class(move || Some(popup_track_class(t).build()));

    view()
        .test_id("miuix-popup-scrollbar")
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .right(px(0.0))
        .w(move || t.length(SCROLLBAR_WIDTH))
        .pointer_events(PointerEvents::BoxNone)
        .accessible(false)
        .accessibility_elements_hidden(true)
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_touch(move |ev: &TouchEvent| {
            hlock.on_touch(ev.phase, true);
            match ev.phase {
                TouchPhase::Start => dragging.set(true),
                TouchPhase::End | TouchPhase::Cancel => dragging.set(false),
                _ => {}
            }
        })
        .child(bar)
}

fn overlay_bar(
    t: Theme,
    mode: Prop<ScrollbarMode>,
    axis: Axis,
    target: ElementRef,
    top_inset: Memo<f32>,
    bottom_inset: Memo<f32>,
) -> impl IntoElement {
    let hovered = signal(false);
    let dragging = signal(false);
    let hlock = HorizontalLockGuard::new();

    let bar = base_scrollbar()
        .scroll(ScrollbarTarget::Ref(target))
        .axis(axis)
        .mode(mode)
        .min_thumb_length(move || px(36.0 * t.scale_factor()))
        .motion(scrollbar_motion)
        .thumb_class(move || Some(thumb_class(t, axis).build()))
        .thumb_style(move |s| {
            let s = s
                .rounded(move || t.length(SCROLLBAR_THUMB_RADIUS))
                .bg(move || {
                    if hovered.get() || dragging.get() {
                        t.color(SCROLLBAR_THUMB_HOVER)
                    } else {
                        t.color(SCROLLBAR_THUMB)
                    }
                });
            let thick = move || {
                let active = hovered.get() || dragging.get();
                px((if active { 6.5 } else { 3.6 }) * t.scale_factor())
            };
            match axis {
                Axis::Vertical => s.w(thick),
                Axis::Horizontal => s.h(thick),
            }
        })
        .app_class(move || Some(track_class(t, axis).build()));

    let wrapper = view()
        .test_id(match axis {
            Axis::Vertical => "scroll-area-vbar",
            Axis::Horizontal => "scroll-area-hbar",
        })
        .absolute()
        .pointer_events(PointerEvents::BoxNone)
        .accessible(false)
        .accessibility_elements_hidden(true)
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_touch(move |ev: &TouchEvent| {
            hlock.on_touch(ev.phase, true);
            match ev.phase {
                TouchPhase::Start => dragging.set(true),
                TouchPhase::End | TouchPhase::Cancel => dragging.set(false),
                _ => {}
            }
        })
        .child(bar);

    match axis {
        Axis::Vertical => wrapper
            .right(px(0.0))
            .w(move || t.length(SCROLLBAR_WIDTH))
            .top(move || px(top_inset.get().max(0.0)))
            .bottom(move || px(bottom_inset.get().max(0.0))),
        Axis::Horizontal => wrapper
            .left(px(0.0))
            .right(px(0.0))
            .bottom(px(0.0))
            .h(move || t.length(SCROLLBAR_WIDTH)),
    }
}

/// Miuix scroll container with native smooth desktop wheel gliding, UI-thread
/// [`ScrollSync`] header coupling, and `OverScroll.kt` vertical elastic physics.
#[component]
pub fn ScrollArea(props: ScrollAreaProps, cx: Scope<ScrollAreaEvent>) -> impl IntoElement {
    let t = theme();
    let orientation = props.orientation.get_untracked();
    let drawn = is_desktop();
    let vertical_ref = element_ref();
    let horizontal_ref = element_ref();
    let body_inset_ref = element_ref();
    let header_sync = use_context::<ScrollHeaderContext>();
    let scaffold_ctx = use_context::<ScaffoldContentContext>();
    let in_modal = use_context::<ModalSurfaceContext>().is_some();
    let auto_insets = props.auto_insets;
    let is_page_level = move || !in_modal && scaffold_ctx.is_some() && auto_insets.get();
    let haptic_ctx = use_context::<ScrollEndHapticContext>();
    let gesture_ctx = use_context::<GestureScrollContext>();
    let emit_scroll = props.emit_scroll;
    let scroll_activity = use_context::<ScrollActivityContext>();
    let (horiz_lock, owns_horiz_lock) =
        if let Some(existing) = use_context::<HorizontalControlLock>() {
            (existing, false)
        } else {
            let created = HorizontalControlLock::new();
            provide_context(created);
            (created, true)
        };
    let haptic_override = props.scroll_end_haptic;
    let overscroll_enabled = props.overscroll;
    let gesture_enabled = move || gesture_ctx.is_some_and(|c| c.0.get_untracked());
    let haptic_enabled = move || {
        haptic_override
            .get_untracked()
            .unwrap_or_else(|| haptic_ctx.is_none_or(|c| c.0.get_untracked()))
    };
    // `OverScroll.kt` vertical/horizontal boundary elasticity & gesture drag state
    let overscroll_y = animated_value(0.0);
    let overscroll_x = animated_value(0.0);
    let scroll_y_track = stored(0.0_f32);
    let scroll_x_track = stored(0.0_f32);
    let max_scroll_y = stored(0.0_f32);
    let max_scroll_x = stored(0.0_f32);
    let viewport_h = stored(640.0_f32);
    let viewport_w = stored(360.0_f32);
    let content_h = stored(0.0_f32);
    let content_w = stored(0.0_f32);
    let raw_overscroll = stored(0.0_f32);
    let raw_overscroll_x = stored(0.0_f32);
    let last_wheel_sign = stored(0_i8);
    let settle_gen = stored(0_u64);
    let inertia_driver = FrameDriver::new();
    let gesture_locked_out = stored(false);
    let gesture_active = stored(false);
    let drag_start_oy = stored(0.0_f32);
    let drag_start_ox = stored(0.0_f32);
    let drag_anchor_dy = stored(0.0_f32);
    let drag_anchor_dx = stored(0.0_f32);
    let drag_last_move_at = stored(None::<Instant>);
    let drag_prev_y = stored(0.0_f32);
    let drag_prev_x = stored(0.0_f32);
    let drag_prev_at = stored(None::<Instant>);
    let drag_vy = stored(0.0_f32);
    let drag_vx = stored(0.0_f32);

    let haptic_state = stored(HapticBoundaryState::Idle);
    let fire_boundary_haptic = move |next: HapticBoundaryState, desktop_pulse: bool| {
        if haptic_state.get() == next {
            return;
        }
        haptic_state.replace(next);
        if haptic_enabled() {
            SCROLL_END_HAPTIC_COUNT.fetch_add(1, Ordering::SeqCst);
            if matches!(os(), Os::Ios | Os::Android) {
                haptic(Haptic::Selection);
            } else if desktop_pulse
                && overscroll_enabled.get_untracked()
                && !reduce_motion()
                && raw_overscroll.get().abs() < 1.0
            {
                // Crisp tactile boundary micro-pulse on desktop when arriving at top/bottom edge.
                let dir = match next {
                    HapticBoundaryState::TopHit => 1.0_f32,
                    HapticBoundaryState::BottomHit => -1.0_f32,
                    HapticBoundaryState::Idle => 0.0_f32,
                };
                if dir != 0.0 {
                    let token = settle_gen.get().wrapping_add(1);
                    settle_gen.replace(token);
                    let _ = overscroll_y.spring(dir * 5.5, MotionTokens::top_bar_scroll_follow());
                    set_timeout(Duration::from_millis(55), move || {
                        if settle_gen.try_with(|v| *v) == Some(token) {
                            let _ = overscroll_y.spring(0.0, MotionTokens::overscroll_return());
                        }
                    });
                }
            }
        }
    };
    // Page-level ScrollAreas inside `Scaffold` (with `auto_insets`) or `ScrollSync` clear
    // the floating glass sidebar; nested modal ScrollAreas inside Dialog/BottomSheet/Popups stay full-width (`0px`).
    let start_inset = move || {
        if is_page_level() || (!in_modal && header_sync.is_some()) {
            scaffold_ctx.map_or(0.0, |c| c.overlay_start.get())
        } else {
            0.0
        }
    };
    let last_win_w = stored(window().width.0);
    let last_resize_at = stored(None::<Instant>);
    effect(move || {
        let w = window().width.0;
        if (w - last_win_w.get()).abs() > 0.5 {
            last_win_w.replace(w);
            last_resize_at.replace(Some(now()));
        }
    });
    let inset_memo = computed(start_inset);
    let first_inset = stored(true);
    effect(move || {
        let _ = inset_memo.get();
        if first_inset.get() {
            first_inset.replace(false);
            return;
        }
        let recently_resized = last_resize_at
            .get()
            .is_some_and(|at| now().saturating_duration_since(at) < Duration::from_millis(120));
        if !reduce_motion()
            && !recently_resized
            && !scaffold_ctx.is_some_and(|c| c.live_morph_active.get_untracked())
        {
            body_inset_ref.animate_layout(LayoutTransition::spring(MotionTokens::rail_expand()));
        }
    });
    let reset_key = props.reset_key;
    effect(move || {
        let _ = reset_key.get();
        untracked(|| {
            haptic_state.replace(HapticBoundaryState::Idle);
            vertical_ref.scroll_to(Point::new(px(0.0), px(0.0)), false);
            horizontal_ref.scroll_to(Point::new(px(0.0), px(0.0)), false);
            if let Some(sync) = header_sync {
                sync.offset_y.set(0.0);
                sync.header_offset.set(0.0);
            }
        });
    });

    let top_inset = props.top_inset;
    let bottom_inset = props.bottom_inset;
    let eff_top_inset = computed(move || {
        if let Some(v) = top_inset.get() {
            if v > 0.0 { v + safe_area().top.0 } else { 0.0 }
        } else if is_page_level() {
            scaffold_ctx.map_or(0.0, |sc| {
                if sc.overlay_top_bar.get() || header_sync.is_some() {
                    sc.top_bar_height.get()
                } else {
                    0.0
                }
            })
        } else {
            0.0
        }
    });
    let eff_bottom_inset = computed(move || {
        let has_docked_bottom = scaffold_ctx.is_some_and(|c| c.docked_bottom_bar.get());
        if let Some(v) = bottom_inset.get() {
            if !has_docked_bottom {
                v.max(0.0) + safe_area().bottom.0
            } else {
                v.max(0.0)
            }
        } else if is_page_level() {
            if !has_docked_bottom {
                let bc = scaffold_ctx.map_or(0.0, |sc| sc.bar_clearance.get());
                bc.max(safe_area().bottom.0)
            } else {
                0.0
            }
        } else if !has_docked_bottom {
            safe_area().bottom.0
        } else {
            0.0
        }
    });
    let enable_ptr = props.pull_to_refresh.get_untracked();
    let refreshing = props.refreshing;

    let handle_vertical_scroll = move |e: &ScrollEvent| {
        let oy = e.offset.y.0;
        let max_y = (e.content_size.height.0 - e.size.height.0).max(0.0);
        let prev_oy = scroll_y_track.get();
        scroll_y_track.replace(oy);
        max_scroll_y.replace(max_y);
        if e.size.height.0 > 1.0 {
            viewport_h.replace(e.size.height.0);
        }
        if (oy - prev_oy).abs() > 0.5
            && let Some(act) = scroll_activity
        {
            act.record_vertical_scroll();
        }
        // Exact `ScrollEndHaptic.kt:22-88` 3-state boundary detector.
        if max_y > 1.0 {
            if oy > 1.5 && oy < max_y - 1.5 {
                haptic_state.replace(HapticBoundaryState::Idle);
            } else if oy <= 1.5 && prev_oy > 1.5 {
                fire_boundary_haptic(HapticBoundaryState::TopHit, true);
            } else if oy >= max_y - 1.5 && prev_oy < max_y - 1.5 {
                fire_boundary_haptic(HapticBoundaryState::BottomHit, true);
            }
        }
        // Zero-bridge header sync: only mutate signal inside the 0..=56px collapse band.
        if let Some(sync) = header_sync {
            let clamped = oy.clamp(0.0, 56.0);
            if (sync.header_offset.get_untracked() - clamped).abs() > 0.4 {
                sync.header_offset.set(clamped);
            }
        }
        if emit_scroll.get_untracked() {
            cx.emit(ScrollAreaEvent::Scroll(e.offset.x.0, oy));
        }
    };

    let handle_wheel = move |ev: &WheelEvent| {
        let dy = ev.delta.points(px(36.0)).y.0;
        if dy.abs() < 0.5 {
            return;
        }
        if let Some(act) = scroll_activity {
            act.record_vertical_scroll();
        }
        let oy = scroll_y_track.get();
        let max_y = max_scroll_y.get();
        let vh = viewport_h.get();
        let sign = if dy > 0.0 { 1_i8 } else { -1_i8 };
        let prev_sign = last_wheel_sign.get();
        last_wheel_sign.replace(sign);

        let at_top = oy <= 1.5 && dy < 0.0;
        let at_bottom = oy >= max_y - 1.5 && dy > 0.0;
        let first_boundary_hit = haptic_state.get() == HapticBoundaryState::Idle;

        if max_y > 1.0 {
            if at_top {
                fire_boundary_haptic(HapticBoundaryState::TopHit, false);
            } else if at_bottom {
                fire_boundary_haptic(HapticBoundaryState::BottomHit, false);
            } else {
                haptic_state.replace(HapticBoundaryState::Idle);
            }
        }

        if !overscroll_enabled.get_untracked() || reduce_motion() {
            return;
        }

        let token = settle_gen.get().wrapping_add(1);
        settle_gen.replace(token);

        if at_top || at_bottom {
            if let Some(act) = scroll_activity {
                act.set_overscrolling(true);
            }
            let tactile_kick = if haptic_enabled() && first_boundary_hit {
                -dy.signum() * 14.0
            } else {
                0.0
            };
            let next_raw = (raw_overscroll.get() - dy * 1.45 + tactile_kick).clamp(-vh, vh);
            raw_overscroll.replace(next_raw);
            let target = overscroll_damped(next_raw, vh).clamp(-96.0, 96.0);
            let _ = overscroll_y.spring(target, MotionTokens::top_bar_scroll_follow());

            let fast = dy.abs() > 140.0;
            set_timeout(Duration::from_millis(90), move || {
                if settle_gen.try_with(|v| *v) != Some(token) {
                    return;
                }
                let _ = raw_overscroll.try_with(|v| *v = 0.0);
                if let Some(act) = scroll_activity {
                    act.set_overscrolling(false);
                }
                let spring = if fast {
                    MotionTokens::overscroll_return_fast()
                } else {
                    MotionTokens::overscroll_return()
                };
                let _ = overscroll_y.spring(0.0, spring);
            });
        } else if prev_sign != 0 && prev_sign != sign && dy.abs() >= 18.0 {
            // Subtle HyperOS directional inertia cushion on rapid wheel direction reversal
            let nudge = (-dy.signum() * 3.5_f32).clamp(-4.0, 4.0);
            let _ = overscroll_y.spring(nudge, MotionTokens::top_bar_scroll_follow());
            set_timeout(Duration::from_millis(65), move || {
                if settle_gen.try_with(|v| *v) != Some(token) {
                    return;
                }
                let _ = overscroll_y.spring(0.0, MotionTokens::overscroll_return());
            });
        } else if raw_overscroll.get().abs() > 0.5 {
            raw_overscroll.replace(0.0);
            if let Some(act) = scroll_activity {
                act.set_overscrolling(false);
            }
            let _ = overscroll_y.spring(0.0, MotionTokens::overscroll_return());
        }
    };

    let sync_header_offset = move |oy: f32| {
        if let Some(sync) = header_sync {
            let clamped = oy.clamp(0.0, 56.0);
            if (sync.header_offset.get_untracked() - clamped).abs() > 0.4 {
                sync.header_offset.set(clamped);
            }
        }
    };

    let trigger_boundary_bounce = move |dir: f32, speed: f32| {
        if !overscroll_enabled.get_untracked() || reduce_motion() {
            return;
        }
        let token = settle_gen.get().wrapping_add(1);
        settle_gen.replace(token);
        let mag = (speed * 0.024).clamp(6.0, 44.0);
        let _ = overscroll_y.spring(dir * mag, MotionTokens::top_bar_scroll_follow());
        set_timeout(Duration::from_millis(68), move || {
            if settle_gen.try_with(|v| *v) == Some(token) {
                let _ = overscroll_y.spring(0.0, MotionTokens::overscroll_return());
            }
        });
    };

    let finish_gesture = move |ev_vx: f32, ev_vy: f32, terminated: bool| {
        if !gesture_active.get() {
            return;
        }
        gesture_active.replace(false);
        let stale = drag_last_move_at
            .get()
            .is_some_and(|t| now().saturating_duration_since(t) > Duration::from_millis(80));
        match orientation {
            ScrollAreaOrientation::Vertical | ScrollAreaOrientation::Both => {
                if raw_overscroll.get().abs() > 0.5 {
                    raw_overscroll.replace(0.0);
                    if let Some(act) = scroll_activity {
                        act.set_overscrolling(false);
                    }
                    let _ = overscroll_y.spring(0.0, MotionTokens::overscroll_return());
                    return;
                }
                if terminated || stale || reduce_motion() {
                    return;
                }
                let ptr_vy = if ev_vy.abs() > 1.0 {
                    ev_vy
                } else {
                    drag_vy.get()
                };
                let mut v = (-ptr_vy).clamp(-6000.0, 6000.0);
                let max_y = max_scroll_y.get();
                if v.abs() <= 60.0 || max_y <= 1.0 {
                    return;
                }
                inertia_driver.start(move |dt| {
                    let Some(pos) = scroll_y_track.try_with(|y| *y) else {
                        return false;
                    };
                    let max_y = max_scroll_y.try_with(|m| *m).unwrap_or(0.0);
                    let next = pos + v * dt;
                    let impact_v = v.abs();
                    v *= (-4.2_f32 * dt).exp();
                    if next <= 0.0 && v < 0.0 {
                        vertical_ref.scroll_to(Point::new(px(0.0), px(0.0)), false);
                        let _ = scroll_y_track.try_with(|y| *y = 0.0);
                        sync_header_offset(0.0);
                        fire_boundary_haptic(HapticBoundaryState::TopHit, false);
                        trigger_boundary_bounce(1.0, impact_v);
                        return false;
                    }
                    if next >= max_y && v > 0.0 {
                        vertical_ref.scroll_to(Point::new(px(0.0), px(max_y)), false);
                        let _ = scroll_y_track.try_with(|y| *y = max_y);
                        sync_header_offset(max_y);
                        fire_boundary_haptic(HapticBoundaryState::BottomHit, false);
                        trigger_boundary_bounce(-1.0, impact_v);
                        return false;
                    }
                    let clamped = next.clamp(0.0, max_y);
                    vertical_ref.scroll_to(Point::new(px(0.0), px(clamped)), false);
                    let _ = scroll_y_track.try_with(|y| *y = clamped);
                    sync_header_offset(clamped);
                    if let Some(act) = scroll_activity {
                        act.record_vertical_scroll();
                    }
                    v.abs() > 18.0
                });
            }
            ScrollAreaOrientation::Horizontal => {
                if raw_overscroll_x.get().abs() > 0.5 {
                    raw_overscroll_x.replace(0.0);
                    let _ = overscroll_x.spring(0.0, MotionTokens::overscroll_return());
                    return;
                }
                if terminated || stale || reduce_motion() {
                    return;
                }
                let ptr_vx = if ev_vx.abs() > 1.0 {
                    ev_vx
                } else {
                    drag_vx.get()
                };
                let mut v = (-ptr_vx).clamp(-6000.0, 6000.0);
                let max_x = max_scroll_x.get();
                if v.abs() <= 60.0 || max_x <= 1.0 {
                    return;
                }
                inertia_driver.start(move |dt| {
                    let Some(pos) = scroll_x_track.try_with(|x| *x) else {
                        return false;
                    };
                    let max_x = max_scroll_x.try_with(|m| *m).unwrap_or(0.0);
                    let next = pos + v * dt;
                    v *= (-4.2_f32 * dt).exp();
                    if (next <= 0.0 && v < 0.0) || (next >= max_x && v > 0.0) {
                        let edge = next.clamp(0.0, max_x);
                        horizontal_ref.scroll_to(Point::new(px(edge), px(0.0)), false);
                        let _ = scroll_x_track.try_with(|x| *x = edge);
                        return false;
                    }
                    let clamped = next.clamp(0.0, max_x);
                    horizontal_ref.scroll_to(Point::new(px(clamped), px(0.0)), false);
                    let _ = scroll_x_track.try_with(|x| *x = clamped);
                    v.abs() > 18.0
                });
            }
        }
    };

    let fading_edge_length = props.fading_edge_length;
    let fading_edge_start = props.fading_edge_start;
    let fading_edge_end = props.fading_edge_end;
    let resolved_fading_edge = move || {
        let base = fading_edge_length.get().max(0.0);
        let start = fading_edge_start.get().unwrap_or(base).max(0.0);
        let end = fading_edge_end.get().unwrap_or(base).max(0.0);
        let scale = t.scale_factor();
        nsh_core::FadingEdge {
            start: px(start * scale),
            end: px(end * scale),
        }
    };

    let content = match orientation {
        ScrollAreaOrientation::Vertical => {
            let mut s = scroll()
                .flex_1()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .element_ref(&vertical_ref)
                .scrollbar(!drawn)
                .fading_edge_length(resolved_fading_edge)
                .keyboard_dismiss_mode(KeyboardDismissMode::OnDrag)
                .smooth_wheel(true)
                .wheel_line_height(px(36.0))
                .bounces(true)
                .on_layout(move |bounds: &Bounds<Points>| {
                    let vh = bounds.size.height.0;
                    if vh > 1.0 {
                        viewport_h.replace(vh);
                        let ch = content_h.get();
                        if ch > 1.0 {
                            max_scroll_y.replace((ch - vh).max(0.0));
                        }
                    }
                })
                .on_scroll(handle_vertical_scroll)
                .on_wheel(handle_wheel);
            if let Some(sync) = header_sync {
                s = s.scroll_value(&sync.offset_y);
            }
            if enable_ptr {
                s = s.refreshing(refreshing).on_refresh(move || {
                    crate::foundation::haptics::haptic_refresh();
                    cx.emit(ScrollAreaEvent::Refresh);
                });
            }
            s.child(
                view()
                    .element_ref(&body_inset_ref)
                    .w_full()
                    .flex_col()
                    .pl(move || {
                        let s = start_inset();
                        let apply_safe_x = is_page_level() || (!in_modal && header_sync.is_some());
                        let ls = if apply_safe_x && s <= 0.5 {
                            safe_area().left.0
                        } else {
                            0.0
                        };
                        px(s + ls)
                    })
                    .pr(move || {
                        let apply_safe_x = is_page_level() || (!in_modal && header_sync.is_some());
                        if apply_safe_x {
                            safe_area().right
                        } else {
                            px(0.0)
                        }
                    })
                    .pt(move || px(eff_top_inset.get()))
                    .pb(move || px(eff_bottom_inset.get()))
                    .on_layout(move |bounds: &Bounds<Points>| {
                        let ch = bounds.size.height.0;
                        if ch > 1.0 {
                            content_h.replace(ch);
                            let vh = viewport_h.get();
                            if vh > 1.0 {
                                max_scroll_y.replace((ch - vh).max(0.0));
                            }
                        }
                    })
                    .bind_translate_y(&overscroll_y)
                    .child(props.children),
            )
            .into_element()
        }
        ScrollAreaOrientation::Horizontal => scroll()
            .horizontal()
            .flex_1()
            .min_h(px(0.0))
            .min_w(px(0.0))
            .element_ref(&horizontal_ref)
            .scrollbar(!drawn)
            .fading_edge_length(resolved_fading_edge)
            .keyboard_dismiss_mode(KeyboardDismissMode::OnDrag)
            .smooth_wheel(true)
            .wheel_line_height(px(36.0))
            .on_layout(move |bounds: &Bounds<Points>| {
                let vw = bounds.size.width.0;
                if vw > 1.0 {
                    viewport_w.replace(vw);
                    let cw = content_w.get();
                    if cw > 1.0 {
                        max_scroll_x.replace((cw - vw).max(0.0));
                    }
                }
            })
            .on_scroll(move |e: &ScrollEvent| {
                scroll_x_track.replace(e.offset.x.0);
                max_scroll_x.replace((e.content_size.width.0 - e.size.width.0).max(0.0));
                if e.size.width.0 > 1.0 {
                    viewport_w.replace(e.size.width.0);
                }
                if emit_scroll.get_untracked() {
                    cx.emit(ScrollAreaEvent::Scroll(e.offset.x.0, e.offset.y.0));
                }
            })
            .child(
                view()
                    .on_layout(move |bounds: &Bounds<Points>| {
                        let cw = bounds.size.width.0;
                        if cw > 1.0 {
                            content_w.replace(cw);
                            let vw = viewport_w.get();
                            if vw > 1.0 {
                                max_scroll_x.replace((cw - vw).max(0.0));
                            }
                        }
                    })
                    .bind_translate_x(&overscroll_x)
                    .child(props.children),
            )
            .into_element(),
        ScrollAreaOrientation::Both => {
            let mut s = scroll()
                .flex_1()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .element_ref(&vertical_ref)
                .scrollbar(!drawn)
                .fading_edge_length(resolved_fading_edge)
                .keyboard_dismiss_mode(KeyboardDismissMode::OnDrag)
                .smooth_wheel(true)
                .wheel_line_height(px(36.0))
                .on_layout(move |bounds: &Bounds<Points>| {
                    let vh = bounds.size.height.0;
                    if vh > 1.0 {
                        viewport_h.replace(vh);
                        let ch = content_h.get();
                        if ch > 1.0 {
                            max_scroll_y.replace((ch - vh).max(0.0));
                        }
                    }
                })
                .on_scroll(handle_vertical_scroll)
                .on_wheel(handle_wheel);
            if let Some(sync) = header_sync {
                s = s.scroll_value(&sync.offset_y);
            }
            s.child(
                scroll()
                    .horizontal()
                    .element_ref(&horizontal_ref)
                    .scrollbar(!drawn)
                    .fading_edge_length(resolved_fading_edge)
                    .smooth_wheel(true)
                    .on_scroll(move |e: &ScrollEvent| {
                        scroll_x_track.replace(e.offset.x.0);
                        max_scroll_x.replace((e.content_size.width.0 - e.size.width.0).max(0.0));
                    })
                    .child(
                        view()
                            .on_layout(move |bounds: &Bounds<Points>| {
                                let ch = bounds.size.height.0;
                                if ch > 1.0 {
                                    content_h.replace(ch);
                                    let vh = viewport_h.get();
                                    if vh > 1.0 {
                                        max_scroll_y.replace((ch - vh).max(0.0));
                                    }
                                }
                            })
                            .bind_translate_y(&overscroll_y)
                            .child(props.children),
                    ),
            )
            .into_element()
        }
    };

    let gesture_host = view()
        .flex_1()
        .flex_col()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .on_touch(move |ev: &TouchEvent| match ev.phase {
            TouchPhase::Start => {
                gesture_locked_out.replace(false);
                inertia_driver.stop();
            }
            TouchPhase::End | TouchPhase::Cancel if owns_horiz_lock => {
                horiz_lock.clear();
            }
            _ => {}
        })
        .claim_touches(
            TouchClaim::on_move()
                .capture()
                .ask(move |req: &ClaimRequest| {
                    if !gesture_enabled() || gesture_locked_out.get() || horiz_lock.is_locked() {
                        return;
                    }
                    let dx = req.event.gesture.delta.x.0;
                    let dy = req.event.gesture.delta.y.0;
                    match orientation {
                        ScrollAreaOrientation::Vertical | ScrollAreaOrientation::Both => {
                            if dx.abs() > 8.0 && dx.abs() >= dy.abs() {
                                gesture_locked_out.replace(true);
                                return;
                            }
                            if dy.abs() > 8.0 && dy.abs() > dx.abs() * 1.15 {
                                req.claim();
                            }
                        }
                        ScrollAreaOrientation::Horizontal => {
                            if dy.abs() > 8.0 && dy.abs() >= dx.abs() {
                                gesture_locked_out.replace(true);
                                return;
                            }
                            if dx.abs() > 8.0 && dx.abs() > dy.abs() * 1.15 {
                                req.claim();
                            }
                        }
                    }
                }),
        )
        .keep_touches(true)
        .on_responder_grant(move |ev: &ResponderEvent| {
            dismiss_keyboard();
            inertia_driver.stop();
            settle_gen.replace(settle_gen.get().wrapping_add(1));
            gesture_active.replace(true);
            drag_start_oy.replace(scroll_y_track.get());
            drag_start_ox.replace(scroll_x_track.get());
            drag_anchor_dy.replace(ev.gesture.delta.y.0);
            drag_anchor_dx.replace(ev.gesture.delta.x.0);
            let t_now = now();
            drag_last_move_at.replace(Some(t_now));
            drag_prev_at.replace(Some(t_now));
            drag_prev_y.replace(ev.gesture.delta.y.0);
            drag_prev_x.replace(ev.gesture.delta.x.0);
            drag_vy.replace(0.0);
            drag_vx.replace(0.0);
        })
        .on_responder_move(move |ev: &ResponderEvent| {
            if !gesture_active.get() {
                return;
            }
            let t_now = now();
            let cur_y = ev.gesture.delta.y.0;
            let cur_x = ev.gesture.delta.x.0;
            if let Some(prev_t) = drag_prev_at.get() {
                let dt = t_now.saturating_duration_since(prev_t).as_secs_f32();
                if dt > 0.0005 {
                    let inst_vy = (cur_y - drag_prev_y.get()) / dt;
                    let inst_vx = (cur_x - drag_prev_x.get()) / dt;
                    drag_vy.replace(drag_vy.get() * 0.35 + inst_vy * 0.65);
                    drag_vx.replace(drag_vx.get() * 0.35 + inst_vx * 0.65);
                }
            }
            drag_prev_at.replace(Some(t_now));
            drag_last_move_at.replace(Some(t_now));
            drag_prev_y.replace(cur_y);
            drag_prev_x.replace(cur_x);

            match orientation {
                ScrollAreaOrientation::Vertical | ScrollAreaOrientation::Both => {
                    let net_dy = cur_y - drag_anchor_dy.get();
                    let max_y = max_scroll_y.get();
                    let vh = viewport_h.get();
                    let raw_target = drag_start_oy.get() - net_dy;
                    if raw_target < 0.0 {
                        vertical_ref.scroll_to(Point::new(px(0.0), px(0.0)), false);
                        scroll_y_track.replace(0.0);
                        sync_header_offset(0.0);
                        if overscroll_enabled.get_untracked() && !reduce_motion() {
                            let excess = -raw_target;
                            raw_overscroll.replace(excess);
                            let damped = overscroll_damped(excess, vh).clamp(0.0, vh / 3.0);
                            overscroll_y.set(damped);
                            if let Some(act) = scroll_activity {
                                act.set_overscrolling(true);
                            }
                            if max_y > 1.0 {
                                fire_boundary_haptic(HapticBoundaryState::TopHit, false);
                            }
                        }
                    } else if raw_target > max_y {
                        vertical_ref.scroll_to(Point::new(px(0.0), px(max_y)), false);
                        scroll_y_track.replace(max_y);
                        sync_header_offset(max_y);
                        if overscroll_enabled.get_untracked() && !reduce_motion() {
                            let excess = -(raw_target - max_y);
                            raw_overscroll.replace(excess);
                            let damped = overscroll_damped(excess, vh).clamp(-vh / 3.0, 0.0);
                            overscroll_y.set(damped);
                            if let Some(act) = scroll_activity {
                                act.set_overscrolling(true);
                            }
                            if max_y > 1.0 {
                                fire_boundary_haptic(HapticBoundaryState::BottomHit, false);
                            }
                        }
                    } else {
                        if raw_overscroll.get().abs() > 0.1 {
                            raw_overscroll.replace(0.0);
                            overscroll_y.set(0.0);
                            if let Some(act) = scroll_activity {
                                act.set_overscrolling(false);
                            }
                        }
                        vertical_ref.scroll_to(Point::new(px(0.0), px(raw_target)), false);
                        scroll_y_track.replace(raw_target);
                        sync_header_offset(raw_target);
                        if let Some(act) = scroll_activity {
                            act.record_vertical_scroll();
                        }
                        if max_y > 1.0 && raw_target > 1.5 && raw_target < max_y - 1.5 {
                            haptic_state.replace(HapticBoundaryState::Idle);
                        }
                    }
                }
                ScrollAreaOrientation::Horizontal => {
                    let net_dx = cur_x - drag_anchor_dx.get();
                    let max_x = max_scroll_x.get();
                    let vw = viewport_w.get();
                    let raw_target = drag_start_ox.get() - net_dx;
                    if raw_target < 0.0 {
                        horizontal_ref.scroll_to(Point::new(px(0.0), px(0.0)), false);
                        scroll_x_track.replace(0.0);
                        if overscroll_enabled.get_untracked() && !reduce_motion() {
                            let excess = -raw_target;
                            raw_overscroll_x.replace(excess);
                            overscroll_x.set(overscroll_damped(excess, vw).clamp(0.0, vw / 3.0));
                        }
                    } else if raw_target > max_x {
                        horizontal_ref.scroll_to(Point::new(px(max_x), px(0.0)), false);
                        scroll_x_track.replace(max_x);
                        if overscroll_enabled.get_untracked() && !reduce_motion() {
                            let excess = -(raw_target - max_x);
                            raw_overscroll_x.replace(excess);
                            overscroll_x.set(overscroll_damped(excess, vw).clamp(-vw / 3.0, 0.0));
                        }
                    } else {
                        if raw_overscroll_x.get().abs() > 0.1 {
                            raw_overscroll_x.replace(0.0);
                            overscroll_x.set(0.0);
                        }
                        horizontal_ref.scroll_to(Point::new(px(raw_target), px(0.0)), false);
                        scroll_x_track.replace(raw_target);
                    }
                }
            }
        })
        .on_responder_release(move |ev: &ResponderEvent| {
            finish_gesture(ev.gesture.vx, ev.gesture.vy, false);
        })
        .on_responder_terminate(move |_: &ResponderEvent| {
            finish_gesture(0.0, 0.0, true);
        })
        .child(content);

    view()
        .relative()
        .flex_1()
        .flex_col()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .overflow_hidden()
        .child(gesture_host)
        .when(drawn && orientation.vertical(), |v| {
            v.child(overlay_bar(
                t,
                props.mode,
                Axis::Vertical,
                vertical_ref,
                eff_top_inset,
                eff_bottom_inset,
            ))
        })
        .when(drawn && orientation.horizontal(), |v| {
            v.child(overlay_bar(
                t,
                props.mode,
                Axis::Horizontal,
                horizontal_ref,
                eff_top_inset,
                eff_bottom_inset,
            ))
        })
}
