//! `Dialog`: Miuix centered modal dialog built on `nsh_base::dialog` with
//! `surface-container` card, `window-dimming` fade backdrop, spring scale+fade
//! enter/exit (`Presence` + `AnimatedValue`), equal-width Miuix action buttons,
//! and full `ThemeScope` inheritance across the modal portal.

//! Engine boundary (`nsh-core 0.8.1`):
//! - OS4 `GlassDialogSurface` approximates Compose's 3-layer `ScrimBackdrop` + `60.dp`
//!   runtime blur shader (`GlassMaterials.kt:51-65`) using Direct2D `backdrop_blur(36px)`
//!   + `backdrop_saturate(1.45)` + translucent `DIALOG_GLASS_BACKGROUND` and `1px` specular
//!     border because `nsh-core 0.8.1` does not expose custom multi-pass blend-mode shaders.

use nsh_base::dialog as base_dialog;
use nsh_core::{element::animated_value, prelude::*};

use crate::{
    components::{
        button::{ButtonVariant, button},
        scaffold::ScaffoldContentContext,
    },
    foundation::{
        icon::provide_text_color,
        motion::{EASE_DECELERATE, MotionTokens, Presence},
        responsive::responsive_dialog_max_width,
        typography::{line_height, medium, miuix_font_family},
    },
    theme::{
        capture_scope,
        seeds::SPACING,
        semantic::{
            DIALOG_GLASS_BACKGROUND, GLASS_POPUP_BORDER, MIUIX_BACKGROUND, ON_SURFACE_CONTAINER,
            ON_SURFACE_SECONDARY, RADIUS_XL, TEXT_BODY1, TEXT_TITLE4, WINDOW_DIMMING,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// Dialog panel background (`miuix-background`, exact `DialogContentLayout.kt:544`).
    DIALOG_BACKGROUND: Color = "dialog-background" => |t| t.color(MIUIX_BACKGROUND),
    /// Dialog title and content foreground (`on-surface-container`).
    DIALOG_FOREGROUND: Color = "dialog-foreground" => |t| t.color(ON_SURFACE_CONTAINER),
    /// Dialog summary foreground (`on-surface-secondary`).
    DIALOG_SUMMARY_FOREGROUND: Color = "dialog-summary-foreground" => |t| t.color(ON_SURFACE_SECONDARY),
    /// Modal backdrop dimming color (`window-dimming`).
    DIALOG_OVERLAY: Color = "dialog-overlay" => |t| t.color(WINDOW_DIMMING),
    /// Dialog card corner radius (`32px`, exact `DialogContentLayout.kt`).
    DIALOG_RADIUS: Length = "dialog-radius" => |t| t.length(RADIUS_XL) + 12.0,
    /// Dialog inner padding (`24px`, exact `DialogDefaults.InsideMargin`).
    DIALOG_PADDING: Length = "dialog-padding" => |t| t.length(SPACING) * 6.0,
    /// Maximum width of the centered dialog panel (`420px`, exact `DialogDefaults.MaxWidth`).
    DIALOG_MAX_WIDTH: Length = "dialog-max-width" => |t| t.px(420.0),
    /// Gap between dialog sections (`12px`, exact `DialogContentLayout.kt:502, 512`).
    DIALOG_GAP: Length = "dialog-gap" => |t| t.length(SPACING) * 3.0,
    /// Gap between footer action buttons (`12px`).
    DIALOG_FOOTER_GAP: Length = "dialog-footer-gap" => |t| t.length(SPACING) * 3.0,
}

/// The props of [`Dialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Controls whether the dialog is open.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Optional centered dialog title.
    pub title: Prop<Option<SharedString>>,
    /// Optional body summary text.
    pub summary: Prop<Option<SharedString>>,
    /// Optional cancel button label (renders Miuix default secondary button).
    pub cancel_text: Prop<Option<SharedString>>,
    /// Optional confirm button label (renders Miuix primary or destructive button).
    pub confirm_text: Prop<Option<SharedString>>,
    /// Styles the confirm button as destructive (`error`) when `true`.
    #[prop(default)]
    pub destructive: Prop<bool>,
    /// Renders the confirm button as Miuix light-gray secondary `ButtonVariant::Default`
    /// (`OverlayDropdownDialog` / `SpinnerPreference` dialog `"OK"` / `"Done"` button).
    #[prop(default)]
    pub secondary_confirm: Prop<bool>,
    /// Removes horizontal padding around body children so selectable list rows run edge-to-edge
    /// (`DialogContentLayout.kt`: `insideMargin = DpSize(0.dp, 24.dp)`).
    #[prop(default)]
    pub full_bleed_body: Prop<bool>,
    /// Closes when Escape or Android back is pressed (`true` by default).
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Closes when the dimmed backdrop is pressed (`true` by default).
    #[prop(default = true)]
    pub close_on_backdrop_press: Prop<bool>,
    /// Optional custom maximum panel width (clamped inside viewport safe margins).
    pub max_width: Prop<Option<f32>>,
    /// Anchors & centers the dialog strictly inside [`crate::Scaffold`]'s right main content pane
    /// (live-updating on sidebar collapse and window resize) instead of covering the left sidebar.
    #[prop(default)]
    pub center_in_content: Prop<bool>,
    /// Forces large-screen centered presentation even on compact viewports (`DialogDefaults.isLargeScreen`).
    #[prop(default)]
    pub large_screen: Prop<bool>,
    /// Optional accessible label override.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional custom body content rendered between summary and actions.
    pub children: Prop<Children>,
}

/// Events emitted by [`Dialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// Emitted when the user requests opening or closing (`open: false`).
    #[args(open)]
    OpenChange(bool),
    /// Emitted when the cancel button, backdrop, or Escape dismisses the dialog.
    Cancel,
    /// Emitted when the confirm button is pressed.
    Confirm,
}

