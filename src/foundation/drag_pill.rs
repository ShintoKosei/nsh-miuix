//! Shared dual-edge horizontal liquid drag-scrub engine aligned 1:1 with
//! `compose-miuix-ui/miuix` `GlassNavigationBar.kt`, `NavigationDragTarget.kt`,
//! and `GlassMotion.kt`:
//! - Immediate `PressDown` liquid spring launch toward the pressed slot with
//!   `grab_offset` anchored to `pressedLeft` (`GlassNavigationBar.kt:453-456, 491`).
//! - Dual-edge asymmetric lead (`folme(0.70, 0.40)`) / trail (`folme(0.75, 0.50)`)
//!   liquid stretch on click jumps, release settle, and cross-slot drag crossings;
//!   tight same-slot drag follow (`folme(1.0, 0.14)`) with velocity-coupled rubber
//!   tail (`(|dx| * 4).min(60)`) inside the current slot (`NavigationDragTarget.kt:17-49`).
//! - Non-destructive runtime slot-geometry retargeting (`update_slot_geometry` never
//!   snaps or stops active springs when `bar_w` resizes, e.g. during trailing search
//!   button contraction, preserving instantaneous spring velocity).
//! - 100% zero-Taffy-relayout 3-piece GPU compositor capsule (`left cap` + `mid rect`
//!   + `right cap` driven exclusively by `AnimatedValue` transforms, with CSS group
//!     flattening on Web for 0px gap / 0% overlap seam at every DPR & scale) plus
//!     VSync frame coalescing for high-frequency `pointermove` events.

use nsh_core::{
    TransformKind,
    element::{AnimatedValue, animated_value, os},
    platform::Os,
    prelude::*,
};

use crate::{
    foundation::motion::{FrameDriver, SpringChannel, SpringSpec},
    theme::{
        Theme,
        semantic::{GLASS_NAV_INDICATOR_BACKGROUND, GLASS_NAV_INDICATOR_PRESSED, PRIMARY},
        theme,
    },
};

/// Resolves the resting or pressed OS4 glass navigation indicator fill (`GlassNavigationBar.kt:185-202`):
/// Monet dynamic color uses `primary` (`0.06/0.12` rest, `0.16/0.26` pressed); non-Monet uses
/// neutral black/white (`GLASS_NAV_INDICATOR_BACKGROUND` / `GLASS_NAV_INDICATOR_PRESSED`).
pub(crate) fn glass_nav_indicator_fill(t: Theme, pressed: bool) -> AdaptiveColor {
    if t.is_monet() {
        let p = t.color(PRIMARY);
        let (a_l, a_d) = if pressed { (0.16, 0.26) } else { (0.06, 0.12) };
        AdaptiveColor::new(Hsla { a: a_l, ..p.light }, Hsla { a: a_d, ..p.dark })
    } else if pressed {
        t.color(GLASS_NAV_INDICATOR_PRESSED)
    } else {
        t.color(GLASS_NAV_INDICATOR_BACKGROUND)
    }
}

/// Measured horizontal slot geometry inside a glass drag-scrub bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DragSlot {
    pub id: u64,
    pub x: f32,
    pub w: f32,
    pub disabled: bool,
}

#[derive(Clone, Copy)]
struct DragPillAnim {
    left: SpringChannel,
    right: SpringChannel,
    scale: SpringChannel,
    initialized: bool,
}

impl DragPillAnim {
    fn new() -> Self {
        Self {
            left: SpringChannel::settled(0.0).with_threshold(0.25),
            right: SpringChannel::settled(0.0).with_threshold(0.25),
            scale: SpringChannel::settled(1.0).with_threshold(0.002),
            initialized: false,
        }
    }
}

/// Shared reactive controller for dual-edge liquid pill indicators across glass bars.
#[derive(Clone, Copy)]
pub(crate) struct GlassDragPill {
    pill_h: f32,
    cap_r: f32,
    /// Settled layout X (frozen during drag/flight so Taffy stays idle; synced once settled).
    pub layout_x: Signal<f32>,
    /// Settled layout width (frozen during drag/flight; synced once settled).
    pub layout_w: Signal<f32>,
    /// Becomes `true` once initial slot geometry is known.
    pub visible: Signal<bool>,
    /// GPU compositor translateX for the left semicircle cap (`origin_left`).
    pub cap_left_tx: AnimatedValue,
    /// GPU compositor translateX for the right semicircle cap (`origin_left`).
    pub cap_right_tx: AnimatedValue,
    /// GPU compositor translateX for the middle flat rectangle (`origin_left`).
    pub mid_tx: AnimatedValue,
    /// GPU compositor scaleX (`mid_w / 100.0`) for the 100px-base middle rectangle.
    pub mid_sx: AnimatedValue,
    /// Live GPU compositor press/release scale (`0.90 <-> 1.0`).
    pub pill_scale_anim: AnimatedValue,
    pub pressed: Signal<bool>,
    pub dragging: Signal<bool>,
    pub active_drag_idx: Signal<Option<usize>>,
    slots: Stored<Vec<DragSlot>>,
    settled_id: Stored<Option<u64>>,
    pressed_slot_id: Stored<Option<u64>>,
    track_page_x: Stored<f32>,
    track_page_x_valid: Stored<bool>,
    anim: Stored<DragPillAnim>,
    driver: FrameDriver,
    // Gesture tracking + VSync input coalescing state.
    // `touch_anchor_local_x` / `touch_anchor_page_x` are isolated from child button `on_press_up`
    // because `nsh-platform-web` `decideGate()` fires `pressOut` before `on_responder_grant`.
    touch_anchor_local_x: Stored<Option<f32>>,
    touch_anchor_page_x: Stored<Option<f32>>,
    down_valid: Stored<bool>,
    down_local_x: Stored<f32>,
    down_page_x: Stored<f32>,
    grab_offset: Stored<f32>,
    last_local_x: Stored<f32>,
    pending_cur_x: Stored<Option<f32>>,
    cur_slot_idx: Stored<usize>,
    drag_claimed: Stored<bool>,
}

