//! Unified Miuix interaction haptic feedback with deterministic Headless counters.
//!
//! All helpers must be called **only** inside genuine user interaction callbacks
//! (`on_press`, `on_change`, drag/wheel handlers, `on_refresh`, `on_long_press`)
//! — never inside reactive `effect` blocks responding to controlled prop updates.

use std::sync::atomic::{AtomicU64, Ordering};

use nsh_core::{Haptic, HapticImpact, element::haptic};

static INTERACTION_HAPTIC_COUNT: AtomicU64 = AtomicU64::new(0);

/// Returns how many user-interaction haptics have fired (for deterministic Headless testing).
pub fn interaction_haptic_count() -> u64 {
    INTERACTION_HAPTIC_COUNT.load(Ordering::SeqCst)
}

/// Resets the user-interaction haptic counter to `0`.
pub fn reset_interaction_haptic_count() {
    INTERACTION_HAPTIC_COUNT.store(0, Ordering::SeqCst);
}

/// Fires a native platform [`Haptic`] and increments [`interaction_haptic_count`].
#[inline]
pub fn trigger_interaction_haptic(kind: Haptic) {
    INTERACTION_HAPTIC_COUNT.fetch_add(1, Ordering::SeqCst);
    haptic(kind);
}

/// Light impact for toggles (`Switch`, `Checkbox`, `Radio`, mobile long-press tooltip).
#[inline]
pub(crate) fn haptic_toggle() {
    trigger_interaction_haptic(Haptic::Impact(HapticImpact::Light));
}

/// Crisp selection tick for discrete steps, magnetic keypoints, wheel slots, pill slots, and menu picks.
#[inline]
pub(crate) fn haptic_selection() {
    trigger_interaction_haptic(Haptic::Selection);
}

/// Light endpoint collision impact when dragging a slider onto `min` or `max`.
#[inline]
pub(crate) fn haptic_endpoint() {
    trigger_interaction_haptic(Haptic::Impact(HapticImpact::Light));
}

/// Soft impact when opening a dropdown / spinner popup or dialog menu.
#[inline]
pub(crate) fn haptic_menu_open() {
    trigger_interaction_haptic(Haptic::Impact(HapticImpact::Soft));
}

/// Medium impact when pull-to-refresh crosses its activation threshold.
#[inline]
pub(crate) fn haptic_refresh() {
    trigger_interaction_haptic(Haptic::Impact(HapticImpact::Medium));
}

/// Per-thumb haptic edge & tick deduplicator shared by `Slider`, `VerticalSlider`,
/// and `RangeSlider`:
/// - Fires `Haptic::Selection` when crossing a discrete `steps` tick or newly entering
///   a magnetic `keyPoints` snap point.
/// - Fires `Haptic::Impact(HapticImpact::Light)` once upon touching `min` or `max`
///   (re-armed only after leaving the endpoint).
#[derive(Debug, Clone, Copy)]
pub(crate) struct SliderHapticTracker {
    last_step_idx: Option<i64>,
    last_kp_idx: Option<usize>,
    at_min: bool,
    at_max: bool,
}

impl SliderHapticTracker {
    pub(crate) fn new(init: f64, min: f64, max: f64, steps: u32, key_points: &[f64]) -> Self {
        let eps = ((max - min).abs() * 1e-4).max(1e-5);
        let step_idx = if steps > 0 && max > min {
            let step_size = (max - min) / f64::from(steps);
            Some(((init.clamp(min, max) - min) / step_size).round() as i64)
        } else {
            None
        };
        let kp_idx = nearest_kp_if_hit(init, key_points, eps);
        Self {
            last_step_idx: step_idx,
            last_kp_idx: kp_idx,
            at_min: (init - min).abs() <= eps,
            at_max: (init - max).abs() <= eps,
        }
    }

    pub(crate) fn on_user_value(
        &mut self,
        val: f64,
        min: f64,
        max: f64,
        steps: u32,
        key_points: &[f64],
        hit_kp: bool,
    ) {
        let eps = ((max - min).abs() * 1e-4).max(1e-5);
        let now_min = (val - min).abs() <= eps;
        let now_max = (val - max).abs() <= eps;

        let mut fired_endpoint = false;
        if now_min {
            if !self.at_min {
                self.at_min = true;
                haptic_endpoint();
                fired_endpoint = true;
            }
        } else {
            self.at_min = false;
        }
        if now_max {
            if !self.at_max {
                self.at_max = true;
                haptic_endpoint();
                fired_endpoint = true;
            }
        } else {
            self.at_max = false;
        }

        if steps > 0 && max > min {
            let step_size = (max - min) / f64::from(steps);
            let idx = ((val.clamp(min, max) - min) / step_size).round() as i64;
            if self.last_step_idx != Some(idx) {
                self.last_step_idx = Some(idx);
                if !fired_endpoint {
                    haptic_selection();
                }
            }
        } else {
            self.last_step_idx = None;
        }

        if hit_kp {
            let kp_idx = nearest_kp_if_hit(val, key_points, eps);
            if kp_idx.is_some() && kp_idx != self.last_kp_idx {
                self.last_kp_idx = kp_idx;
                if !fired_endpoint {
                    haptic_selection();
                }
            }
        } else {
            self.last_kp_idx = None;
        }
    }
}

fn nearest_kp_if_hit(val: f64, key_points: &[f64], eps: f64) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (i, &kp) in key_points.iter().enumerate() {
        let d = (kp - val).abs();
        if d <= eps && best.is_none_or(|(_, bd)| d < bd) {
            best = Some((i, d));
        }
    }
    best.map(|(i, _)| i)
}
