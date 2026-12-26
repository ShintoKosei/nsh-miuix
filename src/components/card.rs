//! `Card`: Miuix rounded container (`16px` radius, `20px` in OS4 `Glass` variant)
//! with clipping, native `AnimatedValue` + `Spring` `Sink` (`spring(0.80, 600.0)`)
//! and quadrant-aware `Tilt` (`±8°`, `spring(0.60, 400.0)`) size-attenuated press
//! feedback, `MiuixIndication` highlight wash, `holdDown` latch, and `onPress` /
//! `onLongPress` events aligned 1:1 with `Card.kt`, `PressFeedback.kt`, and
//! `MiuixIndication.kt`.

use std::fmt::Write;

use nsh_core::{element::ImageSrc, prelude::*};

use crate::{
    foundation::{
        icon::provide_text_color,
        press::{CARD_SCALE, PressController, TILT_DEGREES},
    },
    theme::{
        seeds::SPACING,
        semantic::{
            CARD, CARD_FOREGROUND, GLASS_EDGE_STROKE, GLASS_SURFACE_BACKGROUND, ON_PRIMARY_VARIANT,
            ON_SECONDARY_VARIANT, ON_SURFACE, PRIMARY_VARIANT, RADIUS_FULL, RADIUS_LG, RADIUS_XL,
            SECONDARY_VARIANT,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// Default [`Card`] background fill (`surface-container`).
    CARD_BACKGROUND: Color = "card-background" => |t| t.color(CARD),
    /// Default [`Card`] text color (`on-surface-container`).
    CARD_TEXT: Color = "card-text" => |t| t.color(CARD_FOREGROUND),
    /// Primary variant [`Card`] background fill (`primary-variant`).
    CARD_PRIMARY_BACKGROUND: Color = "card-primary-background" => |t| t.color(PRIMARY_VARIANT),
    /// Primary variant [`Card`] text color (`on-primary-variant`).
    CARD_PRIMARY_FOREGROUND: Color = "card-primary-foreground" => |t| t.color(ON_PRIMARY_VARIANT),
    /// Secondary variant [`Card`] background fill (`secondary-variant`).
    CARD_SECONDARY_BACKGROUND: Color = "card-secondary-background" => |t| t.color(SECONDARY_VARIANT),
    /// Secondary variant [`Card`] text color (`on-secondary-variant`).
    CARD_SECONDARY_FOREGROUND: Color = "card-secondary-foreground" => |t| t.color(ON_SECONDARY_VARIANT),
    /// [`Card`] corner radius (`16px` by default).
    CARD_RADIUS: Length = "card-radius" => |t| t.length(RADIUS_LG),
    /// [`Card`] inner padding when `padded` is enabled (`16px` by default).
    CARD_PADDING: Length = "card-padding" => |t| t.length(SPACING) * 4.0,
}

/// Visual tone of a [`Card`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CardVariant {
    /// Standard Miuix `surface-container` card (`#ffffff` light / `#242424` dark).
    #[default]
    Default,
    /// Accent primary card (`primary-variant`).
    Primary,
    /// Subtle secondary card (`secondary-variant`).
    Secondary,
    /// OS4 frosted glass card (`20px` radius, `backdrop-blur`, specular rim).
    Glass,
}

nsh_core::static_reactive!(CardVariant: CardVariant);

/// Geometric silhouette of a [`Card`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CardShape {
    /// Standard Miuix rounded rectangle (`16px` / `20px` in Glass variant).
    #[default]
    Default,
    /// Full circle / pill silhouette (`rounded-full`).
    Circle,
    /// 5-pointed rounded star silhouette (`NavigationExpansionSection.kt` `StarShape`).
    Star,
}

nsh_core::static_reactive!(CardShape: CardShape);