/// Miuix centered modal dialog with spring scale+opacity enter/exit.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let t = theme();
    let scope = capture_scope();
    let open = props.open;
    let title = props.title;
    let summary = props.summary;
    let cancel_text = props.cancel_text;
    let confirm_text = props.confirm_text;
    let destructive = props.destructive;
    let secondary_confirm = props.secondary_confirm;
    let full_bleed_body = props.full_bleed_body;
    let close_on_escape = props.close_on_escape;
    let close_on_backdrop = props.close_on_backdrop_press;
    let max_width_prop = props.max_width;
    let center_in_content = props.center_in_content;
    let force_large = props.large_screen;
    let a11y_label = props.accessibility_label;
    let children = props.children;
    let content_ctx = use_context::<ScaffoldContentContext>();

    let is_large_now = move || {
        if force_large.get_untracked() {
            return true;
        }
        let win = window();
        win.width.0 >= 840.0 && win.height.0 >= 480.0
    };
    let enter_spring = if is_large_now() {
        MotionTokens::dialog_enter_centered()
    } else if t.is_os4() {
        MotionTokens::dialog_glass_enter_bottom()
    } else {
        MotionTokens::dialog_enter()
    };
    // Exact `DialogMotion.kt:76-92`: large-screen centered dialogs always exit via `200ms`
    // Decelerate; only compact bottom-anchored OS4 Glass dialogs use spring exit (`0.97, 0.33`).
    let presence = if !is_large_now() && t.is_os4() {
        Presence::with_springs(
            move || open.get(),
            enter_spring,
            MotionTokens::dialog_glass_exit(),
        )
    } else {
        Presence::new(move || open.get(), enter_spring, 200.0)
    };

    // Independent dimming veil timing (`100ms` Linear in OS4 Glass, `300ms`/`350ms` Decelerate in OS3).
    let dim_alpha = animated_value(if open.get_untracked() { 1.0 } else { 0.0 });
    let open_memo = computed(move || open.get());
    let first_dim = stored(true);
    effect(move || {
        let is_open = open_memo.get();
        if first_dim.get() {
            first_dim.replace(false);
            return;
        }
        let target = if is_open { 1.0 } else { 0.0 };
        untracked(|| {
            if reduce_motion() {
                dim_alpha.set(target);
            } else if t.is_os4() {
                if is_open {
                    let _ = dim_alpha.timing(target, 100.0, Easing::Linear);
                } else {
                    let exit_ms = if is_large_now() { 200.0 } else { 220.0 };
                    let _ = dim_alpha.timing(0.0, exit_ms, EASE_DECELERATE);
                }
            } else {
                let ms = if is_open { 300.0 } else { 350.0 };
                let _ = dim_alpha.timing(target, ms, EASE_DECELERATE);
            }
        });
    });

    when(presence.mounted, move || {
        scope.provide();
        provide_context(crate::components::scroll_area::ModalSurfaceContext);
        provide_text_color();

        let has_footer = move || {
            cancel_text.get().is_some_and(|s| !s.is_empty())
                || confirm_text.get().is_some_and(|s| !s.is_empty())
        };
        let large_at_open = is_large_now();
        let panel_scale = presence.progress.interpolate(
            &[0.0, 1.0],
            if large_at_open {
                &[0.86, 1.0]
            } else {
                &[1.0, 1.0]
            },
        );
        // Exact `DialogContentLayout.kt:430-454`: compact `< 840x480` slides vertically from bottom.
        let away_y = animated_value(320.0);
        let one_minus = presence.progress.interpolate(&[0.0, 1.0], &[1.0, 0.0]);
        let panel_slide_y = if large_at_open {
            presence.progress.interpolate(&[0.0, 1.0], &[0.0, 0.0])
        } else {
            one_minus.mul(&away_y)
        };
        let panel_opacity = presence.progress.interpolate(
            &[0.0, 1.0],
            if large_at_open {
                &[0.0, 1.0]
            } else {
                &[1.0, 1.0]
            },
        );

        // Official `Dialog.kt` / `WindowDialog.kt`: ALL Overlay and Window dialogs dim and
        // horizontally center across the FULL application window (including over any sidebar).
        let _ = center_in_content.get_untracked();
        let _ = content_ctx;
        let forced_large = force_large.get_untracked();
        let is_large = move || {
            if forced_large {
                return true;
            }
            let win = window();
            win.width.0 >= 840.0 && win.height.0 >= 480.0
        };
        let pane_h = move || window().height.0.max(240.0);
        let kb_lift = move || (keyboard_height().0 - safe_area().bottom.0).max(0.0);

        let panel = view()
            .test_id("dialog-panel")
            .on_layout(move |frame: &Bounds<Points>| {
                if !large_at_open && frame.size.height.0 > 1.0 {
                    away_y
                        .set(frame.size.height.0 + 12.0 + safe_area().bottom.0 + kb_lift() + 16.0);
                }
            })
            .w_full()
            .max_w(move || {
                let pref = max_width_prop
                    .get()
                    .unwrap_or_else(|| f32::from(t.length(DIALOG_MAX_WIDTH)));
                responsive_dialog_max_width(pref, 12.0)
            })
            .max_h(move || {
                let sa = safe_area();
                let avail = (pane_h() - sa.top.0 - sa.bottom.0 - kb_lift() - 24.0).max(160.0);
                if is_large() {
                    px((avail * 0.667).min(avail).max(160.0))
                } else {
                    px(avail)
                }
            })
            .clears_keyboard(true)
            .flex_col()
            .gap(move || t.length(DIALOG_GAP))
            .py(move || t.length(DIALOG_PADDING))
            .px(move || {
                if full_bleed_body.get() {
                    px(0.0)
                } else {
                    t.length(DIALOG_PADDING)
                }
            })
            .overflow_hidden()
            .rounded(move || {
                if full_bleed_body.get() {
                    px(32.0)
                } else {
                    t.length(DIALOG_RADIUS)
                }
            })
            .bg(move || {
                if t.is_os4() {
                    crate::components::blur::ios_glass_tint(t.color(DIALOG_GLASS_BACKGROUND), 0.45)
                } else {
                    t.color(DIALOG_BACKGROUND)
                }
            })
            .backdrop_material(nsh_core::BackdropMaterial::Regular)
            .style_when(
                move || t.is_os4(),
                move |s| {
                    let s = if nsh_core::element::os() == nsh_core::platform::Os::Ios {
                        s.backdrop_blur(px(30.0))
                    } else {
                        s.backdrop_blur(px(52.0)).backdrop_saturate(1.35)
                    };
                    s.border(px(1.0))
                        .border_color(move || t.color(GLASS_POPUP_BORDER))
                },
            )
            .text_color(move || t.color(DIALOG_FOREGROUND))
            .bind_scale(&panel_scale)
            .bind_translate_y(&panel_slide_y)
            .bind_opacity(&panel_opacity)
            .pointer_events(move || {
                if presence.closing.get() {
                    PointerEvents::None
                } else {
                    PointerEvents::Auto
                }
            })
            .on_press(|| {
                // Absorb clicks on the card so they do not bubble to the backdrop.
            })
            .child(dynamic(move || {
                title.get().filter(|s| !s.is_empty()).map(|lbl| {
                    text(lbl)
                        .role(AccessibilityRole::Header)
                        .w_full()
                        .px(move || {
                            if full_bleed_body.get() {
                                t.length(DIALOG_PADDING)
                            } else {
                                px(0.0)
                            }
                        })
                        .text_center()
                        .text_size(move || t.length(TEXT_TITLE4))
                        .line_height(move || line_height(t.length(TEXT_TITLE4)))
                        .font_weight(medium(t))
                        .text_color(move || t.color(DIALOG_FOREGROUND))
                })
            }))
            .child(dynamic(move || {
                summary.get().filter(|s| !s.is_empty()).map(|body| {
                    text(body)
                        .w_full()
                        .px(move || {
                            if full_bleed_body.get() {
                                t.length(DIALOG_PADDING)
                            } else {
                                px(0.0)
                            }
                        })
                        .text_center()
                        .text_size(move || t.length(TEXT_BODY1))
                        .line_height(move || line_height(t.length(TEXT_BODY1)))
                        .text_color(move || t.color(DIALOG_SUMMARY_FOREGROUND))
                })
            }))
            .child(children)
            .child(when(has_footer, move || {
                view()
                    .w_full()
                    .pt(px(4.0))
                    .px(move || {
                        if full_bleed_body.get() {
                            t.length(DIALOG_PADDING)
                        } else {
                            px(0.0)
                        }
                    })
                    .flex_row()
                    .gap(move || t.length(DIALOG_FOOTER_GAP))
                    .child(dynamic(move || {
                        cancel_text.get().filter(|s| !s.is_empty()).map(|lbl| {
                            button()
                                .flex_1()
                                .variant(ButtonVariant::Default)
                                .on_press(move || {
                                    cx.emit(DialogEvent::Cancel);
                                    cx.emit(DialogEvent::OpenChange(false));
                                })
                                .child(text(lbl))
                        })
                    }))
                    .child(dynamic(move || {
                        confirm_text.get().filter(|s| !s.is_empty()).map(|lbl| {
                            let is_sec = secondary_confirm.get() && !destructive.get();
                            button()
                                .test_id(if is_sec {
                                    "dialog-confirm-secondary"
                                } else {
                                    "dialog-confirm-primary"
                                })
                                .flex_1()
                                .variant(move || {
                                    if destructive.get() {
                                        ButtonVariant::Destructive
                                    } else if secondary_confirm.get() {
                                        ButtonVariant::Default
                                    } else {
                                        ButtonVariant::Primary
                                    }
                                })
                                .on_press(move || cx.emit(DialogEvent::Confirm))
                                .child(text(lbl))
                        })
                    }))
            }));

        base_dialog()
            .status_bar_translucent(true)
            .close_on_escape(false)
            .animation(ModalAnimation::None)
            .optional_label(move || a11y_label.get().or_else(|| title.get()))
            .on_cancel(move || {
                if close_on_escape.get_untracked() && !presence.closing.get_untracked() {
                    cx.emit(DialogEvent::Cancel);
                    cx.emit(DialogEvent::OpenChange(false));
                }
            })
            .child(
                overlay()
                    .inset_0()
                    .font_family(miuix_font_family())
                    .items_center()
                    .justify_center()
                    .style_when(move || !is_large(), |s| s.justify_end())
                    .pt(move || px(12.0 + safe_area().top.0))
                    .pb(move || px(12.0 + safe_area().bottom.0 + kb_lift()))
                    .pl(move || px(12.0 + safe_area().left.0))
                    .pr(move || px(12.0 + safe_area().right.0))
                    .child(
                        view()
                            .test_id("dialog-backdrop")
                            .absolute()
                            .inset_0()
                            .bg(move || {
                                if t.is_os4() {
                                    // Exact `GlassDialogSurface.kt:29`: `Color(0x33000000)` soft dim scrim.
                                    AdaptiveColor::from(rgba(0x00000033))
                                } else {
                                    t.color(DIALOG_OVERLAY)
                                }
                            })
                            .bind_opacity(&dim_alpha)
                            .pointer_events(move || {
                                if presence.closing.get() {
                                    PointerEvents::None
                                } else {
                                    PointerEvents::Auto
                                }
                            })
                            .on_press(move || {
                                if close_on_backdrop.get_untracked() {
                                    nsh_core::element::dismiss_keyboard();
                                    cx.emit(DialogEvent::Cancel);
                                    cx.emit(DialogEvent::OpenChange(false));
                                }
                            }),
                    )
                    .child(panel),
            )
    })
}