impl GlassDragPill {
    pub(crate) fn new(pill_height: f32) -> Self {
        let h = pill_height.max(16.0);
        Self {
            pill_h: h,
            cap_r: h * 0.5,
            layout_x: signal(0.0_f32),
            layout_w: signal(0.0_f32),
            visible: signal(false),
            cap_left_tx: animated_value(0.0_f32),
            cap_right_tx: animated_value(0.0_f32),
            mid_tx: animated_value(0.0_f32),
            mid_sx: animated_value(0.0_f32),
            pill_scale_anim: animated_value(1.0_f32),
            pressed: signal(false),
            dragging: signal(false),
            active_drag_idx: signal(None),
            slots: stored(Vec::new()),
            settled_id: stored(None),
            pressed_slot_id: stored(None),
            track_page_x: stored(0.0_f32),
            track_page_x_valid: stored(false),
            anim: stored(DragPillAnim::new()),
            driver: FrameDriver::new(),
            touch_anchor_local_x: stored(None),
            touch_anchor_page_x: stored(None),
            down_valid: stored(false),
            down_local_x: stored(0.0_f32),
            down_page_x: stored(0.0_f32),
            grab_offset: stored(0.0_f32),
            last_local_x: stored(0.0_f32),
            pending_cur_x: stored(None),
            cur_slot_idx: stored(0),
            drag_claimed: stored(false),
        }
    }

    /// Renders a 100% zero-Taffy-relayout 3-piece GPU compositor capsule (`left cap` + `mid` +
    /// `right cap`) driven exclusively by `AnimatedValue` transforms, plus an optional settled-only
    /// `test_id` anchor for layout inspection after rest.
    pub(crate) fn render_gpu_pill<V, F>(
        self,
        top_px: f32,
        test_id_anchor: Option<&'static str>,
        is_visible: V,
        fill_color: F,
    ) -> View
    where
        V: Fn() -> bool + Copy + 'static,
        F: Fn() -> AdaptiveColor + Copy + 'static,
    {
        let t = theme();
        let pill_h = self.pill_h;
        let cap_r = self.cap_r;
        let is_web = os() == Os::Web;
        let hidden = move || !is_visible() || !self.visible.get();

        // On Web, put alpha on the outer compositing group and render 3 opaque solid RGB pieces
        // with 0.5px overlap into the caps -> CSS Porter-Duff group flattening guarantees 0px gap
        // AND 0% double-alpha seam at every DPR (100%/125%/150%/200%) and every scale (0.90..1.0).
        // On native GPUI, render exact non-overlapping integer-aligned pieces with `fill_color`.
        let piece_bg = move || {
            let c = fill_color();
            if is_web {
                AdaptiveColor::new(Hsla { a: 1.0, ..c.light }, Hsla { a: 1.0, ..c.dark })
            } else {
                c
            }
        };

        let left_cap = view()
            .test_id("glass-pill-cap-l")
            .absolute()
            .top(px(top_px))
            .left(px(0.0))
            .w(px(cap_r))
            .h(px(pill_h))
            .rounded_l(px(cap_r))
            .origin_left()
            .bind_translate_x(&self.cap_left_tx)
            .bind_scale(&self.pill_scale_anim)
            .bg(piece_bg)
            .pointer_events(PointerEvents::None);

        let mid_rect = view()
            .test_id("glass-pill-mid")
            .absolute()
            .top(px(top_px))
            .left(px(0.0))
            .w(px(100.0))
            .h(px(pill_h))
            .origin_left()
            .bind_translate_x(&self.mid_tx)
            .bind_transform(TransformKind::ScaleX, &self.mid_sx)
            .bind_transform(TransformKind::ScaleY, &self.pill_scale_anim)
            .bg(piece_bg)
            .pointer_events(PointerEvents::None);

        let right_cap = view()
            .test_id("glass-pill-cap-r")
            .absolute()
            .top(px(top_px))
            .left(px(0.0))
            .w(px(cap_r))
            .h(px(pill_h))
            .rounded_r(px(cap_r))
            .origin_left()
            .bind_translate_x(&self.cap_right_tx)
            .bind_scale(&self.pill_scale_anim)
            .bg(piece_bg)
            .pointer_events(PointerEvents::None);

        let mut gpu_group = view()
            .absolute()
            .inset_0()
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .style_when(hidden, |s| s.hidden())
            .child(left_cap)
            .child(mid_rect)
            .child(right_cap);

        if is_web {
            gpu_group = gpu_group.opacity(move || {
                let c = fill_color();
                if t.is_dark() { c.dark.a } else { c.light.a }
            });
        }

        let mut root = view()
            .absolute()
            .inset_0()
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .child(gpu_group);

        if let Some(tid) = test_id_anchor {
            root = root.child(
                view()
                    .test_id(tid)
                    .absolute()
                    .top(px(top_px))
                    .left(move || px(self.layout_x.get()))
                    .w(move || px(self.layout_w.get()))
                    .h(px(pill_h))
                    .bg(AdaptiveColor::TRANSPARENT)
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .style_when(hidden, |s| s.hidden()),
            );
        }

        root
    }