/// Generates a symmetric 5-pointed rounded star SVG (`104×104`, outer `r = 50`, inner `r = 25`,
/// matching `NavigationExpansionSection.kt:38-47` with smooth quadratic corner rounding).
fn rounded_star_svg_markup() -> String {
    use std::f32::consts::PI;
    let mut pts = [(0.0_f32, 0.0_f32); 10];
    for (i, pt) in pts.iter_mut().enumerate() {
        let angle = -PI / 2.0 + (i as f32) * PI / 5.0;
        let r = if i % 2 == 0 { 50.0_f32 } else { 25.0_f32 };
        *pt = (52.0 + r * angle.cos(), 52.0 + r * angle.sin());
    }
    let mut d = String::with_capacity(512);
    for i in 0..10 {
        let prev = pts[(i + 9) % 10];
        let curr = pts[i];
        let next = pts[(i + 1) % 10];
        let corner = if i % 2 == 0 { 6.0_f32 } else { 4.2_f32 };
        let v1 = (prev.0 - curr.0, prev.1 - curr.1);
        let l1 = (v1.0 * v1.0 + v1.1 * v1.1).sqrt().max(1.0);
        let p_in = (curr.0 + v1.0 / l1 * corner, curr.1 + v1.1 / l1 * corner);
        let v2 = (next.0 - curr.0, next.1 - curr.1);
        let l2 = (v2.0 * v2.0 + v2.1 * v2.1).sqrt().max(1.0);
        let p_out = (curr.0 + v2.0 / l2 * corner, curr.1 + v2.1 / l2 * corner);
        if i == 0 {
            let _ = write!(d, "M{:.2},{:.2}", p_in.0, p_in.1);
        } else {
            let _ = write!(d, " L{:.2},{:.2}", p_in.0, p_in.1);
        }
        let _ = write!(
            d,
            " Q{:.2},{:.2} {:.2},{:.2}",
            curr.0, curr.1, p_out.0, p_out.1
        );
    }
    d.push('Z');
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="104" height="104" viewBox="0 0 104 104"><path d="{d}" fill="currentColor"/></svg>"#
    )
}

/// Interactive press feedback style matching `compose-miuix-ui` `PressFeedbackType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CardPressFeedback {
    /// No press transform.
    #[default]
    None,
    /// Miuix `Sink` feedback (`0.94` size-attenuated spring sink, `spring(0.80, 600.0)`).
    Sink,
    /// Miuix `Tilt` feedback (quadrant-aware opposite-edge pivot `±8°`, `spring(0.60, 400.0)`).
    Tilt,
}

nsh_core::static_reactive!(CardPressFeedback: CardPressFeedback);

/// Events emitted by [`Card`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardEvent {
    /// Emitted on a normal tap/click when interactive.
    Press,
    /// Emitted when held down for 500ms without releasing.
    LongPress,
}

/// The props of [`Card`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardProps {
    /// Surface variant (`"default"`, `"primary"`, `"secondary"`, or `"glass"`).
    #[prop(default)]
    pub variant: Prop<CardVariant>,
    /// Geometric silhouette (`"default"`, `"circle"`, or `"star"`).
    #[prop(default)]
    pub shape: Prop<CardShape>,
    /// Adds Miuix `16px` inner padding when `true` (leave `false` for flush grouped list rows).
    #[prop(default)]
    pub padded: Prop<bool>,
    /// Shorthand for `pressFeedback="sink"` when `true`.
    #[prop(default)]
    pub pressable: Prop<bool>,
    /// Press feedback style (`"none"`, `"sink"`, or `"tilt"`).
    #[prop(default)]
    pub press_feedback: Prop<CardPressFeedback>,
    /// Enables `MiuixIndication` touch highlight wash even when `pressFeedback` is `"none"`.
    #[prop(default)]
    pub show_indication: Prop<bool>,
    /// Latches the pressed visual state (e.g. while an attached dialog is open).
    #[prop(default)]
    pub hold_down: Prop<bool>,
    /// Shared element key for cross-screen hero transitions (`nsh 0.10.0+`).
    pub shared_element: Prop<Option<SharedString>>,
    /// Shared container bounds key for cross-screen container morphs (`nsh 0.10.0+`).
    pub shared_bounds: Prop<Option<SharedString>>,
    /// Shared element scope isolating keys within a named namespace (`nsh 0.11+`).
    pub shared_scope: Prop<Option<SharedString>>,
    /// How content follows bounds during a shared-element transition (`"layout"`, `"clip"`, or `"scale"`; `nsh 0.11+`).
    #[prop(default)]
    pub shared_resize: Prop<nsh_core::SharedResize>,
    /// Child content inside the card.
    pub children: Prop<Children>,
}

