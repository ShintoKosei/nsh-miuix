//! Native spring-driven press feedback aligned 1:1 with `compose-miuix-ui/miuix`
//! `PressFeedback.kt` (`Sink` & `Tilt`) and `MiuixIndication.kt`.
//!
//! Replaces static CSS `:active { scale }` transitions with `AnimatedValue` +
//! `Spring` physics that scale proportionally to element size and complete a
//! crisp dip-and-rebound waveform even on rapid taps.

use std::time::Duration;

use nsh_core::{
    TransformKind,
    element::{AnimatedValue, animated_value},
    prelude::*,
    time::{Instant, now},
};

use crate::foundation::motion::MotionTokens;

/// Default press scale for buttons (`0.95`).
pub const BUTTON_SCALE: f32 = 0.95;
/// Subtle press scale for full-width preference rows (`0.985`).
pub const ROW_SCALE: f32 = 0.985;
/// Press sink scale for interactive cards (`0.94`, exact `PressFeedback.kt:118`).
pub const CARD_SCALE: f32 = 0.94;
/// Default press scale for compact controls like Checkbox/Radio (`0.85`, exact `Checkbox.kt:70`).
pub const SMALL_SCALE: f32 = 0.85;
/// Default tilt angle in degrees (`8.0°`, exact `PressFeedback.kt:167`).
pub const TILT_DEGREES: f32 = 8.0;

/// Exact `PressFeedback.kt:58` size-attenuated strength factor (`ref = 160dp`).
#[inline]
pub fn press_strength(width: f32, height: f32) -> f32 {
    let max_dim = width.max(height);
    let size_ratio = if max_dim > 160.0 {
        max_dim / 160.0
    } else {
        1.0
    };
    2.0 / (1.0 + size_ratio)
}

/// Native GPU `AnimatedValue` press-feedback controller implementing both
/// `PressFeedback.Sink` (`spring(0.80, 600.0)`) and `PressFeedback.Tilt`
/// (`spring(0.60, 400.0)`), plus `MiuixIndication` highlight wash.
#[derive(Clone, Copy)]
pub struct PressController {
    /// Uniform scale animation (`1.0` at rest, dips to size-attenuated `sink_amount`).
    pub scale: AnimatedValue,
    /// X-axis tilt rotation in degrees (`Tilt` mode only, `0.0` at rest).
    pub rot_x: AnimatedValue,
    /// Y-axis tilt rotation in degrees (`Tilt` mode only, `0.0` at rest).
    pub rot_y: AnimatedValue,
    /// Touch highlight intensity (`0.0` idle -> `1.0` pressed, `MiuixIndication.kt`).
    pub indication: AnimatedValue,
    /// Independent pointer hover highlight intensity (`0.0` idle -> `1.0` hovered, decoupled from press scale).
    pub hover: AnimatedValue,
    /// Dynamic transform pivot quadrant (`0=TL, 1=TR, 2=BL, 3=BR, 4=Center`) in `Tilt` mode.
    pub quadrant: Signal<u8>,
    sink_amount: f32,
    tilt_deg: f32,
    is_tilt: bool,
    has_scale: bool,
    size: Stored<(f32, f32)>,
    press_gen: Stored<u64>,
    down_at: Stored<Option<Instant>>,
    held: Stored<bool>,
}

impl PressController {
    /// Creates an overlay-only `MiuixIndication` controller with **ZERO press scale**
    /// (`MiuixIndication.kt:31-197`, used by `BasicComponent`, all `*Preference` rows,
    /// `Button`, `IconButton`, `NavigationRailItem`, `DropdownMenuItem`, and default `Card`).
    pub fn indication() -> Self {
        Self {
            scale: animated_value(1.0),
            rot_x: animated_value(0.0),
            rot_y: animated_value(0.0),
            indication: animated_value(0.0),
            hover: animated_value(0.0),
            quadrant: signal(4),
            sink_amount: 1.0,
            tilt_deg: 0.0,
            is_tilt: false,
            has_scale: false,
            size: stored((160.0, 48.0)),
            press_gen: stored(0),
            down_at: stored(None),
            held: stored(false),
        }
    }