    pub(crate) fn upsert_slot(self, slot: DragSlot) {
        self.slots.with(|list| {
            if let Some(existing) = list.iter_mut().find(|s| s.id == slot.id) {
                *existing = slot;
            } else {
                list.push(slot);
            }
            list.sort_by(|a, b| a.x.total_cmp(&b.x));
        });
        if !self.dragging.get_untracked() && self.settled_id.get() == Some(slot.id) && slot.w > 1.0
        {
            let first_init = self.anim.with(|a| !a.initialized);
            self.sync_settled_slot(slot.id, first_init);
        }
    }

    /// Computes exact equal-width `GlassNavigationBar.kt:443-496` slots synchronously from
    /// measured `bar_w` (`content_inset = 8dp`, `overhang = 5dp` -> concentric `3dp` left/right).
    pub(crate) fn sync_equal_slots(self, bar_w: f32, items: &[(u64, bool)], force_snap: bool) {
        let n = items.len();
        if n == 0 || bar_w <= 20.0 {
            return;
        }
        let content_inset = 8.0_f32;
        let overhang = 5.0_f32;
        let slot_w = ((bar_w - content_inset * 2.0) / (n as f32)).max(16.0);
        let chip_w = slot_w + overhang * 2.0;
        let min_left = content_inset - overhang; // 3.0px concentric inset
        let next_slots: Vec<DragSlot> = items
            .iter()
            .enumerate()
            .map(|(i, &(id, disabled))| DragSlot {
                id,
                x: min_left + (i as f32) * slot_w,
                w: chip_w,
                disabled,
            })
            .collect();
        self.update_slot_geometry(next_slots, None, force_snap);
    }

    /// Updates slot coordinates on layout/resize (`GlassNavigationBar.kt:308-321`):
    /// - Snaps ONLY on first initialization (`!anim.initialized`), explicit `force_snap`, or `reduce_motion()`.
    /// - During runtime width changes (e.g. trailing search icon spring contraction or active pill flight),
    ///   retargets `(left, right)` springs WITHOUT stopping `driver` or zeroing instantaneous velocity!
    pub(crate) fn update_slot_geometry(
        self,
        next_slots: Vec<DragSlot>,
        settled: Option<u64>,
        force_snap: bool,
    ) {
        self.slots.replace(next_slots);
        let target_id = match settled {
            Some(id) => {
                self.settled_id.replace(Some(id));
                id
            }
            None => {
                if self.pressed.get_untracked()
                    && !self.dragging.get_untracked()
                    && let Some(pid) = self.pressed_slot_id.get()
                {
                    pid
                } else if let Some(id) = self.settled_id.get() {
                    id
                } else {
                    return;
                }
            }
        };
        if self.dragging.get_untracked() {
            return;
        }
        let Some((_, slot)) = self.slot_by_id(target_id) else {
            return;
        };
        let target_l = slot.x;
        let target_r = slot.x + slot.w;
        let should_snap = force_snap || reduce_motion() || !self.anim.with(|a| a.initialized);
        if should_snap {
            self.driver.stop();
            self.anim.with(|a| {
                a.left.snap(target_l);
                a.right.snap(target_r);
                a.initialized = true;
            });
            self.publish_frame(true);
        } else {
            // Preserve spring velocity while smoothly tracking the moving slot coordinates!
            let already_targeted = self.anim.with(|a| {
                (a.left.target - target_l).abs() <= 0.15
                    && (a.right.target - target_r).abs() <= 0.15
            });
            if !already_targeted {
                self.set_dual_edge_targets(target_l, target_r, false, None);
                self.run_loop();
            }
        }
    }

    pub(crate) fn remove_slot(self, id: u64) {
        self.slots.with(|list| list.retain(|s| s.id != id));
    }

    pub(crate) fn set_settled(self, id: u64, snap: bool) {
        self.settled_id.replace(Some(id));
        if !self.dragging.get_untracked() {
            self.sync_settled_slot(id, snap);
        }
    }

    /// Snaps the indicator smoothly across slots according to a live fractional page index
    /// published by `TabDeck` horizontal swiping (`PagerProgressContext`).
    pub(crate) fn set_fractional_index(self, pos: f32) {
        let Some((l, r)) = self.slots.with(|list| {
            let valid: Vec<DragSlot> = list.iter().copied().filter(|s| s.w > 0.5).collect();
            if valid.is_empty() {
                return None;
            }
            let max_i = valid.len() - 1;
            let clamped = pos.clamp(0.0, max_i as f32);
            let i0 = (clamped.floor() as usize).min(max_i);
            let i1 = (i0 + 1).min(max_i);
            let frac = (clamped - i0 as f32).clamp(0.0, 1.0);
            let s0 = valid[i0];
            let s1 = valid[i1];
            let l = s0.x + (s1.x - s0.x) * frac;
            let r = (s0.x + s0.w) + ((s1.x + s1.w) - (s0.x + s0.w)) * frac;
            Some((l, r))
        }) else {
            return;
        };
        self.driver.stop();
        let _ = self.anim.try_with(|a| {
            a.left.snap(l);
            a.right.snap(r);
            a.initialized = true;
        });
        self.publish_frame(false);
    }

