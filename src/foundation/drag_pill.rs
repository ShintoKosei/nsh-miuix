//! Shared dual-edge horizontal liquid drag-scrub engine aligned 1:1 with
//! `compose-miuix-ui/miuix` `NavigationDragTarget.kt` + `GlassMotion.kt`:
//! - Independent `left` and `right` `SpringChannel`s with asymmetric lead
//!   (`folme(0.70, 0.40)`) / trail (`folme(0.75, 0.50)`) physics on tab jumps and
//!   slot crossings, creating genuine liquid pill stretching.
//! - Continuous same-slot horizontal drag tracking (`folme(1.0, 0.15)`) with
//!   velocity-coupled rubber-band tail (`trail = (|dx| * 4).min(60)`), zero
//!   edge-stop cancellation (displayed bounds are clamped per-frame while springs
//!   settle organically), and variable slot-width adaptation.
//! - Press shrink (`0.90`, `folme(0.99, 0.15)` down / `folme(0.99, 0.30)` up).
//! - Unified across `TabRow (GlassSegmented)`, floating `NavigationBar (glass)`,
//!   and collapsed `GlassNavigationRail` top capsule.

use nsh_core::prelude::*;

use crate::foundation::motion::{FrameDriver, SpringChannel, SpringSpec};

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
    pub pill_x: Signal<f32>,
    pub pill_w: Signal<f32>,
    pub pill_scale: Signal<f32>,
    pub pressed: Signal<bool>,
    pub dragging: Signal<bool>,
    pub active_drag_idx: Signal<Option<usize>>,
    slots: Stored<Vec<DragSlot>>,
    settled_id: Stored<Option<u64>>,
    track_page_x: Stored<f32>,
    anim: Stored<DragPillAnim>,
    driver: FrameDriver,
    // Gesture tracking state
    down_valid: Stored<bool>,
    down_local_x: Stored<f32>,
    down_page_x: Stored<f32>,
    grab_offset: Stored<f32>,
    last_page_x: Stored<f32>,
    cur_slot_idx: Stored<usize>,
    drag_claimed: Stored<bool>,
}

