//! `MorphTrigger` and `MorphOverlay`: shared-anchor frosted glass morph preview
//! card and hoverable grid cell (`MiuixIndication` rounded-rect hover + press),
//! built for `IconPage` and anchor-originated detail previews.
//!
//! - Zero dark/gray screen dimming backdrop: the underlying grid stays bright
//!   and visibly blurred directly behind the high-translucency glass card.
//! - Opening springs the preview card out of the exact clicked cell's window
//!   bounds `(originX, originY, originWidth, originHeight)` into viewport center.
//! - Closing keeps the card mounted via `Presence` while it shrinks and flies
//!   precisely back into the tapped cell bounds before unmounting.

use nsh_core::{TransformKind, element::animated_value, prelude::*};

use crate::{
    foundation::{
        icon::provide_text_color,
        motion::{MotionTokens, Presence},
        press::PressController,
        responsive::responsive_dialog_max_width,
        typography::{line_height, miuix_font_family, semibold},
    },
    theme::{
        capture_scope,
        semantic::{GLASS_EDGE_STROKE, GLASS_POPUP_BACKGROUND, ON_SURFACE, TEXT_TITLE4},
        theme,
    },
};

/// The props of [`MorphTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MorphTriggerProps {
    /// Corner radius in points (`12.0` default, matching `IconPage.kt` grid cells).
    #[prop(default = 12.0)]
    pub corner_radius: Prop<f32>,
    /// Accessible label for screen readers and testing.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Disables hover and press interactions.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Cell content.
    pub children: Prop<Children>,
}

/// Events emitted by [`MorphTrigger`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MorphTriggerEvent {
    /// Emitted on press with the cell's exact window bounds `(x, y, width, height)`.
    #[args(x, y, width, height)]
    Press(f32, f32, f32, f32),
    /// Emitted on long press.
    LongPress,
}

/// Hoverable, pressable rounded tile that supplies `MiuixIndication` soft gray
/// hover/press transitions and reports its exact window bounds on press for
/// [`MorphOverlay`] shared-anchor morphing.
#[component]
pub fn MorphTrigger(props: MorphTriggerProps, cx: Scope<MorphTriggerEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let disabled = props.disabled;
    let corner_radius = props.corner_radius;
    let press_ctrl = PressController::indication();
    let cell_size = stored((80.0_f32, 72.0_f32));

    press_ctrl.bind(
        view()
            .relative()
            .overflow_hidden()
            .rounded(move || px(corner_radius.get().max(0.0)))
            .text_color(move || t.color(ON_SURFACE))
            .accessible(true)
            .role(AccessibilityRole::Button)
            .optional_label(props.accessibility_label)
            .on_layout(move |b: &Bounds<Points>| {
                press_ctrl.record_layout(b);
                cell_size.replace((b.size.width.0.max(1.0), b.size.height.0.max(1.0)));
            })
            .on_mouse_enter(move |_: &MouseEvent| {
                press_ctrl.hover_enter(!disabled.get_untracked());
            })
            .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
            .on_press_down(move |ev: &PressEvent| {
                press_ctrl.down_at(ev.position.x.0, ev.position.y.0, !disabled.get_untracked());
            })
            .on_press_up(move |_: &PressEvent| press_ctrl.up())
            .on_press(move |ev: &PressEvent| {
                if disabled.get_untracked() {
                    return;
                }
                let (w, h) = cell_size.get();
                let x = ev.page_position.x.0 - ev.position.x.0;
                let y = ev.page_position.y.0 - ev.position.y.0;
                cx.emit(MorphTriggerEvent::Press(x, y, w, h));
            })
            .on_long_press(move |_: &PressEvent| {
                if !disabled.get_untracked() {
                    cx.emit(MorphTriggerEvent::LongPress);
                }
            })
            .child(press_ctrl.indication_overlay())
            .child(props.children),
    )
}