    /// Re-springs back to the currently settled slot after an external pager drag cancels.
    pub(crate) fn resync_settled(self) {
        if let Some(id) = self.settled_id.try_with(|v| *v).flatten() {
            self.sync_settled_slot(id, false);
        }
    }

    pub(crate) fn set_track_page_x(self, page_x: f32) {
        self.track_page_x.replace(page_x);
        self.track_page_x_valid.replace(true);
    }

    pub(crate) fn take_drag_claimed(self) -> bool {
        self.drag_claimed.replace(false)
    }

    fn track_bounds(self) -> (f32, f32) {
        self.slots.with(|list| {
            let mut min_x = f32::MAX;
            let mut max_r = 0.0_f32;
            for s in list.iter().filter(|s| s.w > 0.5) {
                min_x = min_x.min(s.x);
                max_r = max_r.max(s.x + s.w);
            }
            if min_x == f32::MAX {
                (0.0, 0.0)
            } else {
                (min_x, max_r)
            }
        })
    }

    fn slot_by_id(self, id: u64) -> Option<(usize, DragSlot)> {
        self.slots.with(|list| {
            list.iter()
                .enumerate()
                .find(|(_, s)| s.id == id && s.w > 0.5)
                .map(|(i, &s)| (i, s))
        })
    }

    fn slot_at_x(self, x: f32) -> Option<(usize, DragSlot)> {
        self.slots.with(|list| {
            // Use nearest slot center so overlapping overhang regions (`+5dp` each side) partition
            // hit zones cleanly at exact equal slot midpoints (`GlassNavigationBar.kt:445`).
            let mut best: Option<(usize, f32)> = None;
            for (i, s) in list.iter().enumerate() {
                if s.w <= 0.5 {
                    continue;
                }
                let dist = (x - (s.x + s.w * 0.5)).abs();
                if best.is_none_or(|(_, d)| dist < d) {
                    best = Some((i, dist));
                }
            }
            best.map(|(i, _)| (i, list[i]))
        })
    }

    fn sync_settled_slot(self, id: u64, force_snap: bool) {
        let Some((_, slot)) = self.slot_by_id(id) else {
            return;
        };
        let target_l = slot.x;
        let target_r = slot.x + slot.w;
        let should_snap = force_snap || reduce_motion() || !self.anim.with(|a| a.initialized);

        if should_snap {
            self.driver.stop();
            self.anim.with(|a| {
                a.left.snap(target_l);
                a.right.snap(target_r);
                a.initialized = true;
            });
            self.publish_frame(true);
        } else {
            self.set_dual_edge_targets(target_l, target_r, false, None);
            self.run_loop();
        }
    }

    /// Drives left & right edges (`GlassMotion.kt` & `NavigationDragTarget.kt:17-22`):
    /// - `following == true`: tight same-slot drag follow `folme(1.0, 0.14)` on both edges.
    /// - `following == false`: asymmetric lead (`0.70, 0.40`) / trail (`0.75, 0.50`) liquid stretch.
    fn set_dual_edge_targets(
        self,
        target_l: f32,
        target_r: f32,
        following: bool,
        moving_right_hint: Option<bool>,
    ) {
        self.anim.with(|a| {
            if !a.initialized {
                a.left.snap(target_l);
                a.right.snap(target_r);
                a.initialized = true;
                return;
            }
            if following {
                let spec = SpringSpec::folme(1.0, 0.14);
                a.left.set_target(target_l, spec);
                a.right.set_target(target_r, spec);
            } else {
                let lead = SpringSpec::folme(0.70, 0.40);
                let trail = SpringSpec::folme(0.75, 0.50);
                let moving_right = moving_right_hint.unwrap_or(target_l > a.left.value);
                if moving_right {
                    a.right.set_target(target_r, lead);
                    a.left.set_target(target_l, trail);
                } else {
                    a.left.set_target(target_l, lead);
                    a.right.set_target(target_r, trail);
                }
            }
        });
    }