/// Miuix grouped container with `16px` rounded corners, overflow clipping, and
/// native `AnimatedValue` `Sink` / `Tilt` press feedback and `onLongPress`.
#[component]
pub fn Card(props: CardProps, cx: Scope<CardEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let pressable = props.pressable;
    let press_feedback = props.press_feedback;
    let show_indication = props.show_indication;
    let hold_down = props.hold_down;

    let effective_feedback = move || match press_feedback.get() {
        CardPressFeedback::None if pressable.get() => CardPressFeedback::Sink,
        other => other,
    };
    let is_interactive =
        move || effective_feedback() != CardPressFeedback::None || show_indication.get();

    let init_fb = untracked(effective_feedback);
    let init_interactive = untracked(is_interactive);
    let ctrl = match init_fb {
        CardPressFeedback::Tilt => PressController::tilt(TILT_DEGREES),
        CardPressFeedback::Sink => PressController::sink(CARD_SCALE),
        CardPressFeedback::None => PressController::indication(),
    };

    let pressed = signal(false);
    let saw_press_down = stored(false);

    // Sync `holdDown` prop latch into the native spring controller.
    let hold_memo = computed(move || hold_down.get());
    let first_hold = stored(true);
    effect(move || {
        let held = hold_memo.get();
        ctrl.set_held(held);
        if first_hold.get() {
            first_hold.replace(false);
            if held {
                ctrl.down(true);
            }
            return;
        }
        untracked(|| {
            if held {
                ctrl.down(true);
            } else if !pressed.get_untracked() {
                ctrl.up();
            }
        });
    });

    let shape = props.shape.get_untracked();
    let card_fill = move || match props.variant.get() {
        CardVariant::Default => t.color(CARD_BACKGROUND),
        CardVariant::Primary => t.color(CARD_PRIMARY_BACKGROUND),
        CardVariant::Secondary => t.color(CARD_SECONDARY_BACKGROUND),
        CardVariant::Glass => {
            crate::components::blur::ios_glass_tint(t.color(GLASS_SURFACE_BACKGROUND), 0.35)
        }
    };
    let card_fg = move || match props.variant.get() {
        CardVariant::Default | CardVariant::Glass => t.color(CARD_TEXT),
        CardVariant::Primary => t.color(CARD_PRIMARY_FOREGROUND),
        CardVariant::Secondary => t.color(CARD_SECONDARY_FOREGROUND),
    };

    let root = if shape == CardShape::Star {
        let star_markup = rounded_star_svg_markup();
        let star_base = ImageSrc::svg_markup(&star_markup);
        let star_hover_src = ImageSrc::svg_markup(&star_markup);
        let star_press_src = ImageSrc::svg_markup(&star_markup);
        let star_hover_op = ctrl.hover.interpolate(&[0.0, 1.0], &[0.0, 0.06]);
        let star_press_op = ctrl.indication.interpolate(&[0.0, 1.0], &[0.0, 0.10]);
        view()
            .relative()
            .flex_col()
            .items_center()
            .justify_center()
            .bg(AdaptiveColor::TRANSPARENT)
            .text_color(card_fg)
            .on_layout(move |bounds: &Bounds<Points>| ctrl.record_layout(bounds))
            // Base rounded 5-pointed star fill (`SURFACE_CONTAINER` reactive to Light/Dark/Monet)
            .child(
                view()
                    .test_id("card-star-svg")
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .text_color(card_fill)
                    .child(svg(star_base).w_full().h_full()),
            )
            // Star-clipped hover highlight
            .child(when(
                move || show_indication.get(),
                move || {
                    view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::None)
                        .text_color(move || t.color(ON_SURFACE))
                        .bind_opacity(&star_hover_op)
                        .child(svg(star_hover_src.clone()).w_full().h_full())
                },
            ))
            // Star-clipped press highlight
            .child(when(
                move || show_indication.get(),
                move || {
                    view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::None)
                        .text_color(move || t.color(ON_SURFACE))
                        .bind_opacity(&star_press_op)
                        .child(svg(star_press_src.clone()).w_full().h_full())
                },
            ))
            .child(
                view()
                    .relative()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .child(props.children),
            )
    } else {
        // Exact `Card.kt:93`: `MiuixIndication` highlight wash ONLY when `showIndication` is true
        // (`Sink` & `Tilt` demo cards omit `showIndication` so they stay pure crisp white on hover).
        let indication_overlay = when(
            move || show_indication.get(),
            move || {
                if props.variant.get() == CardVariant::Primary {
                    ctrl.indication_overlay_on_accent()
                } else {
                    ctrl.indication_overlay()
                }
            },
        );
        view()
            .relative()
            .flex_col()
            .overflow_hidden()
            .rounded(move || {
                if shape == CardShape::Circle {
                    t.length(RADIUS_FULL)
                } else if props.variant.get() == CardVariant::Glass {
                    t.length(RADIUS_XL)
                } else {
                    t.length(CARD_RADIUS)
                }
            })
            .bg(card_fill)
            .backdrop_material(nsh_core::BackdropMaterial::Thin)
            .style_when(
                move || props.variant.get() == CardVariant::Glass,
                move |s| {
                    let s = if nsh_core::element::os() == nsh_core::platform::Os::Ios {
                        s.backdrop_blur(px(30.0))
                    } else {
                        s.backdrop_blur(px(22.0))
                    };
                    s.border(px(1.0))
                        .border_color(move || t.color(GLASS_EDGE_STROKE))
                },
            )
            .text_color(card_fg)
            .on_layout(move |bounds: &Bounds<Points>| ctrl.record_layout(bounds))
            .style_when(props.padded, move |s| s.p(move || t.length(CARD_PADDING)))
            .child(props.children)
            .child(indication_overlay)
    };

    let tooltip_lp = use_context::<crate::components::tooltip::TooltipLongPressContext>();
    let root = if init_interactive {
        root.on_mouse_enter(move |_: &MouseEvent| ctrl.hover_enter(show_indication.get_untracked()))
            .on_mouse_leave(move |_: &MouseEvent| ctrl.hover_leave())
            .on_touch(move |ev: &nsh_core::TouchEvent| {
                if ev.phase == nsh_core::TouchPhase::Cancel {
                    pressed.set(false);
                    saw_press_down.replace(false);
                    if !hold_down.get_untracked() {
                        ctrl.cancel();
                    }
                }
            })
            .on_press_down(move |ev: &PressEvent| {
                if !is_interactive() {
                    return;
                }
                pressed.set(true);
                saw_press_down.replace(true);
                if untracked(effective_feedback) != CardPressFeedback::None {
                    ctrl.down_at(ev.position.x.0, ev.position.y.0, true);
                } else {
                    let _ = ctrl.indication.spring(
                        1.0,
                        crate::foundation::motion::MotionTokens::indication_down(),
                    );
                }
            })
            .on_press_up(move |_: &PressEvent| {
                if !is_interactive() {
                    return;
                }
                pressed.set(false);
                if !hold_down.get_untracked() {
                    ctrl.up();
                }
            })
            .on_press(move |ev: &PressEvent| {
                if !is_interactive() {
                    return;
                }
                if !saw_press_down.replace(false) {
                    if untracked(effective_feedback) != CardPressFeedback::None {
                        ctrl.down_at(ev.position.x.0, ev.position.y.0, true);
                    } else {
                        let _ = ctrl.indication.spring(
                            1.0,
                            crate::foundation::motion::MotionTokens::indication_down(),
                        );
                    }
                    if !hold_down.get_untracked() {
                        ctrl.up();
                    }
                }
                cx.emit(CardEvent::Press);
            })
            .on_long_press(move |_: &PressEvent| {
                if is_interactive() {
                    if let Some(lp) = tooltip_lp {
                        lp.fire_mobile();
                    }
                    cx.emit(CardEvent::LongPress);
                }
            })
    } else {
        root
    };

    let shared_el = props.shared_element;
    let shared_bd = props.shared_bounds;
    let shared_sc = props.shared_scope;
    let shared_rs = props.shared_resize;
    let root = root
        .shared_element(move || {
            shared_el
                .get()
                .map(|s| std::sync::Arc::<str>::from(s.as_ref()))
        })
        .shared_bounds(move || {
            shared_bd
                .get()
                .map(|s| std::sync::Arc::<str>::from(s.as_ref()))
        })
        .shared_scope(move || {
            shared_sc
                .get()
                .map(|s| std::sync::Arc::<str>::from(s.as_ref()))
        })
        .shared_resize(move || shared_rs.get())
        .shared_transition(move || {
            let has_key = shared_el.get().is_some() || shared_bd.get().is_some();
            (has_key && !reduce_motion()).then_some(nsh_core::LayoutTransition::spring(
                crate::foundation::motion::MotionTokens::nav_push(),
            ))
        });

    if init_fb != CardPressFeedback::None {
        ctrl.bind(root)
    } else {
        root.bind_scale(&ctrl.scale)
    }
}