impl GlassDragPill {
    pub(crate) fn new() -> Self {
        Self {
            pill_x: signal(0.0_f32),
            pill_w: signal(0.0_f32),
            pill_scale: signal(1.0_f32),
            pressed: signal(false),
            dragging: signal(false),
            active_drag_idx: signal(None),
            slots: stored(Vec::new()),
            settled_id: stored(None),
            track_page_x: stored(0.0_f32),
            anim: stored(DragPillAnim::new()),
            driver: FrameDriver::new(),
            down_valid: stored(false),
            down_local_x: stored(0.0_f32),
            down_page_x: stored(0.0_f32),
            grab_offset: stored(0.0_f32),
            last_page_x: stored(0.0_f32),
            cur_slot_idx: stored(0),
            drag_claimed: stored(false),
        }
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
            // Snap cleanly on container resize (e.g. search button expanding/contracting the bar)
            // when no tab-switch spring is in flight so the pill stays glued 1:1 with zero lag.
            let snap_resize = self
                .anim
                .with(|a| !a.initialized || (!a.left.active && !a.right.active));
            self.sync_settled_slot(slot.id, snap_resize);
        }
    }

    /// Updates slot coordinates on layout/resize without interrupting an active liquid pill flight.
    pub(crate) fn update_slot_geometry(
        self,
        next_slots: Vec<DragSlot>,
        settled: Option<u64>,
        force_snap: bool,
    ) {
        self.slots.replace(next_slots);
        let id = match settled {
            Some(id) => {
                self.settled_id.replace(Some(id));
                id
            }
            None => match self.settled_id.get() {
                Some(id) => id,
                None => return,
            },
        };
        if self.dragging.get_untracked() {
            return;
        }
        if !force_snap && self.driver.is_running() {
            return;
        }
        self.sync_settled_slot(id, true);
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
        self.publish_frame();
    }

    /// Re-springs back to the currently settled slot after an external pager drag cancels.
    pub(crate) fn resync_settled(self) {
        if let Some(id) = self.settled_id.try_with(|v| *v).flatten() {
            self.sync_settled_slot(id, false);
        }
    }

    pub(crate) fn set_track_page_x(self, page_x: f32) {
        self.track_page_x.replace(page_x);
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
            let mut best: Option<(usize, f32)> = None;
            for (i, s) in list.iter().enumerate() {
                if s.w <= 0.5 {
                    continue;
                }
                if x >= s.x && x <= s.x + s.w {
                    return Some((i, *s));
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
            self.anim.with(|a| {
                a.left.snap(target_l);
                a.right.snap(target_r);
                a.initialized = true;
            });
            self.publish_frame();
        } else {
            self.set_dual_edge_targets(target_l, target_r, false);
            self.run_loop();
        }
    }

    /// Drives left & right edges with asymmetric lead/trail springs (`GlassMotion.kt`).
    fn set_dual_edge_targets(self, target_l: f32, target_r: f32, fast_follow: bool) {
        self.anim.with(|a| {
            if !a.initialized {
                a.left.snap(target_l);
                a.right.snap(target_r);
                a.initialized = true;
                return;
            }
            if fast_follow {
                let spec = SpringSpec::folme(1.0, 0.15);
                a.left.set_target(target_l, spec);
                a.right.set_target(target_r, spec);
            } else {
                let lead = SpringSpec::folme(0.70, 0.40);
                let trail = SpringSpec::folme(0.75, 0.50);
                let moving_right = target_l + target_r >= a.left.value + a.right.value;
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

    pub(crate) fn on_touch_start(self, local_x: f32, page_x: f32) {
        self.down_valid.replace(true);
        self.drag_claimed.replace(false);
        self.down_local_x.replace(local_x);
        self.down_page_x.replace(page_x);
        self.last_page_x.replace(page_x);

        if let Some((idx, slot)) = self.slot_at_x(local_x) {
            if slot.disabled {
                return;
            }
            self.active_drag_idx.set(Some(idx));
            if self.settled_id.get() == Some(slot.id) {
                self.pressed.set(true);
                self.animate_scale(0.90, SpringSpec::folme(0.99, 0.15));
            }
        }
    }

    pub(crate) fn on_slot_press_down(self, id: u64) {
        self.drag_claimed.replace(false);
        if let Some((idx, slot)) = self.slot_by_id(id) {
            if slot.disabled {
                return;
            }
            self.active_drag_idx.set(Some(idx));
            if self.settled_id.get() == Some(slot.id) {
                self.pressed.set(true);
                self.animate_scale(0.90, SpringSpec::folme(0.99, 0.15));
            }
        }
    }

    pub(crate) fn on_touch_end_without_drag(self) {
        self.down_valid.replace(false);
        if self.dragging.get_untracked() {
            return;
        }
        self.pressed.set(false);
        self.active_drag_idx.set(None);
        self.animate_scale(1.0, SpringSpec::folme(0.99, 0.30));
    }

    /// Starts a claimed horizontal drag-scrub session using exact window `page_x - track_page_x`,
    /// completely immune to child-target `TouchPoint.location` / `ResponderEvent.location` bubbling.
    pub(crate) fn on_drag_start(self, page_x: f32, delta_x: f32) -> bool {
        let (min_x, max_r) = self.track_bounds();
        if max_r <= min_x + 1.0 {
            return false;
        }
        let start_page_x = page_x - delta_x;
        let start_local_x = start_page_x - self.track_page_x.get();
        self.down_valid.replace(true);
        self.down_local_x.replace(start_local_x);
        self.down_page_x.replace(start_page_x);
        self.last_page_x.replace(page_x);

        let settled = self
            .settled_id
            .get()
            .and_then(|id| self.slot_by_id(id))
            .or_else(|| self.slot_at_x(start_local_x));
        let Some((s_idx, s_slot)) = settled else {
            return false;
        };

        // Latch grabOffset relative to whichever slot was touched down (`NavigationDragTarget.kt`).
        let grab = if let Some((_, touched)) = self.slot_at_x(start_local_x) {
            (start_local_x - touched.x).clamp(0.0, touched.w.max(1.0))
        } else {
            s_slot.w * 0.5
        };
        self.grab_offset.replace(grab);
        self.cur_slot_idx.replace(s_idx);
        self.drag_claimed.replace(true);
        self.dragging.set(true);
        self.pressed.set(true);
        self.animate_scale(0.90, SpringSpec::folme(0.99, 0.15));

        self.apply_drag_position(page_x, 0.0);
        true
    }

    pub(crate) fn on_drag_move(self, page_x: f32) {
        if !self.dragging.get_untracked() {
            return;
        }
        let dx = page_x - self.last_page_x.get();
        self.last_page_x.replace(page_x);
        // Guard against `nsh-core` firing `on_responder_move` on the same frame as grant (`dx == 0`).
        self.apply_drag_position(page_x, dx);
    }

    fn apply_drag_position(self, page_x: f32, dx: f32) {
        let cur_x = self.down_local_x.get() + (page_x - self.down_page_x.get());
        let (min_x, max_r) = self.track_bounds();
        if max_r <= min_x + 1.0 {
            return;
        }
        let Some((next_idx, next_slot)) = self.slot_at_x(cur_x) else {
            return;
        };
        let prev_idx = self.cur_slot_idx.get();
        let changed_slot = next_idx != prev_idx;
        self.cur_slot_idx.replace(next_idx);
        self.active_drag_idx.set(Some(next_idx));

        // Variable slot-width adaptation (`navigationDragWidth`): use hovered slot width clamped to track.
        let pill_w = next_slot.w.min(max_r - min_x).max(16.0);
        let grab = self.grab_offset.get().clamp(0.0, pill_w);
        let max_left = (max_r - pill_w).max(min_x);
        let chip_l = (cur_x - grab).clamp(min_x, max_left);
        let chip_r = chip_l + pill_w;

        let at_edge = (dx > 0.0 && chip_l >= max_left - 0.5) || (dx < 0.0 && chip_l <= min_x + 0.5);
        let trail = if at_edge || dx.abs() < 0.05 {
            0.0
        } else {
            (dx.abs() * 4.0).min(60.0)
        };

        let (target_l, target_r) = if dx > 0.05 {
            ((chip_l - trail).max(min_x), chip_r)
        } else if dx < -0.05 {
            (chip_l, (chip_r + trail).min(max_r))
        } else {
            (chip_l, chip_r)
        };

        if reduce_motion() {
            self.anim.with(|a| {
                a.left.snap(chip_l);
                a.right.snap(chip_r);
                a.initialized = true;
            });
            self.publish_frame();
        } else {
            self.set_dual_edge_targets(target_l, target_r, !changed_slot);
            self.run_loop();
        }
    }

    /// Finishes the drag-scrub gesture. Returns the committed enabled slot `id` (if any).
    pub(crate) fn on_drag_end(self, page_x: f32, cancelled: bool) -> Option<u64> {
        if !self.dragging.get_untracked() {
            return None;
        }
        let cur_x = self.down_local_x.get() + (page_x - self.down_page_x.get());
        self.dragging.set(false);
        self.down_valid.replace(false);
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
            self.pill_scale.set(target);
        } else {
            self.anim.with(|a| a.scale.set_target(target, spec));
            self.run_loop();
        }
    }

    fn publish_frame(self) {
        let (min_x, max_r) = self.track_bounds();
        let (raw_l, raw_r, sc) = self
            .anim
            .with(|a| (a.left.value, a.right.value, a.scale.value));
        // Clamp rendered edges per-frame without cancelling spring velocity so overshoot
        // energy settles organically without ever clipping past the outer capsule border!
        let (disp_l, disp_w) = if max_r > min_x + 1.0 {
            let l = raw_l.clamp(min_x, (max_r - 16.0).max(min_x));
            let r = raw_r.clamp((l + 16.0).min(max_r), max_r);
            (l, (r - l).max(0.0))
        } else {
            (raw_l, (raw_r - raw_l).max(0.0))
        };
        self.pill_x.set(disp_l);
        self.pill_w.set(disp_w);
        self.pill_scale.set(sc.clamp(0.84, 1.08));
    }

    fn run_loop(self) {
        self.driver.start(move |dt| {
            let moving = self.anim.with(|a| {
                let mut m = false;
                m |= a.left.step(dt);
                m |= a.right.step(dt);
                m |= a.scale.step(dt);
                m
            });
            self.publish_frame();
            moving
        });
    }
}