    /// Immediate `PressDown` response (`GlassNavigationBar.kt:453-456, 491`):
    /// locks `touch_anchor_local_x`, derives `track_page_x = page_x - local_x`, locks
    /// `grab_offset` relative to `pressedLeft`, shrinks scale to `0.90`, and immediately
    /// launches asymmetric dual-edge liquid flight toward the pressed slot.
    pub(crate) fn on_touch_start(self, local_x: f32, page_x: f32) {
        self.touch_anchor_local_x.replace(Some(local_x));
        self.touch_anchor_page_x.replace(Some(page_x));
        self.track_page_x.replace(page_x - local_x);
        self.track_page_x_valid.replace(true);
        self.down_valid.replace(true);
        self.drag_claimed.replace(false);
        self.pending_cur_x.replace(None);
        self.down_local_x.replace(local_x);
        self.down_page_x.replace(page_x);
        self.last_local_x.replace(local_x);

        if let Some((idx, slot)) = self.slot_at_x(local_x) {
            if slot.disabled {
                return;
            }
            self.pressed.set(true);
            self.active_drag_idx.set(Some(idx));
            self.pressed_slot_id.replace(Some(slot.id));
            self.cur_slot_idx.replace(idx);
            self.grab_offset
                .replace((local_x - slot.x).clamp(0.0, slot.w.max(1.0)));
            self.animate_scale(0.90, SpringSpec::folme(0.99, 0.15));

            let target_l = slot.x;
            let target_r = slot.x + slot.w;
            if reduce_motion() {
                self.anim.with(|a| {
                    a.left.snap(target_l);
                    a.right.snap(target_r);
                    a.initialized = true;
                });
                self.publish_frame(false);
            } else {
                let already_there = self.anim.with(|a| {
                    a.initialized
                        && (a.left.target - target_l).abs() <= 0.25
                        && (a.right.target - target_r).abs() <= 0.25
                });
                if !already_there {
                    self.set_dual_edge_targets(target_l, target_r, false, None);
                    self.run_loop();
                }
            }
        }
    }

    pub(crate) fn on_slot_press_down(self, id: u64) {
        self.drag_claimed.replace(false);
        if self.down_valid.get() && self.pressed_slot_id.get() == Some(id) {
            return;
        }
        if let Some((idx, slot)) = self.slot_by_id(id) {
            if slot.disabled {
                return;
            }
            self.pressed.set(true);
            self.active_drag_idx.set(Some(idx));
            self.pressed_slot_id.replace(Some(slot.id));
            self.cur_slot_idx.replace(idx);
            if !self.down_valid.get() {
                self.grab_offset.replace(slot.w * 0.5);
            }
            self.animate_scale(0.90, SpringSpec::folme(0.99, 0.15));

            let target_l = slot.x;
            let target_r = slot.x + slot.w;
            if reduce_motion() {
                self.anim.with(|a| {
                    a.left.snap(target_l);
                    a.right.snap(target_r);
                    a.initialized = true;
                });
                self.publish_frame(false);
            } else {
                let already_there = self.anim.with(|a| {
                    a.initialized
                        && (a.left.target - target_l).abs() <= 0.25
                        && (a.right.target - target_r).abs() <= 0.25
                });
                if !already_there {
                    self.set_dual_edge_targets(target_l, target_r, false, None);
                    self.run_loop();
                }
            }
        }
    }

    /// Handles child `base_button::on_press_up`.
    /// CRITICAL for Web (`nsh-platform-web` `decideGate()`): when horizontal drag crosses 4px,
    /// the browser fires `pressOut` -> `on_press_up` immediately BEFORE `on_responder_grant`.
    /// Never clear `touch_anchor_local_x` / `down_valid` / `grab_offset` while a pointer touch is
    /// still active; only release keyboard-only activations (`touch_anchor_local_x.is_none()`).
    pub(crate) fn on_slot_press_up(self) {
        if self.touch_anchor_local_x.get().is_some() || self.dragging.get_untracked() {
            return;
        }
        self.pressed_slot_id.replace(None);
        self.pressed.set(false);
        self.active_drag_idx.set(None);
        self.animate_scale(1.0, SpringSpec::folme(0.99, 0.30));
    }

    /// Cleans up a real `TouchPhase::End` / `TouchPhase::Cancel` on the parent track container.
    pub(crate) fn on_touch_end_without_drag(self, cancelled: bool) {
        self.touch_anchor_local_x.replace(None);
        self.touch_anchor_page_x.replace(None);
        self.down_valid.replace(false);
        self.pending_cur_x.replace(None);
        self.pressed_slot_id.replace(None);
        if self.dragging.get_untracked() {
            return;
        }
        self.pressed.set(false);
        self.active_drag_idx.set(None);
        self.animate_scale(1.0, SpringSpec::folme(0.99, 0.30));
        if cancelled && let Some(settled) = self.settled_id.get() {
            self.sync_settled_slot(settled, false);
        }
    }

    /// Starts a horizontal drag-scrub session using exact synchronous capsule-local coordinates.
    /// Priority: (1) `touch_anchor_local_x` captured at `TouchPhase::Start` (immune to child
    /// `on_press_up` from `PanActivation`), (2) `page_x - delta_x - track_page_x` backup,
    /// (3) `fallback_start_local_x`.
    pub(crate) fn on_drag_start_local(
        self,
        fallback_start_local_x: f32,
        delta_x: f32,
        page_x: Option<f32>,
    ) -> bool {
        let (min_x, max_r) = self.track_bounds();
        if max_r <= min_x + 1.0 {
            return false;
        }
        let (start_local_x, had_anchor) = if let Some(anchor) = self.touch_anchor_local_x.get() {
            (anchor, true)
        } else if let (Some(px), true) = (page_x, self.track_page_x_valid.get()) {
            ((px - delta_x) - self.track_page_x.get(), false)
        } else {
            (fallback_start_local_x, false)
        };
        let cur_x = start_local_x + delta_x;
        self.down_valid.replace(true);
        self.down_local_x.replace(start_local_x);
        self.last_local_x.replace(cur_x);
        self.pending_cur_x.replace(None);

        let touched = self
            .slot_at_x(start_local_x)
            .or_else(|| self.settled_id.get().and_then(|id| self.slot_by_id(id)));
        let Some((s_idx, s_slot)) = touched else {
            return false;
        };

        // Preserve `pressedLeft` grab anchor (`GlassNavigationBar.kt:491`) instead of unfinished lag.
        if !had_anchor {
            self.grab_offset
                .replace((start_local_x - s_slot.x).clamp(0.0, s_slot.w.max(1.0)));
            self.cur_slot_idx.replace(s_idx);
        }
        self.drag_claimed.replace(true);
        self.dragging.set(true);
        self.pressed.set(true);
        self.animate_scale(0.90, SpringSpec::folme(0.99, 0.15));

        self.apply_drag_local(cur_x, delta_x);
        true
    }