    /// Creates a `Sink` press controller (`PressFeedback.kt:118`: `spring(0.80, 600.0)`).
    /// Only for components whose upstream `.kt` explicitly uses `SinkFeedback`
    /// (`Card(pressFeedback = Sink)`, `Checkbox`, `Radio`).
    pub fn sink(sink_amount: f32) -> Self {
        Self {
            scale: animated_value(1.0),
            rot_x: animated_value(0.0),
            rot_y: animated_value(0.0),
            indication: animated_value(0.0),
            hover: animated_value(0.0),
            quadrant: signal(4),
            sink_amount,
            tilt_deg: 0.0,
            is_tilt: false,
            has_scale: true,
            size: stored((160.0, 48.0)),
            press_gen: stored(0),
            down_at: stored(None),
            held: stored(false),
        }
    }

    /// Creates a `Tilt` press controller (`PressFeedback.kt:167`: `±8°`, `spring(0.60, 400.0)`).
    pub fn tilt(tilt_deg: f32) -> Self {
        Self {
            scale: animated_value(1.0),
            rot_x: animated_value(0.0),
            rot_y: animated_value(0.0),
            indication: animated_value(0.0),
            hover: animated_value(0.0),
            quadrant: signal(4),
            sink_amount: 0.985,
            tilt_deg,
            is_tilt: true,
            has_scale: true,
            size: stored((160.0, 120.0)),
            press_gen: stored(0),
            down_at: stored(None),
            held: stored(false),
        }
    }

    /// Marks whether this controller is externally latched (`hold_down` / open popup)
    /// so touch cancellation during scroll does not clear a deliberately latched highlight.
    pub fn set_held(self, held: bool) {
        let _ = self.held.try_with(|v| *v = held);
    }

    /// Updates cached layout dimensions for `PressFeedback.kt` size attenuation.
    pub fn record_layout(self, bounds: &Bounds<Points>) {
        let w = bounds.size.width.0.max(1.0);
        let h = bounds.size.height.0.max(1.0);
        self.size.replace((w, h));
    }

    /// Smoothly fades in the independent `MiuixIndication` hover highlight layer (`folmeSpring(0.99, 0.15)`).
    pub fn hover_enter(self, enabled: bool) {
        if !enabled {
            return;
        }
        if reduce_motion() {
            self.hover.set(1.0);
        } else {
            let _ = self.hover.spring(1.0, MotionTokens::hover_enter());
        }
    }

    /// Smoothly fades out the independent `MiuixIndication` hover highlight layer (`folmeSpring(0.99, 0.30)`).
    pub fn hover_leave(self) {
        if reduce_motion() {
            self.hover.set(0.0);
        } else {
            let _ = self.hover.spring(0.0, MotionTokens::hover_exit());
        }
    }

    /// Renders the decoupled `MiuixIndication` GPU hover (`0.08` light / `0.06` dark,
    /// exact `MiuixIndication.kt:34-35`) and press (`20/255` light / `36/255` dark) wash layers.
    /// The host element must be `.relative().overflow_hidden()` with its target corner radius.
    pub fn indication_overlay(self) -> View {
        let t = crate::theme::theme();
        view()
            .test_id("miuix-indication-overlay")
            .absolute()
            .inset_0()
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .child(
                view()
                    .test_id("miuix-indication-hover")
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .bg(move || {
                        t.force_color(AdaptiveColor::new(rgba(0x00000014), rgba(0xffffff0f)))
                    })
                    .bind_opacity(&self.hover),
            )
            .child(
                view()
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .bg(move || {
                        t.force_color(AdaptiveColor::new(rgba(0x00000014), rgba(0xffffff24)))
                    })
                    .bind_opacity(&self.indication),
            )
    }

    /// Rounded-capsule `GlassPopupItem` hover/press indicator (`GlassPopup.kt:116-128, 373-384`):
    /// horizontal inset (`7px` top-level / `0px` inside padded sub-card), concentric capsule radius
    /// (`15px` / `14px`), and crisp `0.10` alpha highlight on translucent glass surfaces.
    pub fn indication_overlay_popup(
        self,
        geometry: impl Fn() -> (f32, f32) + Copy + 'static,
    ) -> View {
        let t = crate::theme::theme();
        view()
            .test_id("miuix-popup-capsule-indication")
            .absolute()
            .inset_0()
            .px(move || px(geometry().0))
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .child(
                view()
                    .test_id("miuix-popup-capsule-clip")
                    .relative()
                    .w_full()
                    .h_full()
                    .rounded(move || px(geometry().1))
                    .overflow_hidden()
                    .pointer_events(PointerEvents::None)
                    .child(
                        view()
                            .test_id("miuix-indication-hover")
                            .absolute()
                            .inset_0()
                            .pointer_events(PointerEvents::None)
                            .bg(move || {
                                t.force_color(AdaptiveColor::new(
                                    rgba(0x0000001a),
                                    rgba(0xffffff1a),
                                ))
                            })
                            .bind_opacity(&self.hover),
                    )
                    .child(
                        view()
                            .absolute()
                            .inset_0()
                            .pointer_events(PointerEvents::None)
                            .bg(move || {
                                t.force_color(AdaptiveColor::new(
                                    rgba(0x00000024),
                                    rgba(0xffffff29),
                                ))
                            })
                            .bind_opacity(&self.indication),
                    ),
            )
    }