/// The props of [`MorphOverlay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MorphOverlayProps {
    /// Whether the frosted glass preview card is open.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Anchor origin X in window coordinates.
    #[prop(default)]
    pub origin_x: Prop<f32>,
    /// Anchor origin Y in window coordinates.
    #[prop(default)]
    pub origin_y: Prop<f32>,
    /// Anchor width in points.
    #[prop(default = 80.0)]
    pub origin_width: Prop<f32>,
    /// Anchor height in points.
    #[prop(default = 72.0)]
    pub origin_height: Prop<f32>,
    /// Optional centered header title rendered inside the glass card.
    pub title: Prop<Option<SharedString>>,
    /// Maximum card width in points (`400.0` default).
    #[prop(default = 400.0)]
    pub max_width: Prop<f32>,
    /// Preview card content.
    pub children: Prop<Children>,
}

/// Events emitted by [`MorphOverlay`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MorphOverlayEvent {
    /// Emitted when clicking outside or pressing Escape to close.
    #[args(open)]
    OpenChange(bool),
    /// Emitted once the reverse morph back to the anchor bounds completes.
    ExitComplete,
}

/// Zero-dim frosted glass preview card that morphs out of the tapped cell's
/// screen bounds into viewport center on open, and shrinks back into those exact
/// bounds on close via `Presence` + native `AnimatedValue` springs.
#[component]
pub fn MorphOverlay(props: MorphOverlayProps, cx: Scope<MorphOverlayEvent>) -> impl IntoElement {
    let t = theme();
    let scope = capture_scope();
    let open = props.open;
    let origin_x = props.origin_x;
    let origin_y = props.origin_y;
    let origin_width = props.origin_width;
    let origin_height = props.origin_height;
    let title = props.title;
    let max_width = props.max_width;

    let card_size = stored((360.0_f32, 340.0_f32));

    let presence = Presence::with_callback(
        move || open.get(),
        MotionTokens::morph_enter(),
        240.0,
        move || cx.emit(MorphOverlayEvent::ExitComplete),
    );

    let tx = animated_value(0.0);
    let ty = animated_value(0.0);
    let sx = animated_value(1.0);
    let sy = animated_value(1.0);
    let card_alpha = animated_value(0.0);

    let compute_anchor_delta = move || {
        let win = window();
        let vw = win.width.0.max(360.0);
        let vh = win.height.0.max(360.0);
        let ox = origin_x.get_untracked();
        let oy = origin_y.get_untracked();
        let ow = origin_width.get_untracked().max(24.0);
        let oh = origin_height.get_untracked().max(24.0);
        let (cw, ch) = card_size.get();
        // If no valid coordinates were supplied (e.g. keyboard open), zoom gently from center.
        let (dx, dy) = if ox.abs() < 0.5 && oy.abs() < 0.5 {
            (0.0_f32, 16.0_f32)
        } else {
            ((ox + ow * 0.5) - vw * 0.5, (oy + oh * 0.5) - vh * 0.5)
        };
        let scale_x = (ow / cw.max(120.0)).clamp(0.18, 0.88);
        let scale_y = (oh / ch.max(120.0)).clamp(0.18, 0.88);
        (dx, dy, scale_x, scale_y)
    };

    let open_memo = computed(move || open.get());
    let first = stored(true);
    effect(move || {
        let is_open = open_memo.get();
        if first.get() {
            first.replace(false);
            if is_open {
                tx.set(0.0);
                ty.set(0.0);
                sx.set(1.0);
                sy.set(1.0);
                card_alpha.set(1.0);
            }
            return;
        }
        untracked(|| {
            let (dx, dy, scale_x, scale_y) = compute_anchor_delta();
            if is_open {
                if reduce_motion() {
                    tx.set(0.0);
                    ty.set(0.0);
                    sx.set(1.0);
                    sy.set(1.0);
                    card_alpha.set(1.0);
                } else {
                    tx.set(dx);
                    ty.set(dy);
                    sx.set(scale_x);
                    sy.set(scale_y);
                    card_alpha.set(0.15);
                    let enter = MotionTokens::morph_enter();
                    let _ = tx.spring(0.0, enter);
                    let _ = ty.spring(0.0, enter);
                    let _ = sx.spring(1.0, enter);
                    let _ = sy.spring(1.0, enter);
                    let _ = card_alpha.spring(1.0, enter);
                }
            } else if reduce_motion() {
                card_alpha.set(0.0);
            } else {
                let exit = MotionTokens::morph_exit();
                let _ = tx.spring(dx, exit);
                let _ = ty.spring(dy, exit);
                let _ = sx.spring(scale_x, exit);
                let _ = sy.spring(scale_y, exit);
                let _ = card_alpha.spring(0.0, exit);
            }
        });
    });

    let glass_shadow = vec![
        BoxShadow {
            offset_x: px(0.0),
            offset_y: px(16.0),
            blur: px(48.0),
            spread: px(0.0),
            color: rgba(0x00000028).into(),
            inset: false,
        },
        BoxShadow {
            offset_x: px(0.0),
            offset_y: px(2.0),
            blur: px(12.0),
            spread: px(0.0),
            color: rgba(0x00000014).into(),
            inset: false,
        },
    ];

    when(
        move || presence.mounted.get(),
        move || {
            scope.provide();
            provide_text_color();

            // Unanchored full-window overlay with ZERO dark/gray dim backdrop.
            overlay()
                .inset_0()
                .font_family(miuix_font_family())
                .on_cancel(move || cx.emit(MorphOverlayEvent::OpenChange(false)))
                .child(
                    view()
                        .w_full()
                        .h_full()
                        .items_center()
                        .justify_center()
                        .p(px(16.0))
                        .bg(AdaptiveColor::TRANSPARENT)
                        .pointer_events(move || {
                            if presence.closing.get() {
                                PointerEvents::None
                            } else {
                                PointerEvents::Auto
                            }
                        })
                        // Transparent click-outside dismissal hit area (no dark veil)
                        .child(
                            view()
                                .absolute()
                                .inset_0()
                                .bg(AdaptiveColor::TRANSPARENT)
                                .on_press(move |_: &PressEvent| {
                                    cx.emit(MorphOverlayEvent::OpenChange(false));
                                }),
                        )
                        // High-translucency frosted glass morph card
                        .child(
                            view()
                                .relative()
                                .w_full()
                                .max_w(move || responsive_dialog_max_width(max_width.get(), 16.0))
                                .flex_col()
                                .p(px(24.0))
                                .rounded(px(28.0))
                                .overflow_hidden()
                                .bg(move || {
                                    crate::components::blur::ios_glass_tint(
                                        t.color(GLASS_POPUP_BACKGROUND),
                                        0.45,
                                    )
                                })
                                .backdrop_material(nsh_core::BackdropMaterial::Regular)
                                .style_when(
                                    || nsh_core::element::os() == nsh_core::platform::Os::Ios,
                                    |s| s.backdrop_blur(px(30.0)),
                                )
                                .style_when(
                                    || nsh_core::element::os() != nsh_core::platform::Os::Ios,
                                    |s| s.backdrop_blur(px(40.0)).backdrop_saturate(1.45),
                                )
                                .border(px(1.0))
                                .border_color(move || t.color(GLASS_EDGE_STROKE))
                                .shadow(glass_shadow.clone())
                                .text_color(move || t.color(ON_SURFACE))
                                .on_layout(move |b: &Bounds<Points>| {
                                    let w = b.size.width.0;
                                    let h = b.size.height.0;
                                    if w > 120.0 && h > 100.0 {
                                        card_size.replace((w, h));
                                    }
                                })
                                .bind_translate_x(&tx)
                                .bind_translate_y(&ty)
                                .bind_transform(TransformKind::ScaleX, &sx)
                                .bind_transform(TransformKind::ScaleY, &sy)
                                .bind_opacity(&card_alpha)
                                .child(dynamic(move || {
                                    title.get().filter(|s| !s.is_empty()).map(|t_str| {
                                        view().w_full().pb(px(12.0)).items_center().child(
                                            text(t_str)
                                                .text_size(move || t.length(TEXT_TITLE4))
                                                .line_height(move || {
                                                    line_height(t.length(TEXT_TITLE4))
                                                })
                                                .font_weight(semibold(t))
                                                .text_color(move || t.color(ON_SURFACE))
                                                .truncate(),
                                        )
                                    })
                                }))
                                .child(props.children),
                        ),
                )
        },
    )
}