    /// O(1) VSync-coalesced pointer move: records only the latest target coordinate and lets
    /// the running `FrameDriver` consume it once per rendered frame.
    pub(crate) fn on_drag_move_local(self, delta_x: f32) {
        if !self.dragging.get_untracked() {
            return;
        }
        let cur_x = self.down_local_x.get() + delta_x;
        if reduce_motion() {
            let dx = cur_x - self.last_local_x.get();
            self.last_local_x.replace(cur_x);
            self.apply_drag_local(cur_x, dx);
            return;
        }
        self.pending_cur_x.replace(Some(cur_x));
        if !self.driver.is_running() {
            self.run_loop();
        }
    }

    pub(crate) fn on_drag_end_local(self, delta_x: f32, cancelled: bool) -> Option<u64> {
        self.pending_cur_x.replace(None);
        let cur_x = self.down_local_x.get() + delta_x;
        self.finish_drag_local(cur_x, cancelled)
    }

    /// Starts a horizontal drag-scrub session from window `page_x - track_page_x`
    /// (used by `GlassNavigationRail` whose `panel_x` is known synchronously).
    pub(crate) fn on_drag_start(self, page_x: f32, delta_x: f32) -> bool {
        let start_page_x = page_x - delta_x;
        let start_local_x = start_page_x - self.track_page_x.get();
        self.touch_anchor_local_x.replace(None);
        self.touch_anchor_page_x.replace(None);
        self.down_valid.replace(false);
        self.down_page_x.replace(start_page_x);
        self.on_drag_start_local(start_local_x, delta_x, Some(page_x))
    }

    pub(crate) fn on_drag_move(self, page_x: f32) {
        let delta_x = page_x - self.down_page_x.get();
        self.on_drag_move_local(delta_x);
    }

    pub(crate) fn on_drag_end(self, page_x: f32, cancelled: bool) -> Option<u64> {
        let delta_x = page_x - self.down_page_x.get();
        self.on_drag_end_local(delta_x, cancelled)
    }

    /// Exact `NavigationDragTarget.kt:17-49` cross-slot dual-edge liquid stretch vs same-slot
    /// tight follow (`folme(1.0, 0.14)` + `<= 60px` velocity rubber trail).
    fn apply_drag_local(self, cur_x: f32, dx: f32) {
        let (min_x, max_r) = self.track_bounds();
        if max_r <= min_x + 1.0 {
            return;
        }
        let Some((next_idx, next_slot)) = self.slot_at_x(cur_x) else {
            return;
        };
        let prev_idx = self.cur_slot_idx.get();
        let changed_item = next_idx != prev_idx;
        if changed_item {
            crate::foundation::haptics::haptic_selection();
        }
        self.cur_slot_idx.replace(next_idx);
        if self.active_drag_idx.get_untracked() != Some(next_idx) {
            self.active_drag_idx.set(Some(next_idx));
        }

        let pill_w = next_slot.w.min(max_r - min_x).max(self.pill_h);
        let grab = self.grab_offset.get().clamp(0.0, pill_w);
        let max_left = (max_r - pill_w).max(min_x);
        let start = (cur_x - grab).clamp(min_x, max_left);
        let end = start + pill_w;

        let trail = if changed_item || dx.abs() < 0.05 {
            0.0
        } else {
            (dx.abs() * 4.0).min(60.0)
        };
        let target_l = if dx > 0.05 && end < max_r - 0.5 {
            start - trail
        } else {
            start
        };
        let target_r = if dx < -0.05 && start > min_x + 0.5 {
            end + trail
        } else {
            end
        };

        if reduce_motion() {
            self.anim.with(|a| {
                a.left.snap(start);
                a.right.snap(end);
                a.initialized = true;
            });
            self.publish_frame(false);
        } else {
            let moving_right = if dx.abs() >= 0.05 {
                Some(dx > 0.0)
            } else {
                None
            };
            self.set_dual_edge_targets(target_l, target_r, !changed_item, moving_right);
            if !self.driver.is_running() {
                self.run_loop();
            }
        }
    }