    /// Subtle translucent gray/white `MiuixIndication` wash for floating circular
    /// `GlassIconButton` (`GlassIconButton.kt:115-119`: press `0.10` light / `0.14` dark
    /// + soft desktop hover `0.06` light / `0.08` dark).
    pub fn indication_overlay_glass_button(self) -> View {
        let t = crate::theme::theme();
        view()
            .absolute()
            .inset_0()
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .child(
                view()
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .bg(move || {
                        t.force_color(AdaptiveColor::new(rgba(0x0000000f), rgba(0xffffff14)))
                    })
                    .bind_opacity(&self.hover),
            )
            .child(
                view()
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .bg(move || {
                        t.force_color(AdaptiveColor::new(rgba(0x0000001a), rgba(0xffffff24)))
                    })
                    .bind_opacity(&self.indication),
            )
    }

    /// Subtle translucent white `MiuixIndication` layer for colored/accent fills
    /// (`Primary` / `Destructive` buttons, `FAB`) so hover brightens crisply
    /// without muddying white text.
    pub fn indication_overlay_on_accent(self) -> View {
        view()
            .absolute()
            .inset_0()
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .child(
                view()
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .bg(AdaptiveColor::from(rgba(0xffffff18)))
                    .bind_opacity(&self.hover),
            )
            .child(
                view()
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .bg(AdaptiveColor::from(rgba(0x0000001a)))
                    .bind_opacity(&self.indication),
            )
    }

    /// Triggers press-down spring physics (center press / keyboard / `nsh_base::button`).
    pub fn down(self, enabled: bool) {
        if !enabled {
            return;
        }
        let (w, h) = self.size.get();
        self.down_at(w * 0.5, h * 0.5, true);
    }

    /// Triggers press-down spring physics using local pointer coordinates `(x, y)`.
    pub fn down_at(self, local_x: f32, local_y: f32, enabled: bool) {
        if !enabled {
            return;
        }
        let next = self.press_gen.get().wrapping_add(1);
        self.press_gen.replace(next);
        self.down_at.replace(Some(now()));

        let (w, h) = self.size.get();
        let strength = press_strength(w, h);
        let reduced = reduce_motion();

        if reduced {
            self.indication.set(1.0);
            return;
        }

        let _ = self.indication.spring(1.0, MotionTokens::indication_down());

        if self.is_tilt {
            let half_w = w * 0.5;
            let half_h = h * 0.5;
            let left = local_x < half_w;
            let top = local_y < half_h;
            let target_ry = if left {
                -self.tilt_deg * strength
            } else {
                self.tilt_deg * strength
            };
            let target_rx = if top {
                self.tilt_deg * strength
            } else {
                -self.tilt_deg * strength
            };
            // Pivot on the edge opposite the pointer quadrant (PressFeedback.kt:168)
            let q = match (left, top) {
                (true, true) => 3,   // bottom-right pivot
                (false, true) => 2,  // bottom-left pivot
                (true, false) => 1,  // top-right pivot
                (false, false) => 0, // top-left pivot
            };
            self.quadrant.set(q);
            let tilt_spring = MotionTokens::press_tilt();
            let _ = self.rot_x.spring(target_rx, tilt_spring);
            let _ = self.rot_y.spring(target_ry, tilt_spring);
            let target_scale = 1.0 + (self.sink_amount - 1.0) * strength;
            let _ = self.scale.spring(target_scale, tilt_spring);
        } else if self.has_scale {
            let target_scale = 1.0 + (self.sink_amount - 1.0) * strength;
            let _ = self.scale.spring(target_scale, MotionTokens::press_sink());
        }
    }

