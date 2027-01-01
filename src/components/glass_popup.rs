//! Shared native `GlassTransformPopup` engine unifying `DropdownMenu`, `DropdownPreference`,
//! and `SpinnerPreference` (Popup mode) — replacing legacy `nsh_base::menu` solid shells and
//! retiring ALL `backdrop_blur` + `bind_opacity` pseudo blur veils.
//!
//! Implements the two exact upstream `miuix-glass` animation specs on ONE transparent `overlay()`
//! + `FrameDriver` architecture:
//! - [`PopupMotionMode::Transform`] (`GlassTransformPopup.kt:626-963`): dual-spring clipped bounds
//!   morph (`bounds: 0.80, 0.40s / 0.28s`, `center: 0.80, 0.25s / 0.40s`), width-ratio content
//!   scaling + vertical clip, staggered `80ms` real element-own Gaussian blur (`Styled::blur`),
//!   and velocity-coupled trigger close rebound (`folmeSpring(0.80, 0.28)`).
//! - [`PopupMotionMode::ArcDropdown`] (`GlassDropdownPopup.kt:111-277`): speed-swapped arc springs
//!   (`size: 0.80, 0.35s / 0.22s`, `pos: 0.80, 0.22s / 0.35s`), non-uniform quadratic height
//!   (`h = w * lerp(0.20, endH / endW, sizeFrac)`), `r: 4 -> 24px`, `50ms` enter fade gated at
//!   `size > 0.1` with ZERO enter blur, and `200ms` exit fade + real element-own Gaussian blur
//!   (`30dp -> D2D sigma ~17.3pt`).
//!
//! Direct2D architecture note (`nsh-platform-windows 0.8.1`):
//! `backdrop_blur` lives on a sibling background layer inside the clipped glass shell, while
//! real element-own `Styled::blur` applies ONLY to the foreground content sibling (omitted at
//! rest when `sigma <= 0.08`), keeping live frosted glass active across every animation frame.

use std::{
    cell::RefCell,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

use nsh_base::OpenChangeReason;
use nsh_core::{element::ElementRef, prelude::*};

static NEXT_POPUP_ID: AtomicU64 = AtomicU64::new(1);

type ActivePopupEntry = (u64, Rc<dyn Fn()>);
type CloseCallback = Rc<dyn Fn(OpenChangeReason)>;

thread_local! {
    /// Global single-active popup mutex so opening any popup automatically closes any
    /// previously active popup (`DropdownMenu` / `DropdownPreference` / `SpinnerPreference`).
    static ACTIVE_POPUP: RefCell<Option<ActivePopupEntry>> = const { RefCell::new(None) };
}

use crate::{
    foundation::{
        icon::{IconName, icon_view, provide_text_color},
        motion::{
            FrameDriver, SpringChannel, SpringSpec, TimingChannel, apply_element_blur,
            compose_blur_to_d2d_sigma,
        },
        responsive::responsive_dialog_max_width,
        typography::{line_height, miuix_font_family},
    },
    theme::{
        CapturedScope,
        semantic::{
            GLASS_POPUP_BACKGROUND, GLASS_POPUP_BORDER, GLASS_POPUP_RADIUS, ON_SURFACE_CONTAINER,
            ON_SURFACE_VARIANT_ACTIONS, ON_SURFACE_VARIANT_SUMMARY, OUTLINE, RADIUS_LG,
            SURFACE_CONTAINER, TEXT_BODY2, WINDOW_DIMMING,
        },
        theme,
    },
};

const SAFE_MARGIN: f32 = 12.0;
const TRANSFORM_UNMOUNT_EPS: f32 = 0.0015;

/// Animation mode aligned 1:1 with `.reference/miuix/miuix-glass`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PopupMotionMode {
    /// `GlassTransformPopup.kt`: anchor button -> clipped menu morph + staggered blur + close rebound.
    Transform,
    /// `GlassDropdownPopup.kt`: quadratic arc growth (`0.69w`, `0.20` aspect) + exit-only blur.
    ArcDropdown,
}

/// Configuration for [`GlassPopupController`].
#[derive(Debug, Clone)]
pub(crate) struct GlassPopupConfig {
    pub mode: PopupMotionMode,
    pub placement: Placement,
    pub align: Align,
    pub offset: f32,
    pub min_width: f32,
    pub max_width: f32,
    pub max_height: f32,
    pub anchor_icon: Option<IconName>,
}

/// Context provided to popup items so selecting an item closes the enclosing popup cleanly.
#[derive(Clone, Copy)]
pub(crate) struct GlassPopupContext {
    close_fn: Stored<Option<CloseCallback>>,
}

impl GlassPopupContext {
    pub(crate) fn close(self, reason: OpenChangeReason) {
        let cb = self.close_fn.try_with(|opt| opt.clone()).flatten();
        if let Some(f) = cb {
            f(reason);
        }
    }
}

#[derive(Clone, Copy)]
struct PopupAnimState {
    // Transform mode springs (`bounds_p` + decoupled `center_x` / `center_y` for curved liquid arc)
    bounds_p: SpringChannel,
    center_x: SpringChannel,
    center_y: SpringChannel,
    content_t: TimingChannel,
    icon_t: TimingChannel,
    // ArcDropdown mode springs
    size_p: SpringChannel,
    pos_p: SpringChannel,
    fade_t: TimingChannel,
    exit_blur_t: TimingChannel,
    fade_started: bool,
    // Live content height / Y springs for in-place cascading submenu expansion (1:1 zero text scale)
    live_h: SpringChannel,
    live_y: SpringChannel,
    // Close rebound on trigger (`GlassTransformPopup.kt:792-805`)
    rebound_s: SpringChannel,
}

impl PopupAnimState {
    fn new() -> Self {
        Self {
            bounds_p: SpringChannel::settled(0.0).with_threshold(TRANSFORM_UNMOUNT_EPS),
            center_x: SpringChannel::settled(0.0).with_threshold(TRANSFORM_UNMOUNT_EPS),
            center_y: SpringChannel::settled(0.0).with_threshold(TRANSFORM_UNMOUNT_EPS),
            content_t: TimingChannel::settled(0.0),
            icon_t: TimingChannel::settled(1.0),
            size_p: SpringChannel::settled(0.0).with_threshold(TRANSFORM_UNMOUNT_EPS),
            pos_p: SpringChannel::settled(0.0).with_threshold(TRANSFORM_UNMOUNT_EPS),
            fade_t: TimingChannel::settled(0.0),
            exit_blur_t: TimingChannel::settled(0.0),
            fade_started: false,
            live_h: SpringChannel::settled(0.0).with_threshold(0.25),
            live_y: SpringChannel::settled(0.0).with_threshold(0.25),
            rebound_s: SpringChannel::settled(1.0).with_threshold(0.001),
        }
    }
}