    fn finish_drag_local(self, cur_x: f32, cancelled: bool) -> Option<u64> {
        if !self.dragging.get_untracked() {
            return None;
        }
        self.dragging.set(false);
        self.touch_anchor_local_x.replace(None);
        self.touch_anchor_page_x.replace(None);
        self.down_valid.replace(false);
        self.pending_cur_x.replace(None);
        self.pressed_slot_id.replace(None);
        self.pressed.set(false);
        self.active_drag_idx.set(None);
        self.animate_scale(1.0, SpringSpec::folme(0.99, 0.30));

        let committed = if cancelled {
            None
        } else {
            self.slot_at_x(cur_x)
                .map(|(_, s)| s)
                .filter(|s| !s.disabled)
        };

        if let Some(dest) = committed {
            self.settled_id.replace(Some(dest.id));
            self.sync_settled_slot(dest.id, false);
            Some(dest.id)
        } else {
            if let Some(settled) = self.settled_id.get() {
                self.sync_settled_slot(settled, false);
            }
            None
        }
    }

    fn animate_scale(self, target: f32, spec: SpringSpec) {
        if reduce_motion() {
            self.anim.with(|a| a.scale.snap(target));
            self.pill_scale_anim.set(target);
            self.publish_frame(false);
        } else {
            self.anim.with(|a| a.scale.set_target(target, spec));
            self.run_loop();
        }
    }

    fn publish_frame(self, settled: bool) {
        let (min_x, max_r) = self.track_bounds();
        let (raw_l, raw_r, sc) = self
            .anim
            .with(|a| (a.left.value, a.right.value, a.scale.value));
        let min_w = self.pill_h.min((max_r - min_x).max(0.0));
        let (disp_l, disp_r) = if max_r > min_x + 1.0 {
            let l = raw_l.clamp(min_x, (max_r - min_w).max(min_x));
            let r = raw_r.clamp((l + min_w).min(max_r), max_r);
            (l, r)
        } else {
            (raw_l, raw_r.max(raw_l))
        };
        let disp_w = (disp_r - disp_l).max(0.0);
        let s = sc.clamp(0.84, 1.08);
        let cap_r = self.cap_r;

        // Compute pixel-aligned 3-piece GPU capsule transforms (ZERO Taffy relayout during flight!).
        let is_web = os() == Os::Web;
        let (l, r, cap_w) = if (s - 1.0).abs() < 0.002 {
            let li = disp_l.round();
            let ri = disp_r.round().max(li + cap_r * 2.0);
            (li, ri, cap_r)
        } else {
            let cx = (disp_l + disp_r) * 0.5;
            let cap_w = cap_r * s;
            let half = ((disp_r - disp_l) * 0.5 * s).max(cap_w);
            (cx - half, cx + half, cap_w)
        };
        let mid_w = (r - l - cap_w * 2.0).max(0.0);

        self.cap_left_tx.set(l);
        self.cap_right_tx.set(r - cap_w);
        if is_web {
            // 0.5px overlap inside CSS isolated group -> 0px hairline gap & 0% double-alpha seam.
            self.mid_tx.set(l + cap_w - 0.5);
            self.mid_sx.set((mid_w + 1.0) / 100.0);
        } else {
            self.mid_tx.set(l + cap_w);
            self.mid_sx.set(mid_w / 100.0);
        }
        self.pill_scale_anim.set(s);

        if disp_w > 1.0 && !self.visible.get_untracked() {
            self.visible.set(true);
        }
        if settled {
            if (self.layout_x.get_untracked() - disp_l).abs() > 0.15 {
                self.layout_x.set(disp_l);
            }
            if (self.layout_w.get_untracked() - disp_w).abs() > 0.15 {
                self.layout_w.set(disp_w);
            }
        }
    }