    /// Triggers press-up / cancel spring rebound. Exact `MiuixIndication.kt:38` holds
    /// the press wash briefly (`200ms`) so rapid clicks show a crisp shade transition.
    pub fn up(self) {
        let Some(token) = self.press_gen.try_with(|v| *v) else {
            return;
        };
        let reduced = reduce_motion();
        if reduced {
            self.scale.set(1.0);
            self.rot_x.set(0.0);
            self.rot_y.set(0.0);
            self.indication.set(0.0);
            return;
        }

        let elapsed = self
            .down_at
            .try_with(|v| *v)
            .flatten()
            .map_or(0, |t| now().saturating_duration_since(t).as_millis() as u64);
        let scale_delay = 55_u64.saturating_sub(elapsed);
        let ind_delay = 200_u64.saturating_sub(elapsed);

        if self.has_scale || self.is_tilt {
            let release_transform = move || {
                if self.press_gen.try_with(|v| *v) != Some(token) {
                    return;
                }
                if self.is_tilt {
                    let s = MotionTokens::press_tilt();
                    let _ = self.rot_x.spring(0.0, s);
                    let _ = self.rot_y.spring(0.0, s);
                    let _ = self.scale.spring(1.0, s);
                } else {
                    let _ = self.scale.spring(1.0, MotionTokens::press_sink());
                }
            };

            if scale_delay == 0 {
                release_transform();
            } else {
                set_timeout(Duration::from_millis(scale_delay), release_transform);
            }
        }

        let release_ind = move || {
            if self.press_gen.try_with(|v| *v) != Some(token) {
                return;
            }
            let _ = self.indication.spring(0.0, MotionTokens::indication_up());
        };
        if ind_delay == 0 {
            release_ind();
        } else {
            set_timeout(Duration::from_millis(ind_delay), release_ind);
        }
    }

    /// Immediately releases press highlight and transform on `TouchPhase::Cancel`
    /// (e.g. when a parent scroll view steals the touch), bypassing the click hold window.
    pub fn cancel(self) {
        if self.held.try_with(|v| *v).unwrap_or(false) {
            return;
        }
        let Some(_) = self.press_gen.try_with(|v| {
            *v = v.wrapping_add(1);
        }) else {
            return;
        };
        let _ = self.down_at.try_with(|v| *v = None);
        if reduce_motion() {
            self.scale.set(1.0);
            self.rot_x.set(0.0);
            self.rot_y.set(0.0);
            self.indication.set(0.0);
            return;
        }
        let _ = self.indication.spring(0.0, MotionTokens::indication_up());
        if self.is_tilt {
            let s = MotionTokens::press_tilt();
            let _ = self.rot_x.spring(0.0, s);
            let _ = self.rot_y.spring(0.0, s);
            let _ = self.scale.spring(1.0, s);
        } else if self.has_scale {
            let _ = self.scale.spring(1.0, MotionTokens::press_sink());
        }
    }

    /// Binds this controller's native GPU scale (and `RotateX`/`RotateY` when in `Tilt` mode)
    /// onto any element.
    pub fn bind<E: Element>(self, el: E) -> E {
        if self.is_tilt {
            el.style_when(move || self.quadrant.get() == 0, |s| s.origin_top_left())
                .style_when(move || self.quadrant.get() == 1, |s| s.origin_top_right())
                .style_when(move || self.quadrant.get() == 2, |s| s.origin_bottom_left())
                .style_when(
                    move || self.quadrant.get() == 3,
                    |s| s.origin_bottom_right(),
                )
                .bind_scale(&self.scale)
                .bind_transform(TransformKind::RotateX, &self.rot_x)
                .bind_transform(TransformKind::RotateY, &self.rot_y)
        } else if self.has_scale {
            el.bind_scale(&self.scale)
        } else {
            el
        }
    }

    /// Binds GPU transforms plus `TouchPhase::Cancel` anti-sticky release onto a primitive
    /// [`Interactive`] element (`view()`).
    pub fn bind_interactive<E: Element + Interactive>(self, el: E) -> E {
        let el = el.on_touch(move |ev: &nsh_core::TouchEvent| {
            if ev.phase == nsh_core::TouchPhase::Cancel {
                self.cancel();
            }
        });
        self.bind(el)
    }

    /// Binds GPU transforms plus `TouchPhase::Cancel` anti-sticky release onto a
    /// [`ComponentBuilder`] element (`base_button()`, `base_radio()`, `base_tab()`).
    pub fn bind_component<E: Element + ComponentBuilder>(self, el: E) -> E {
        let el = el.__listen(
            nsh_core::EventKind::Touch,
            nsh_core::element::Listener::from(move |payload: &nsh_core::EventPayload| {
                if let nsh_core::EventPayload::Touch(ev) = payload
                    && ev.phase == nsh_core::TouchPhase::Cancel
                {
                    self.cancel();
                }
            }),
        );
        self.bind(el)
    }
}