/// Computes settled popup `(x, y)` clamped inside the viewport + `safe` insets (`top, right,
/// bottom, left`) with `SAFE_MARGIN` and automatic flip.
/// When `overlap_anchor` is `true` (`PopupMotionMode::Transform`), the popup starts flush with the
/// anchor's corner (`below_y = ay`, `above_y = ay + ah - h`) so a circular icon button morphs with
/// zero gap directly into the expanded menu panel.
#[allow(clippy::too_many_arguments)]
pub(crate) fn compute_popup_rect(
    anchor: (f32, f32, f32, f32),
    size: (f32, f32),
    viewport: (f32, f32),
    safe: (f32, f32, f32, f32),
    placement: Placement,
    align: Align,
    offset: f32,
    overlap_anchor: bool,
    center_anchor_y: bool,
) -> (f32, f32) {
    let (ax, ay, aw, ah) = anchor;
    let (w, h) = size;
    let (sa_top, sa_right, sa_bottom, sa_left) = safe;
    let min_x = SAFE_MARGIN + sa_left;
    let min_y = SAFE_MARGIN + sa_top;
    let right_pad = SAFE_MARGIN + sa_right;
    let bottom_pad = SAFE_MARGIN + sa_bottom;
    let vw = viewport.0.max(w + min_x + right_pad);
    let vh = viewport.1.max(h + min_y + bottom_pad);

    match placement {
        Placement::Bottom | Placement::Top => {
            let raw_y = if center_anchor_y {
                // Exact OS4 `GlassDropdownPopup`: vertically center over right-side Value + chevron,
                // clamped strictly inside viewport safe margins.
                ay + ah * 0.5 - h * 0.5
            } else {
                let (below_y, above_y, space_below, space_above) = if overlap_anchor {
                    let by = ay;
                    let ay_up = ay + ah - h;
                    (by, ay_up, vh - bottom_pad - by, (ay + ah) - min_y)
                } else {
                    let by = ay + ah + offset;
                    let ay_up = ay - offset - h;
                    (by, ay_up, vh - bottom_pad - by, ay - offset - min_y)
                };
                if placement == Placement::Bottom {
                    if space_below >= h || space_below >= space_above {
                        below_y
                    } else {
                        above_y
                    }
                } else if space_above >= h || space_above >= space_below {
                    above_y
                } else {
                    below_y
                }
            };
            let raw_x = match align {
                Align::Start => ax,
                Align::Center => ax + (aw - w) * 0.5,
                Align::End => ax + aw - w,
            };
            (
                raw_x.clamp(min_x, (vw - right_pad - w).max(min_x)),
                raw_y.clamp(min_y, (vh - bottom_pad - h).max(min_y)),
            )
        }
        Placement::Left | Placement::Right => {
            let right_x = ax + aw + offset;
            let left_x = ax - offset - w;
            let space_right = vw - right_pad - right_x;
            let space_left = ax - offset - min_x;
            let raw_x = if placement == Placement::Right {
                if space_right >= w || space_right >= space_left {
                    right_x
                } else {
                    left_x
                }
            } else if space_left >= w || space_left >= space_right {
                left_x
            } else {
                right_x
            };
            let raw_y = match align {
                Align::Start => ay,
                Align::Center => ay + (ah - h) * 0.5,
                Align::End => ay + ah - h,
            };
            (
                raw_x.clamp(min_x, (vw - right_pad - w).max(min_x)),
                raw_y.clamp(min_y, (vh - bottom_pad - h).max(min_y)),
            )
        }
    }
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Shared native frosted glass popup controller + overlay renderer.
#[derive(Clone, Copy)]
pub(crate) struct GlassPopupController {
    id: u64,
    pub mounted: Signal<bool>,
    pub closing: Signal<bool>,
    pub ready: Signal<bool>,
    /// True in [`PopupMotionMode::Transform`] while the morphing overlay owns the circular button's
    /// visual shell so the source trigger button hides seamlessly and never double-renders.
    pub trigger_hidden: Signal<bool>,
    pub trigger_scale: Signal<f32>,
    // Reactive per-frame geometry & optics (written ONLY during active animation frames)
    cur_x: Signal<f32>,
    cur_y: Signal<f32>,
    cur_w: Signal<f32>,
    cur_h: Signal<f32>,
    cur_r: Signal<f32>,
    min_w_sig: Signal<f32>,
    end_w_sig: Signal<f32>,
    shell_alpha: Signal<f32>,
    backdrop_alpha: Signal<f32>,
    content_scale: Signal<f32>,
    content_alpha: Signal<f32>,
    content_blur: Signal<f32>,
    icon_alpha: Signal<f32>,
    icon_scale: Signal<f32>,
    icon_blur: Signal<f32>,
    // Trigger-text center -> expanded-popup center blur flight echo (`ArcDropdown` mode)
    anchor_label: Signal<SharedString>,
    flight_x: Signal<f32>,
    flight_y: Signal<f32>,
    flight_w: Signal<f32>,
    flight_h: Signal<f32>,
    // Stored layout & animation state
    dismiss_cb: Stored<Option<Rc<dyn Fn()>>>,
    open_gen: Stored<u64>,
    anchor_ready: Stored<bool>,
    content_measured: Stored<bool>,
    cached_anchor_rect: Stored<Option<(f32, f32, f32, f32)>>,
    cached_end_size: Stored<Option<(f32, f32)>>,
    anchor_rect: Stored<(f32, f32, f32, f32)>,
    end_size: Stored<(f32, f32)>,
    end_pos: Stored<(f32, f32)>,
    anim: Stored<PopupAnimState>,
    driver: FrameDriver,
    rebound_driver: FrameDriver,
    mode: PopupMotionMode,
    placement: Stored<Placement>,
    align: Stored<Align>,
    offset: f32,
}

impl GlassPopupController {
    pub(crate) fn new(config: &GlassPopupConfig) -> Self {
        Self {
            id: NEXT_POPUP_ID.fetch_add(1, Ordering::Relaxed),
            mounted: signal(false),
            closing: signal(false),
            ready: signal(false),
            trigger_hidden: signal(false),
            trigger_scale: signal(1.0_f32),
            cur_x: signal(0.0_f32),
            cur_y: signal(0.0_f32),
            cur_w: signal(config.min_width),
            cur_h: signal(48.0_f32),
            cur_r: signal(24.0_f32),
            min_w_sig: signal(config.min_width),
            end_w_sig: signal(config.min_width),
            shell_alpha: signal(0.0_f32),
            backdrop_alpha: signal(0.0_f32),
            content_scale: signal(1.0_f32),
            content_alpha: signal(0.0_f32),
            content_blur: signal(0.0_f32),
            icon_alpha: signal(0.0_f32),
            icon_scale: signal(1.0_f32),
            icon_blur: signal(0.0_f32),
            anchor_label: signal(SharedString::from("")),
            flight_x: signal(0.0_f32),
            flight_y: signal(0.0_f32),
            flight_w: signal(64.0_f32),
            flight_h: signal(20.0_f32),
            dismiss_cb: stored(None),
            open_gen: stored(0_u64),
            anchor_ready: stored(false),
            content_measured: stored(false),
            cached_anchor_rect: stored(None),
            cached_end_size: stored(None),
            anchor_rect: stored((24.0, 24.0, 44.0, 44.0)),
            end_size: stored((config.min_width, 160.0)),
            end_pos: stored((24.0, 72.0)),
            anim: stored(PopupAnimState::new()),
            driver: FrameDriver::new(),
            rebound_driver: FrameDriver::new(),
            mode: config.mode,
            placement: stored(config.placement),
            align: stored(config.align),
            offset: config.offset,
        }
    }

    /// Invalidates cached settled natural size when underlying items/groups change.
    pub(crate) fn invalidate_cached_size(self) {
        let _ = self.cached_end_size.try_with(|v| *v = None);
    }

    fn register_active(self) {
        let my_cb = self.dismiss_cb.try_with(|opt| opt.clone()).flatten();
        let prev = ACTIVE_POPUP.with(|slot| {
            let mut guard = slot.borrow_mut();
            let displaced = match guard.as_ref() {
                Some((prev_id, _)) if *prev_id != self.id => guard.take().map(|(_, cb)| cb),
                _ => None,
            };
            if let Some(cb) = my_cb {
                *guard = Some((self.id, cb));
            }
            displaced
        });
        if let Some(close_prev) = prev {
            close_prev();
        }
    }

    fn unregister_active(self) {
        ACTIVE_POPUP.with(|slot| {
            let mut guard = slot.borrow_mut();
            if guard.as_ref().is_some_and(|(cur_id, _)| *cur_id == self.id) {
                *guard = None;
            }
        });
    }

    pub(crate) fn set_placement_align(self, placement: Placement, align: Align) {
        self.placement.replace(placement);
        self.align.replace(align);
    }

    pub(crate) fn set_min_width(self, min_w: f32) {
        if (self.min_w_sig.get_untracked() - min_w).abs() > 0.5 {
            self.min_w_sig.set(min_w);
        }
    }

    /// Updates the trigger's right-side value label echoed along the center-to-center blur
    /// trajectory in [`PopupMotionMode::ArcDropdown`].
    pub(crate) fn set_anchor_label(self, label: SharedString) {
        let _ = self.anchor_label.try_set(label);
    }

    /// Synchronizes controller with open state (`open == true` enters / reverses; `false` exits).
    pub(crate) fn sync_open(self, open: bool, anchor_ref: ElementRef, os4: bool) {
        let is_mounted = self.mounted.get_untracked();
        let is_closing = self.closing.get_untracked();
        let my_gen = self.open_gen.get().wrapping_add(1);
        self.open_gen.replace(my_gen);

        if open {
            self.register_active();
            if is_mounted && !is_closing {
                return;
            }
            if is_mounted && is_closing {
                // Mid-flight reversal: reset exit fade/blur cleanly and preserve instantaneous `(value, velocity)`!
                self.closing.set(false);
                self.shell_alpha.set(1.0);
                self.content_blur.set(0.0);
                self.icon_blur.set(0.0);
                let _ = self.anim.try_with(|a| a.exit_blur_t.snap(0.0));
                if self.ready.get_untracked() {
                    self.start_enter(os4, false);
                } else {
                    self.try_launch_enter(os4);
                }
                return;
            }

            // Fresh open: reuse cached settled size & anchor rect for zero-frame reopen when available,
            // while still refreshing anchor rect in the background (generation-locked against rapid taps).
            let cached_anchor = self.cached_anchor_rect.try_with(|v| *v).flatten();
            let cached_size = self.cached_end_size.try_with(|v| *v).flatten();

            self.closing.set(false);
            self.ready.set(false);
            self.trigger_hidden.set(false);
            self.shell_alpha.set(0.0);
            self.content_alpha.set(0.0);
            self.content_blur.set(0.0);
            self.icon_blur.set(0.0);
            self.backdrop_alpha.set(0.0);

            if let (Some(ar), Some((cw, ch))) = (cached_anchor, cached_size) {
                let _ = self.anchor_rect.try_with(|r| *r = ar);
                let _ = self.flight_w.try_set(ar.2);
                let _ = self.flight_h.try_set(ar.3);
                let _ = self.end_size.try_with(|s| *s = (cw, ch));
                let _ = self.end_w_sig.try_set(cw);
                self.anchor_ready.replace(true);
                self.content_measured.replace(true);
                self.mounted.set(true);
                self.try_launch_enter(os4);
            } else {
                self.anchor_ready.replace(false);
                self.content_measured.replace(false);
                self.mounted.set(true);
            }

            spawn(async move {
                if let Some(m) = anchor_ref.measure().await {
                    if self.open_gen.try_with(|g| *g) != Some(my_gen) {
                        return;
                    }
                    let w = m.frame.size.width.0.max(12.0);
                    let h = m.frame.size.height.0.max(12.0);
                    let rect = (m.page.x.0, m.page.y.0, w, h);
                    let _ = self.anchor_rect.try_with(|r| *r = rect);
                    let _ = self.cached_anchor_rect.try_with(|r| *r = Some(rect));
                    let _ = self.flight_w.try_set(w);
                    let _ = self.flight_h.try_set(h);
                }
                if self.open_gen.try_with(|g| *g) != Some(my_gen) {
                    return;
                }
                if self.anchor_ready.try_with(|r| *r = true).is_some()
                    && self.mounted.try_get() == Some(true)
                    && self.closing.try_get() != Some(true)
                {
                    if self.ready.try_get() == Some(true) {
                        // Refresh settled position smoothly if anchor moved since last cache.
                        self.recompute_settled_pos();
                        if let Some((_, new_y)) = self.end_pos.try_with(|v| *v) {
                            let _ = self.anim.try_with(|a| a.live_y.snap(new_y));
                        }
                        self.apply_frame(os4, self.driver.is_running());
                    } else {
                        self.try_launch_enter(os4);
                    }
                }
            });
        } else if is_mounted && !is_closing {
            self.unregister_active();
            if !self.ready.get_untracked() || reduce_motion() {
                self.driver.stop();
                self.closing.set(false);
                self.anchor_ready.replace(false);
                self.content_measured.replace(false);
                self.ready.set(false);
                self.trigger_hidden.set(false);
                self.content_blur.set(0.0);
                self.icon_blur.set(0.0);
                self.mounted.set(false);
                return;
            }
            self.closing.set(true);
            self.start_exit(os4);
        } else {
            self.unregister_active();
        }
    }

    fn try_launch_enter(self, os4: bool) {
        if self.mounted.try_get() != Some(true)
            || self.closing.try_get() == Some(true)
            || self.ready.try_get() == Some(true)
            || self.anchor_ready.try_with(|v| *v) != Some(true)
            || self.content_measured.try_with(|v| *v) != Some(true)
        {
            return;
        }
        self.recompute_settled_pos();
        let Some((_, end_h)) = self.end_size.try_with(|v| *v) else {
            return;
        };
        let Some((_, end_y)) = self.end_pos.try_with(|v| *v) else {
            return;
        };
        if self
            .anim
            .try_with(|a| {
                a.live_h.snap(end_h);
                a.live_y.snap(end_y);
            })
            .is_none()
        {
            return;
        }
        let has_flight_label = self.anchor_label.try_get().is_some_and(|s| !s.is_empty());
        if self.mode == PopupMotionMode::Transform || has_flight_label {
            let _ = self.trigger_hidden.try_set(true);
        }
        let _ = self.ready.try_set(true);
        self.start_enter(os4, true);
    }

    /// Called from the popup content wrapper's `on_layout` whenever natural `(w, h)` changes.
    pub(crate) fn on_content_layout(self, w: f32, h: f32, os4: bool) {
        if w < 8.0
            || h < 8.0
            || self.mounted.try_get() != Some(true)
            || self.closing.try_get() == Some(true)
        {
            return;
        }
        let was_measured = self.content_measured.try_with(|v| *v).unwrap_or(false);
        let Some((prev_w, prev_h)) = self.end_size.try_with(|v| *v) else {
            return;
        };
        if was_measured && (prev_w - w).abs() < 0.75 && (prev_h - h).abs() < 0.75 {
            return;
        }
        let _ = self.end_size.try_with(|v| *v = (w, h));
        let _ = self.cached_end_size.try_with(|v| *v = Some((w, h)));
        let _ = self.end_w_sig.try_set(w);
        let _ = self.content_measured.try_with(|v| *v = true);

        if self.ready.try_get() != Some(true) {
            self.try_launch_enter(os4);
        } else if self.closing.try_get() != Some(true) {
            self.recompute_settled_pos();
            let Some((_, new_y)) = self.end_pos.try_with(|v| *v) else {
                return;
            };
            // Live in-place height resize (e.g. `DropdownMenuSub` expand/collapse):
            // exact `GlassSecondaryPopup` spring (`0.95, 0.35` grow / `0.95, 0.20` shrink) with 1:1 text scale!
            let spec = if h >= prev_h {
                SpringSpec::folme(0.95, 0.35)
            } else {
                SpringSpec::folme(0.95, 0.20)
            };
            if reduce_motion() {
                let _ = self.anim.try_with(|a| {
                    a.live_h.snap(h);
                    a.live_y.snap(new_y);
                });
                self.apply_frame(os4, false);
            } else {
                let _ = self.anim.try_with(|a| {
                    a.live_h.set_target(h, spec);
                    a.live_y.set_target(new_y, spec);
                });
                self.run_loop(os4);
            }
        }
    }

    fn recompute_settled_pos(self) {
        let win = window();
        let vw = win.width.0.max(360.0);
        let vh = win.height.0.max(360.0);
        let Some(anchor) = self.anchor_rect.try_with(|v| *v) else {
            return;
        };
        let Some(size) = self.end_size.try_with(|v| *v) else {
            return;
        };
        let Some(placement) = self.placement.try_with(|v| *v) else {
            return;
        };
        let Some(align) = self.align.try_with(|v| *v) else {
            return;
        };
        let sa = untracked(safe_area);
        let bottom_inset = sa.bottom.0.max(untracked(keyboard_height).0);
        let pos = compute_popup_rect(
            anchor,
            size,
            (vw, vh),
            (sa.top.0, sa.right.0, bottom_inset, sa.left.0),
            placement,
            align,
            self.offset,
            self.mode == PopupMotionMode::Transform,
            self.mode == PopupMotionMode::ArcDropdown,
        );
        let _ = self.end_pos.try_with(|v| *v = pos);
    }

    fn start_enter(self, os4: bool, fresh: bool) {
        if reduce_motion() {
            self.driver.stop();
            let Some((_, end_h)) = self.end_size.try_with(|v| *v) else {
                return;
            };
            let Some((_, end_y)) = self.end_pos.try_with(|v| *v) else {
                return;
            };
            let _ = self.anim.try_with(|a| {
                a.bounds_p.snap(1.0);
                a.center_x.snap(1.0);
                a.center_y.snap(1.0);
                a.content_t.snap(1.0);
                a.icon_t.snap(0.0);
                a.size_p.snap(1.0);
                a.pos_p.snap(1.0);
                a.fade_t.snap(1.0);
                a.exit_blur_t.snap(0.0);
                a.fade_started = true;
                a.live_h.snap(end_h);
                a.live_y.snap(end_y);
            });
            self.apply_frame(os4, false);
            return;
        }

        if self
            .anim
            .try_with(|a| match self.mode {
                PopupMotionMode::Transform => {
                    if fresh {
                        a.bounds_p.snap(0.0);
                        a.center_x.snap(0.0);
                        a.center_y.snap(0.0);
                        a.content_t.snap(0.0);
                        a.icon_t.snap(1.0);
                    }
                    // Tightly coupled curved-arc springs (`center_x: 0.31s`, `bounds: 0.36s`, `center_y: 0.38s`)
                    // keep the top-right edge anchored to the circular button while tracing a smooth arc.
                    a.bounds_p.set_target(1.0, SpringSpec::folme(0.80, 0.36));
                    a.center_x.set_target(1.0, SpringSpec::folme(0.80, 0.31));
                    a.center_y.set_target(1.0, SpringSpec::folme(0.80, 0.38));
                    // Aligned with `GlassMotion.popupMorphFade` & `popupMorphBlur` (`200ms` enter, `20ms` delay).
                    a.content_t.start(1.0, 200.0, 20.0, Easing::Linear);
                    a.icon_t.start(0.0, 120.0, 0.0, Easing::Linear);
                }
                PopupMotionMode::ArcDropdown => {
                    if fresh {
                        a.size_p.snap(0.0);
                        a.pos_p.snap(0.0);
                        a.fade_t.snap(0.0);
                        a.icon_t.snap(1.0);
                        a.fade_started = false;
                    } else {
                        a.fade_started = true;
                        a.fade_t.start(1.0, 50.0, 0.0, Easing::Linear);
                    }
                    // Exact `GlassDropdownPopup.kt`: ZERO enter blur on panel (`snap()`);
                    // trigger value echo flies & blurs out over `160ms` toward expanded popup center.
                    a.exit_blur_t.snap(0.0);
                    a.icon_t.start(0.0, 160.0, 0.0, Easing::Linear);
                    a.size_p.set_target(1.0, SpringSpec::folme(0.80, 0.35));
                    a.pos_p.set_target(1.0, SpringSpec::folme(0.80, 0.22));
                }
            })
            .is_none()
        {
            return;
        }
        self.apply_frame(os4, true);
        self.run_loop(os4);
    }

    fn start_exit(self, os4: bool) {
        if self
            .anim
            .try_with(|a| match self.mode {
                PopupMotionMode::Transform => {
                    // Keep exit center tightly synced with bounds shrink (`0.27s/0.31s` vs `0.28s`)
                    // so the shrinking circle lands squarely onto the resting icon button with zero droop.
                    a.bounds_p.set_target(0.0, SpringSpec::folme(0.80, 0.28));
                    a.center_x.set_target(0.0, SpringSpec::folme(0.80, 0.27));
                    a.center_y.set_target(0.0, SpringSpec::folme(0.80, 0.31));
                    // Full `180ms` creamy Gaussian blur fade-out so content stays soft throughout exit shrink.
                    a.content_t.start(0.0, 180.0, 0.0, Easing::Linear);
                    a.icon_t.start(1.0, 140.0, 40.0, Easing::Linear);
                }
                PopupMotionMode::ArcDropdown => {
                    a.size_p.set_target(0.0, SpringSpec::folme(0.80, 0.22));
                    a.pos_p.set_target(0.0, SpringSpec::folme(0.80, 0.35));
                    a.fade_started = true;
                    a.fade_t.start(0.0, 200.0, 0.0, Easing::Linear);
                    // Trigger text flies BACK from popup center to original value center while unblurring.
                    a.icon_t.start(1.0, 180.0, 20.0, Easing::Linear);
                    // Exact `GlassDropdownPopup.kt`: exit-only blur `0 -> 30dp` over `200ms Linear`.
                    a.exit_blur_t.start(1.0, 200.0, 0.0, Easing::Linear);
                }
            })
            .is_none()
        {
            return;
        }
        self.apply_frame(os4, true);
        self.run_loop(os4);
    }

    fn trigger_close_rebound(self, exit_velocity: f32) {
        if reduce_motion() {
            let _ = self.trigger_scale.try_set(1.0);
            return;
        }
        // Subtle velocity-coupled anchor rebound (`GlassTransformPopup.kt:792-805`: `folmeSpring(0.80, 0.28)`).
        let impulse = (exit_velocity.abs() * 0.035).clamp(0.18, 0.65);
        if self
            .anim
            .try_with(|a| {
                a.rebound_s.snap(1.0);
                a.rebound_s
                    .inject_velocity(-impulse, SpringSpec::folme(0.80, 0.28));
            })
            .is_none()
        {
            return;
        }
        self.rebound_driver.start(move |dt| {
            let Some((s, active)) = self.anim.try_with(|a| {
                let moving = a.rebound_s.step(dt);
                (a.rebound_s.value, moving)
            }) else {
                return false;
            };
            if !self.trigger_scale.try_set(s.clamp(0.92, 1.04)) {
                return false;
            }
            active
        });
    }

    fn run_loop(self, os4: bool) {
        self.driver.start(move |dt| {
            let Some(closing) = self.closing.try_get() else {
                return false;
            };
            let Some((keep_going, early_unmount, exit_vel)) = self.anim.try_with(|a| {
                let mut moving = false;
                moving |= a.live_h.step(dt);
                moving |= a.live_y.step(dt);

                match self.mode {
                    PopupMotionMode::Transform => {
                        moving |= a.bounds_p.step(dt);
                        moving |= a.center_x.step(dt);
                        moving |= a.center_y.step(dt);
                        moving |= a.content_t.step(dt);
                        moving |= a.icon_t.step(dt);
                        let done_exit = closing
                            && a.bounds_p.value <= TRANSFORM_UNMOUNT_EPS
                            && a.center_x.value <= TRANSFORM_UNMOUNT_EPS
                            && a.center_y.value <= TRANSFORM_UNMOUNT_EPS;
                        (moving && !done_exit, done_exit, a.bounds_p.velocity)
                    }
                    PopupMotionMode::ArcDropdown => {
                        moving |= a.size_p.step(dt);
                        moving |= a.pos_p.step(dt);
                        moving |= a.icon_t.step(dt);
                        if !closing && !a.fade_started && a.size_p.value > 0.1 {
                            a.fade_started = true;
                            a.fade_t.start(1.0, 50.0, 0.0, Easing::Linear);
                        }
                        moving |= a.fade_t.step(dt);
                        moving |= a.exit_blur_t.step(dt);
                        let done_exit = closing
                            && ((!moving)
                                || (a.fade_t.value <= 0.12 && a.icon_t.value >= 0.92)
                                || (a.size_p.value <= 0.005 && a.fade_t.value <= 0.16));
                        (moving && !done_exit, done_exit, 0.0)
                    }
                }
            }) else {
                return false;
            };

            if early_unmount {
                self.unregister_active();
                let _ = self.content_blur.try_set(0.0);
                let _ = self.icon_blur.try_set(0.0);
                let _ = self.icon_alpha.try_set(0.0);
                let _ = self.closing.try_set(false);
                let _ = self.anchor_ready.try_with(|v| *v = false);
                let _ = self.content_measured.try_with(|v| *v = false);
                let _ = self.ready.try_set(false);
                let _ = self.trigger_hidden.try_set(false);
                let _ = self.mounted.try_set(false);
                if self.mode == PopupMotionMode::Transform {
                    self.trigger_close_rebound(exit_vel);
                }
                return false;
            }

            self.apply_frame(os4, keep_going);
            keep_going
        });
    }

    fn apply_frame(self, os4: bool, active: bool) {
        let Some((ax, ay, aw, ah)) = self.anchor_rect.try_with(|v| *v) else {
            return;
        };
        let Some((end_w, _)) = self.end_size.try_with(|v| *v) else {
            return;
        };
        let Some((end_x, _)) = self.end_pos.try_with(|v| *v) else {
            return;
        };
        let win = window();
        let vw = win.width.0.max(360.0);
        let vh = win.height.0.max(360.0);
        let sa = untracked(safe_area);
        let bottom_inset = sa.bottom.0.max(untracked(keyboard_height).0);
        let min_x = SAFE_MARGIN + sa.left.0;
        let min_y = SAFE_MARGIN + sa.top.0;
        let right_pad = SAFE_MARGIN + sa.right.0;
        let bottom_pad = SAFE_MARGIN + bottom_inset;
        let closing = self.closing.try_get().unwrap_or(false);
        let end_r = if os4 { 24.0_f32 } else { 16.0_f32 };

        let Some((
            x,
            y,
            w,
            h,
            r,
            shell_a,
            bg_a,
            c_scale,
            c_alpha,
            c_blur,
            i_alpha,
            i_scale,
            i_blur,
            f_x,
            f_y,
        )) = self.anim.try_with(|a| {
            let target_h = a.live_h.value.max(36.0);
            let target_y = a.live_y.value;
            let anchor_cx = ax + aw * 0.5;
            let anchor_cy = ay + ah * 0.5;
            let end_cx = end_x + end_w * 0.5;
            let end_cy = target_y + target_h * 0.5;

            match self.mode {
                PopupMotionMode::Transform => {
                    let bp = a.bounds_p.value.max(0.0);
                    let cpx = a.center_x.value;
                    let cpy = a.center_y.value;
                    let anchor_r = (ah * 0.5).min(22.0);
                    let w = lerp(aw, end_w, bp).max(24.0);
                    let h = lerp(ah, target_h, bp).max(24.0);
                    let r = lerp(anchor_r, end_r, bp.clamp(0.0, 1.0));
                    let cx = lerp(anchor_cx, end_cx, cpx);
                    let cy = lerp(anchor_cy, end_cy, cpy);
                    let x = cx - w * 0.5;
                    let y = cy - h * 0.5;

                    let c_scale = (w / end_w.max(1.0)).clamp(0.12, 1.25);
                    let c_alpha = a.content_t.value.clamp(0.0, 1.0);
                    let i_alpha = a.icon_t.value.clamp(0.0, 1.0);
                    let i_scale = lerp(1.0, 1.28, bp.clamp(0.0, 1.0));
                    // Elevated creamy Gaussian blur peak (`26dp` -> D2D sigma ~15pt) matching `popupMorphBlur`.
                    let max_sigma = compose_blur_to_d2d_sigma(26.0);
                    let c_blur = if active {
                        (1.0 - c_alpha) * max_sigma
                    } else {
                        0.0
                    };
                    let i_blur = if active && i_alpha > 0.01 {
                        (1.0 - i_alpha) * max_sigma
                    } else {
                        0.0
                    };
                    let shell_a = 1.0_f32;
                    let bg_a = bp.clamp(0.0, 1.0);
                    (
                        x, y, w, h, r, shell_a, bg_a, c_scale, c_alpha, c_blur, i_alpha, i_scale,
                        i_blur, ax, ay,
                    )
                }
                PopupMotionMode::ArcDropdown => {
                    let sp = a.size_p.value.max(0.0);
                    let pp = a.pos_p.value;
                    let start_w = end_w * 0.69;
                    let start_h = start_w * 0.20;
                    let w = lerp(start_w, end_w, sp).max(24.0);
                    let aspect = lerp(0.20, target_h / end_w.max(1.0), sp.clamp(0.0, 1.3));
                    let h = (w * aspect).max(20.0);
                    let start_r = if os4 { 4.0_f32 } else { 8.0_f32 };
                    let r = if closing {
                        lerp(14.0_f32.min(end_r), end_r, sp.clamp(0.0, 1.0))
                    } else {
                        lerp(start_r, end_r, sp.clamp(0.0, 1.0))
                    };

                    // Center-to-center arc interpolation (`GlassDropdownPopup.kt:206-253`):
                    // starts centered over trigger value text, springs toward settled popup center.
                    let align_left = anchor_cx <= vw * 0.5;
                    let start_cx = if align_left {
                        (end_x + start_w * 0.5).clamp(
                            min_x + start_w * 0.5,
                            (vw - right_pad - start_w * 0.5).max(min_x + start_w * 0.5),
                        )
                    } else {
                        (end_x + end_w - start_w * 0.5).clamp(
                            min_x + start_w * 0.5,
                            (vw - right_pad - start_w * 0.5).max(min_x + start_w * 0.5),
                        )
                    };
                    let start_cy = anchor_cy.clamp(
                        min_y + start_h * 0.5,
                        (vh - bottom_pad - start_h * 0.5).max(min_y + start_h * 0.5),
                    );
                    let cx = lerp(start_cx, end_cx, pp);
                    let cy = lerp(start_cy, end_cy, pp);
                    let x = (cx - w * 0.5).clamp(min_x, (vw - right_pad - w).max(min_x));
                    let y = (cy - h * 0.5).clamp(min_y, (vh - bottom_pad - h).max(min_y));

                    let c_scale = (w / end_w.max(1.0)).clamp(0.40, 1.25);
                    let fade = a.fade_t.value.clamp(0.0, 1.0);
                    let shell_a = if closing {
                        ((fade - 0.12) / 0.28).clamp(0.0, 1.0)
                    } else {
                        1.0_f32
                    };
                    let max_exit_sigma = compose_blur_to_d2d_sigma(30.0);
                    let c_blur = if closing && active {
                        a.exit_blur_t.value.clamp(0.0, 1.0) * max_exit_sigma
                    } else {
                        0.0
                    };

                    // Coupled trigger-text blur flight: flies from `(anchor_cx, anchor_cy)`
                    // directly toward `(end_cx, end_cy)` on enter (proportional to panel center delta!)
                    // and returns along the reverse vector on exit while unblurring.
                    let flight_p = pp.clamp(0.0, 1.0);
                    let f_cx = lerp(anchor_cx, end_cx, flight_p);
                    let f_cy = lerp(anchor_cy, end_cy, flight_p);
                    let f_x = f_cx - aw * 0.5;
                    let f_y = f_cy - ah * 0.5;
                    let i_alpha = a.icon_t.value.clamp(0.0, 1.0);
                    let max_flight_sigma = compose_blur_to_d2d_sigma(10.0);
                    let i_blur = if active && i_alpha > 0.01 {
                        (1.0 - i_alpha) * max_flight_sigma
                    } else {
                        0.0
                    };
                    (
                        x, y, w, h, r, shell_a, fade, c_scale, fade, c_blur, i_alpha, 1.0, i_blur,
                        f_x, f_y,
                    )
                }
            }
        })
        else {
            return;
        };

        #[inline]
        fn set_if_dirty(sig: Signal<f32>, next: f32) {
            if let Some(cur) = untracked(|| sig.try_get())
                && (cur - next).abs() > 1e-3
            {
                let _ = sig.try_set(next);
            }
        }
        #[inline]
        fn set_blur_quantized(sig: Signal<f32>, raw: f32) {
            let next = if raw <= 0.1 {
                0.0
            } else {
                (raw / 0.35).round() * 0.35
            };
            if let Some(cur) = untracked(|| sig.try_get())
                && ((cur - next).abs() >= 0.34 || (next == 0.0 && cur != 0.0))
            {
                let _ = sig.try_set(next);
            }
        }

        set_if_dirty(self.cur_x, x);
        set_if_dirty(self.cur_y, y);
        set_if_dirty(self.cur_w, w);
        set_if_dirty(self.cur_h, h);
        set_if_dirty(self.cur_r, r);
        set_if_dirty(self.shell_alpha, shell_a);
        set_if_dirty(self.backdrop_alpha, bg_a);
        set_if_dirty(self.content_scale, c_scale);
        set_if_dirty(self.content_alpha, c_alpha);
        set_blur_quantized(self.content_blur, c_blur);
        set_if_dirty(self.icon_alpha, i_alpha);
        set_if_dirty(self.icon_scale, i_scale);
        set_blur_quantized(self.icon_blur, i_blur);
        set_if_dirty(self.flight_x, f_x);
        set_if_dirty(self.flight_y, f_y);
    }

    /// Renders the full-window transparent `overlay()` popup shell whenever `mounted` is true.
    pub(crate) fn render_overlay<F, E>(
        self,
        scope: CapturedScope,
        config: GlassPopupConfig,
        on_dismiss: impl Fn(OpenChangeReason) + Clone + 'static,
        build_content: F,
    ) -> impl IntoElement
    where
        F: Fn() -> E + 'static,
        E: IntoElement,
    {
        let t = theme();
        let glass_shadow = vec![BoxShadow {
            offset_x: px(0.0),
            offset_y: px(2.0),
            blur: px(32.0),
            spread: px(0.0),
            color: rgba(0x00000018).into(),
            inset: false,
        }];
        let on_dismiss_rc: Rc<dyn Fn(OpenChangeReason)> = Rc::new(on_dismiss);
        let dismiss_mutex = on_dismiss_rc.clone();
        self.dismiss_cb.replace(Some(Rc::new(move || {
            dismiss_mutex(OpenChangeReason::PressOutside)
        })));
        cleanup(move || self.unregister_active());
        let close_fn_store = stored(Some(on_dismiss_rc.clone()));
        let cfg_mode = config.mode;
        let max_w = config.max_width;
        let max_h = config.max_height;
        let anchor_icon = config.anchor_icon;

        when(
            move || self.mounted.get(),
            move || {
                scope.provide();
                provide_context(crate::components::scroll_area::ModalSurfaceContext);
                provide_text_color();
                provide_context(GlassPopupContext {
                    close_fn: close_fn_store,
                });
                // Re-clamp popup bounds if keyboard height changes while open.
                effect(move || {
                    let _kb = keyboard_height();
                    if self.ready.get_untracked() && !self.closing.get_untracked() {
                        untracked(|| {
                            self.recompute_settled_pos();
                            if let Some((_, new_y)) = self.end_pos.try_with(|v| *v) {
                                let _ = self.anim.try_with(|a| a.live_y.snap(new_y));
                            }
                            self.apply_frame(t.is_os4(), self.driver.is_running());
                        });
                    }
                });
                let dismiss_esc = on_dismiss_rc.clone();
                let dismiss_outside_down = on_dismiss_rc.clone();
                let dismiss_outside_press = on_dismiss_rc.clone();
                let anchor_icon_vis = anchor_icon.clone();
                let anchor_icon_draw = anchor_icon.clone();

                // `.inset_0()` is mandatory on `overlay()` so the full-window outside-click
                // backdrop scrim covers the entire window instead of collapsing to `0x0`.
                overlay()
                    .inset_0()
                    .font_family(miuix_font_family())
                    .on_cancel(move || dismiss_esc(OpenChangeReason::Cancel))
                    .child(
                        view()
                            .relative()
                            .w_full()
                            .h_full()
                            .font_family(miuix_font_family())
                            .bg(AdaptiveColor::TRANSPARENT)
                            .pointer_events(move || {
                                if self.closing.get() {
                                    PointerEvents::None
                                } else {
                                    PointerEvents::Auto
                                }
                            })
                            // Full-window outside-click dismissal hit layer (`on_press_down` for
                            // immediate desktop dismiss + `on_press` for synthetic/a11y press).
                            .child(
                                view()
                                    .test_id("glass-popup-backdrop")
                                    .absolute()
                                    .inset_0()
                                    .bg(move || {
                                        if t.is_os4() {
                                            AdaptiveColor::TRANSPARENT
                                        } else {
                                            t.color(WINDOW_DIMMING)
                                                .opacity(self.backdrop_alpha.get())
                                        }
                                    })
                                    .on_press_down(move |_: &PressEvent| {
                                        dismiss_outside_down(OpenChangeReason::PressOutside);
                                    })
                                    .on_press(move |_: &PressEvent| {
                                        dismiss_outside_press(OpenChangeReason::PressOutside);
                                    }),
                            )
                            // Clipped morphing glass container (`cur_x, cur_y, cur_w, cur_h, cur_r`)
                            .child(
                                view()
                                    .test_id("glass-popup-panel")
                                    .absolute()
                                    .left(move || {
                                        if self.ready.get() {
                                            px(self.cur_x.get())
                                        } else {
                                            px(-9999.0)
                                        }
                                    })
                                    .top(move || {
                                        if self.ready.get() {
                                            px(self.cur_y.get())
                                        } else {
                                            px(-9999.0)
                                        }
                                    })
                                    .w(move || {
                                        if self.ready.get() {
                                            px(self.cur_w.get())
                                        } else {
                                            responsive_dialog_max_width(max_w, SAFE_MARGIN)
                                        }
                                    })
                                    .h(move || {
                                        if self.ready.get() {
                                            px(self.cur_h.get())
                                        } else {
                                            px(max_h)
                                        }
                                    })
                                    .rounded(move || {
                                        if self.ready.get() {
                                            px(self.cur_r.get())
                                        } else {
                                            t.length(if t.is_os4() {
                                                GLASS_POPUP_RADIUS
                                            } else {
                                                RADIUS_LG
                                            })
                                        }
                                    })
                                    .overflow_hidden()
                                    .shadow(glass_shadow.clone())
                                    .opacity(move || {
                                        if self.ready.get() {
                                            self.shell_alpha.get()
                                        } else {
                                            0.0_f32
                                        }
                                    })
                                    .pointer_events(move || {
                                        if !self.ready.get() || self.closing.get() {
                                            PointerEvents::None
                                        } else {
                                            PointerEvents::Auto
                                        }
                                    })
                                    // Layer 0 (Sibling): Live frosted glass backdrop — NEVER inside `Styled::blur`!
                                    .child(
                                        view()
                                            .absolute()
                                            .inset_0()
                                            .pointer_events(PointerEvents::None)
                                            .rounded(move || px(self.cur_r.get()))
                                            .border(px(1.0))
                                            .border_color(move || {
                                                t.color(if t.is_os4() {
                                                    GLASS_POPUP_BORDER
                                                } else {
                                                    OUTLINE
                                                })
                                            })
                                            .bg(move || {
                                                if t.is_os4() {
                                                    crate::components::blur::ios_glass_tint(
                                                        t.color(GLASS_POPUP_BACKGROUND),
                                                        0.45,
                                                    )
                                                } else {
                                                    t.color(SURFACE_CONTAINER)
                                                }
                                            })
                                            .backdrop_material(nsh_core::BackdropMaterial::Regular)
                                            .style_when(
                                                move || t.is_os4(),
                                                |s| {
                                                    if nsh_core::element::os()
                                                        == nsh_core::platform::Os::Ios
                                                    {
                                                        s.backdrop_blur(px(30.0))
                                                    } else {
                                                        s.backdrop_blur(px(52.0))
                                                            .backdrop_saturate(1.45)
                                                    }
                                                },
                                            ),
                                    )
                                    // Layer 1 (Sibling): Locked settled-width content (zero mid-flight text wrap reflow!) with real element-own `Styled::blur`
                                    .child(
                                        view()
                                            .test_id("glass-popup-content")
                                            .absolute()
                                            .top(px(0.0))
                                            .left(px(0.0))
                                            .min_w(move || px(self.min_w_sig.get()))
                                            .max_w(move || {
                                                responsive_dialog_max_width(max_w, SAFE_MARGIN)
                                            })
                                            .style_when(
                                                move || self.ready.get(),
                                                move |s| s.w(px(self.end_w_sig.get())),
                                            )
                                            .max_h(px(max_h))
                                            .flex_col()
                                            .origin_top_left()
                                            .scale(move || self.content_scale.get())
                                            .opacity(move || {
                                                if self.ready.get() {
                                                    self.content_alpha.get()
                                                } else {
                                                    0.0_f32
                                                }
                                            })
                                            .text_color(move || t.color(ON_SURFACE_CONTAINER))
                                            .style_with(move |s| {
                                                apply_element_blur(s, self.content_blur.get())
                                            })
                                            .on_layout(move |b: &Bounds<Points>| {
                                                self.on_content_layout(
                                                    b.size.width.0,
                                                    b.size.height.0,
                                                    t.is_os4(),
                                                );
                                            })
                                            .child(build_content()),
                                    )
                                    // Layer 2 (Transform mode only): Anchor icon crossfade echo (`iconMaterial`)
                                    .child(when(
                                        move || {
                                            cfg_mode == PopupMotionMode::Transform
                                                && anchor_icon_vis.is_some()
                                                && self.icon_alpha.get() > 0.01
                                        },
                                        move || {
                                            let ic = anchor_icon_draw.clone();
                                            view()
                                                .absolute()
                                                .inset_0()
                                                .items_center()
                                                .justify_center()
                                                .origin_center()
                                                .scale(move || self.icon_scale.get())
                                                .pointer_events(PointerEvents::None)
                                                .opacity(move || self.icon_alpha.get())
                                                .text_color(move || t.color(ON_SURFACE_CONTAINER))
                                                .style_with(move |s| {
                                                    apply_element_blur(s, self.icon_blur.get())
                                                })
                                                .child(ic.map(|name| {
                                                    icon_view(t, move || name.clone(), || px(20.0))
                                                }))
                                        },
                                    )),
                            )
                            // Unclipped flying trigger-value echo (`ArcDropdown` mode): flies from
                            // original trigger value center -> expanded popup center while blurring & fading.
                            .child(when(
                                move || {
                                    cfg_mode == PopupMotionMode::ArcDropdown
                                        && self.ready.get()
                                        && !self.anchor_label.get().is_empty()
                                        && self.icon_alpha.get() > 0.01
                                },
                                move || {
                                    view()
                                        .test_id("glass-popup-trigger-flight")
                                        .absolute()
                                        .left(move || px(self.flight_x.get()))
                                        .top(move || px(self.flight_y.get()))
                                        .w(move || px(self.flight_w.get()))
                                        .h(move || px(self.flight_h.get()))
                                        .flex_row()
                                        .items_center()
                                        .justify_end()
                                        .gap(px(6.0))
                                        .pointer_events(PointerEvents::None)
                                        .accessibility_elements_hidden(true)
                                        .opacity(move || self.icon_alpha.get())
                                        .style_with(move |s| {
                                            apply_element_blur(s, self.icon_blur.get())
                                        })
                                        .child(
                                            text(move || self.anchor_label.get())
                                                .font_family(miuix_font_family())
                                                .text_right()
                                                .whitespace_nowrap()
                                                .text_size(move || t.length(TEXT_BODY2))
                                                .line_height(move || {
                                                    line_height(t.length(TEXT_BODY2))
                                                })
                                                .text_color(move || {
                                                    t.color(ON_SURFACE_VARIANT_SUMMARY)
                                                }),
                                        )
                                        .child(
                                            view()
                                                .text_color(move || {
                                                    t.color(ON_SURFACE_VARIANT_ACTIONS)
                                                })
                                                .child(icon_view(
                                                    t,
                                                    || IconName::ChevronsUpDown,
                                                    || px(15.0),
                                                )),
                                        )
                                },
                            )),
                    )
            },
        )
    }
}