    fn run_loop(self) {
        self.driver.start(move |dt| {
            // Consume VSync-coalesced pointer drag sample once per frame.
            if self.dragging.get_untracked()
                && let Some(cur_x) = self.pending_cur_x.replace(None)
            {
                let dx = cur_x - self.last_local_x.get();
                self.last_local_x.replace(cur_x);
                self.apply_drag_local(cur_x, dx);
            }
            let moving = self.anim.with(|a| {
                let mut m = false;
                m |= a.left.step(dt);
                m |= a.right.step(dt);
                m |= a.scale.step(dt);
                m
            });
            let settled =
                !moving && !self.dragging.get_untracked() && !self.pressed.get_untracked();
            self.publish_frame(settled);
            moving || self.pending_cur_x.get().is_some()
        });
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use nsh_core::{Size as Viewport, platform::Os, prelude::*, time::Clock};
    use nsh_engine::{ColorScheme, EngineConfig, Environment};
    use nsh_testing::Headless;

    use super::GlassDragPill;

    /// Simulates the exact `nsh-platform-web` `decideGate()` sequence when dragging left from
    /// the rightmost 5th tab (`Settings`, `x ≈ 285px`):
    /// `TouchPhase::Start` -> child `on_press_up` (`pressOut` at 4px pan gate) ->
    /// `on_responder_grant` (with corrupted child-local `ev.location.x ≈ 18px`) ->
    /// `delta_x = -20, -60, -120, -180`.
    /// Asserts `active_drag_idx` traverses `3 (TextStyle) -> 2 (Color) -> 1 (Icon)` smoothly
    /// and NEVER jumps to `0 (Home)`.
    #[test]
    fn web_decide_gate_press_up_preserves_right_to_left_drag_anchor() {
        #[component]
        fn DragAnchorHarness() -> impl IntoElement {
            let pill = GlassDragPill::new(48.0);
            let step = signal(0_usize);
            let trace = signal(SharedString::from("init"));

            // 5 equal slots on a 350px capsule:
            // slot_w = (350 - 16) / 5 = 66.8px -> centers at:
            // 0 (Home): 41.4, 1 (Icon): 108.2, 2 (Color): 175.0, 3 (TextStyle): 241.8, 4 (Settings): 308.6
            pill.sync_equal_slots(
                350.0,
                &[(1, false), (2, false), (3, false), (4, false), (5, false)],
                true,
            );
            pill.set_settled(5, true);

            let run_step = move |next: usize| {
                step.set(next);
                match next {
                    1 => {
                        // TouchPhase::Start lands inside Settings (slot 4, local_x = 285, page_x = 305)
                        pill.on_touch_start(285.0, 305.0);
                        // Web `decideGate()` fires child `on_press_up` BEFORE `on_responder_grant`
                        pill.on_slot_press_up();
                        // `on_responder_grant` receives corrupted child-local x (18.0) + delta_x (-4.0)
                        assert!(pill.on_drag_start_local(18.0, -4.0, Some(301.0)));
                    }
                    2 => pill.on_drag_move_local(-20.0),
                    3 => pill.on_drag_move_local(-60.0),
                    4 => pill.on_drag_move_local(-120.0),
                    5 => pill.on_drag_move_local(-180.0),
                    6 => {
                        let dest = pill.on_drag_end_local(-180.0, false);
                        trace.set(SharedString::from(format!("committed={dest:?}")));
                        return;
                    }
                    _ => {}
                }
                trace.set(SharedString::from(format!(
                    "step={next} idx={:?}",
                    pill.active_drag_idx.get_untracked()
                )));
            };

            view()
                .w_full()
                .h_full()
                .flex_col()
                .child(
                    text(move || {
                        format!("{} live_idx={:?}", trace.get(), pill.active_drag_idx.get())
                    })
                    .test_id("drag-probe"),
                )
                .child(
                    view()
                        .test_id("btn-step")
                        .w(px(60.0))
                        .h(px(30.0))
                        .on_press(move || run_step(step.get_untracked() + 1)),
                )
        }

        let config = EngineConfig {
            viewport: Viewport::new(px(400.0), px(200.0)),
            clock: Clock::manual(SystemTime::UNIX_EPOCH),
            environment: Environment {
                os: Os::Web,
                color_scheme: ColorScheme::Light,
                reduce_motion: false,
                ..Environment::default()
            },
            ..EngineConfig::new(nsh_testing::windowed_root::<DragAnchorHarness>())
        };
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        // Step 1: TouchPhase::Start(285) -> on_slot_press_up -> on_drag_start_local(18, -4)
        app.press("id:btn-step").unwrap();
        app.run_for(Duration::from_millis(24)).unwrap();
        let s1 = app.screen().texts().join(" ");
        assert!(
            s1.contains("live_idx=Some(4)"),
            "After decideGate press_up + grant at -4px, pill must stay in Settings (slot 4), got: {s1}"
        );

        // Step 2: delta_x = -20 -> cur_x = 265 (still TextStyle/Settings boundary: slot 3 or 4, NEVER 0)
        app.press("id:btn-step").unwrap();
        app.run_for(Duration::from_millis(24)).unwrap();
        let s2 = app.screen().texts().join(" ");
        assert!(
            s2.contains("live_idx=Some(3)") || s2.contains("live_idx=Some(4)"),
            "At delta_x=-20 (cur_x=265), pill must be in slot 3/4, never Home(0): {s2}"
        );

        // Step 3: delta_x = -60 -> cur_x = 225 -> TextStyle (slot 3)
        app.press("id:btn-step").unwrap();
        app.run_for(Duration::from_millis(24)).unwrap();
        let s3 = app.screen().texts().join(" ");
        assert!(
            s3.contains("live_idx=Some(3)"),
            "At delta_x=-60 (cur_x=225), pill must be in TextStyle (slot 3): {s3}"
        );

        // Step 4: delta_x = -120 -> cur_x = 165 -> Color (slot 2)
        app.press("id:btn-step").unwrap();
        app.run_for(Duration::from_millis(24)).unwrap();
        let s4 = app.screen().texts().join(" ");
        assert!(
            s4.contains("live_idx=Some(2)"),
            "At delta_x=-120 (cur_x=165), pill must be in Color (slot 2): {s4}"
        );

        // Step 5: delta_x = -180 -> cur_x = 105 -> Icon (slot 1)
        app.press("id:btn-step").unwrap();
        app.run_for(Duration::from_millis(24)).unwrap();
        let s5 = app.screen().texts().join(" ");
        assert!(
            s5.contains("live_idx=Some(1)"),
            "At delta_x=-180 (cur_x=105), pill must be in Icon (slot 1): {s5}"
        );

        // Step 6: Release at delta_x = -180 commits slot id 2 (Icon), never Home (id 1)
        app.press("id:btn-step").unwrap();
        app.run_for(Duration::from_millis(24)).unwrap();
        let s6 = app.screen().texts().join(" ");
        assert!(
            s6.contains("committed=Some(2)"),
            "Release at delta_x=-180 must commit Icon (id=2), got: {s6}"
        );
    }
}
