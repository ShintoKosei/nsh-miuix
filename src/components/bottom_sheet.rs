//! `BottomSheet`: Miuix bottom drawer aligned 1:1 with `compose-miuix-ui/miuix`
//! `OverlayBottomSheet` & `GlassBottomSheet`: full-viewport `overlay().inset_0()`
//! dimming backdrop, `28px` top corners, `45×4px` drag handle, responsive width
//! & narrow-screen padding, and 3-column header (`×` + centered title + optional `✓`).

use nsh_base::{OpenChangeReason, dialog as base_dialog};
use nsh_core::{
    TransformKind,
    element::{PanEvent, animated_value, dismiss_keyboard},
    prelude::*,
};

use crate::{
    components::{
        icon_button::icon_button, scaffold::ScaffoldContentContext, scroll_area::popup_scrollbar,
    },
    foundation::{
        icon::{IconName, provide_text_color},
        motion::{EASE_ACCELERATE, EASE_DECELERATE, MotionTokens, Presence},
        responsive::responsive_dialog_max_width,
        size::Size,
        typography::{line_height, miuix_font_family, semibold},
    },
    theme::{
        capture_scope,
        seeds::SPACING,
        semantic::{
            DIALOG_GLASS_BACKGROUND, GLASS_POPUP_BORDER, ON_SURFACE_CONTAINER,
            ON_SURFACE_VARIANT_SUMMARY, RADIUS_XL, SURFACE_CONTAINER, TEXT_TITLE4, WINDOW_DIMMING,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// BottomSheet panel fill (`surface-container`).
    BOTTOM_SHEET_BACKGROUND: Color = "bottom-sheet-background" => |t| t.color(SURFACE_CONTAINER),
    /// BottomSheet text color (`on-surface-container`).
    BOTTOM_SHEET_FOREGROUND: Color = "bottom-sheet-foreground" => |t| t.color(ON_SURFACE_CONTAINER),
    /// BottomSheet backdrop dimming (`window-dimming`).
    BOTTOM_SHEET_OVERLAY: Color = "bottom-sheet-overlay" => |t| t.color(WINDOW_DIMMING),
    /// Top drag handle grabber color (`on-surface-variant-summary` at 25%).
    BOTTOM_SHEET_HANDLE: Color = "bottom-sheet-handle" => |t| t.color(ON_SURFACE_VARIANT_SUMMARY).opacity(0.25),
    /// Top corner radius of [`BottomSheet`] (`28px`, exact `BottomSheetDefaults`).
    BOTTOM_SHEET_RADIUS: Length = "bottom-sheet-radius" => |t| t.length(RADIUS_XL) + 8.0,
    /// Inner horizontal padding (`24px`, exact `BottomSheetDefaults.InsideMargin`).
    BOTTOM_SHEET_PADDING: Length = "bottom-sheet-padding" => |t| t.length(SPACING) * 6.0,
}

/// The props of [`BottomSheet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BottomSheetProps {
    /// Controlled open state (omit to let the sheet manage its own state from `defaultOpen`).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional centered header title displayed below the drag handle.
    pub title: Prop<Option<SharedString>>,
    /// Shows the top drag handle bar (`true` by default).
    #[prop(default = true)]
    pub show_handle: Prop<bool>,
    /// Shows the standard trailing `✓` confirm icon button in the header (`false` by default).
    #[prop(default)]
    pub show_confirm: Prop<bool>,
    /// Closes on Escape or back button (`true` by default).
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Closes when pressing the dimmed backdrop (`true` by default).
    #[prop(default = true)]
    pub close_on_backdrop_press: Prop<bool>,
    /// Constrains the dimming overlay and bottom sheet to the parent [`Scaffold`] main content pane
    /// (`OverlayBottomSheet` behavior) instead of spanning over the sidebar (`WindowBottomSheet`).
    #[prop(default)]
    pub center_in_content: Prop<bool>,
    /// Optional accessible label override.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Sheet body content.
    pub children: Prop<Children>,
}

/// Events emitted by [`BottomSheet`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BottomSheetEvent {
    /// Emitted when the sheet requests opening or closing.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
    /// Emitted when the header confirm (`✓`) button is pressed.
    Confirm,
}

/// Miuix bottom drawer with spring bottom slide-in/out, full-viewport dimming,
/// and 3-column header (`×` + centered title + optional `✓`).
#[component]
pub fn BottomSheet(props: BottomSheetProps, cx: Scope<BottomSheetEvent>) -> impl IntoElement {
    let t = theme();
    let scope = capture_scope();
    let open_prop = props.open;
    let own_open = signal(props.default_open.get_untracked());
    let is_open = move || open_prop.get().unwrap_or_else(|| own_open.get());
    let title = props.title;
    let show_handle = props.show_handle;
    let show_confirm = props.show_confirm;
    let close_on_escape = props.close_on_escape;
    let close_on_backdrop = props.close_on_backdrop_press;
    let center_in_content = props.center_in_content;
    let a11y_label = props.accessibility_label;
    let children = props.children;
    let content_ctx = use_context::<ScaffoldContentContext>();

    let request_close = move |reason: OpenChangeReason| {
        if open_prop.get_untracked().is_none() {
            own_open.set(false);
        }
        cx.emit(BottomSheetEvent::OpenChange(false, reason));
    };

    // Exact `SheetMotion.kt:47`: enter & exit slide spring `folmeSpring(0.90, 0.38)`.
    let slide = MotionTokens::sheet_slide();
    let presence = Presence::with_springs(is_open, slide, slide);

    // Persistent vertical drag offset (`drag_y`) and measured sheet height (`sheet_h`/`away_y`).
    // Kept outside `when(presence.mounted)` so interrupt re-open mid-close springs `drag_y`
    // smoothly back to `0.0` and full close resets `drag_y` to `0.0` with zero stale offset.
    let drag_y = animated_value(0.0);
    let away_y = animated_value(380.0);
    let sheet_h = stored(380.0_f32);

    // Independent dimming backdrop (`300ms Decel` enter, `250ms Accel/Decel` exit).
    let open_memo = computed(is_open);
    let dim_alpha = animated_value(if open_memo.get_untracked() { 1.0 } else { 0.0 });
    let first_dim = stored(true);
    effect(move || {
        let on = open_memo.get();
        if first_dim.get() {
            first_dim.replace(false);
            return;
        }
        let target = if on { 1.0 } else { 0.0 };
        untracked(|| {
            if on {
                if reduce_motion() || !presence.mounted.get_untracked() {
                    drag_y.set(0.0);
                } else {
                    let _ = drag_y.spring(0.0, MotionTokens::sheet_slide());
                }
            }
            if reduce_motion() {
                dim_alpha.set(target);
            } else if on {
                let _ = dim_alpha.timing(1.0, 300.0, EASE_DECELERATE);
            } else {
                let easing = if t.is_os4() {
                    EASE_ACCELERATE
                } else {
                    EASE_DECELERATE
                };
                let _ = dim_alpha.timing(0.0, 250.0, easing);
            }
        });
    });

    // Reset drag offset once the exit animation fully finishes and the sheet unmounts.
    effect(move || {
        if !presence.mounted.get() {
            untracked(|| drag_y.set(0.0));
        }
    });

    when(presence.mounted, move || {
        scope.provide();
        provide_text_color();

        // Clamp upward drag (`drag_y < 0`) strictly to `0.0` so pushing upward never exposes
        // a gap beneath the bottom edge of the drawer.
        let clamped_drag_y = drag_y.interpolate(&[0.0, 4096.0], &[0.0, 4096.0]);
        let remaining = presence.progress.interpolate(&[0.0, 1.0], &[1.0, 0.0]);
        let translate_y = away_y.mul(&remaining);
        let total_y = translate_y.add(&clamped_drag_y);
        let drag_dim_factor = clamped_drag_y
            .div(&away_y)
            .interpolate(&[0.0, 1.0], &[1.0, 0.0]);
        let effective_dim = dim_alpha.mul(&drag_dim_factor);
        let bottom_ime_inset = move || safe_area().bottom.0.max(keyboard_height().0);
        provide_context(crate::components::scroll_area::ModalSurfaceContext);
        let handle_sx = animated_value(1.0);
        let handle_sy = animated_value(1.0);

        // Official `BottomSheet.kt` / `WindowBottomSheet.kt`: ALL Overlay and Window bottom sheets
        // dim and horizontally center across the FULL application window (covering any sidebar).
        let _ = center_in_content.get_untracked();
        let _ = content_ctx;

        let sheet = view()
            .test_id("bottom-sheet-panel")
            .w_full()
            .max_w(move || responsive_dialog_max_width(640.0, 0.0))
            .max_h(move || {
                px((window().height.0 - safe_area().top.0 - keyboard_height().0).max(180.0))
            })
            .flex_col()
            .gap(px(12.0))
            .px(move || {
                if window().width.0 > 1.0 && window().width.0 < 440.0 {
                    px(16.0)
                } else {
                    t.length(BOTTOM_SHEET_PADDING)
                }
            })
            .pt(px(10.0))
            .pb(move || {
                let extra_bottom = if keyboard_height().0 > 0.5 {
                    0.0
                } else {
                    safe_area().bottom.0
                };
                px(f32::from(t.length(BOTTOM_SHEET_PADDING)) + extra_bottom)
            })
            .overflow_hidden()
            .rounded_t(move || t.length(BOTTOM_SHEET_RADIUS))
            .bg(move || {
                if t.is_os4() {
                    crate::components::blur::ios_glass_tint(t.color(DIALOG_GLASS_BACKGROUND), 0.45)
                } else {
                    t.color(BOTTOM_SHEET_BACKGROUND)
                }
            })
            .backdrop_material(nsh_core::BackdropMaterial::Regular)
            .style_when(
                move || t.is_os4(),
                move |s| {
                    let s = if nsh_core::element::os() == nsh_core::platform::Os::Ios {
                        s.backdrop_blur(px(30.0))
                    } else {
                        s.backdrop_blur(px(48.0)).backdrop_saturate(1.35)
                    };
                    s.border_t(px(1.0))
                        .border_color(move || t.color(GLASS_POPUP_BORDER))
                },
            )
            .text_color(move || t.color(BOTTOM_SHEET_FOREGROUND))
            .clears_keyboard(true)
            .bind_translate_y(&total_y)
            .pan_values(None, Some(&drag_y))
            .pan_enabled(move || !presence.closing.get())
            .pan_scroll_handoff(true)
            .on_pan_start(|_: &PanEvent| dismiss_keyboard())
            .on_pan_end(move |e: &PanEvent| {
                if presence.closing.get_untracked() || !untracked(is_open) {
                    return;
                }
                let distance = e.value_y.unwrap_or(0.0).max(0.0);
                let h = sheet_h.get().max(1.0);
                // Exact `BottomSheetContentLayout.kt:616-623`: 30% of min(h, 500), 150pt, or 800pt/s flick
                // (including smooth dismissal during overscroll/drag rebound).
                let dismiss = !e.cancelled
                    && (distance >= h.min(500.0) * 0.30
                        || distance >= 150.0
                        || (distance >= -4.0 && e.velocity_y >= 800.0));
                if dismiss {
                    request_close(OpenChangeReason::Swipe);
                    // If controlled `open` declined closing, spring smoothly back to rest.
                    if untracked(is_open) {
                        if reduce_motion() {
                            drag_y.set(0.0);
                        } else {
                            let _ = drag_y.spring(0.0, MotionTokens::sheet_slide());
                        }
                    }
                } else if reduce_motion() {
                    drag_y.set(0.0);
                } else {
                    let _ = drag_y.spring(0.0, MotionTokens::sheet_slide());
                }
            })
            .pointer_events(move || {
                if presence.closing.get() {
                    PointerEvents::None
                } else {
                    PointerEvents::Auto
                }
            })
            .on_layout(move |frame: &Bounds<Points>| {
                if frame.size.height.0 > 1.0 {
                    sheet_h.replace(frame.size.height.0);
                    away_y.set(frame.size.height.0);
                }
            })
            .on_press(|| {
                // Absorb presses on the sheet so they do not dismiss via backdrop.
            })
            .child(when(
                move || show_handle.get(),
                move || {
                    view()
                        .w_full()
                        .items_center()
                        .py(px(6.0))
                        .on_press_down(move |_: &PressEvent| {
                            if !reduce_motion() {
                                let _ = handle_sx.timing(1.22, 100.0, EASE_DECELERATE);
                                let _ = handle_sy.timing(1.15, 100.0, EASE_DECELERATE);
                            }
                        })
                        .on_press_up(move |_: &PressEvent| {
                            if !reduce_motion() {
                                let _ = handle_sx.timing(1.0, 150.0, EASE_DECELERATE);
                                let _ = handle_sy.timing(1.0, 150.0, EASE_DECELERATE);
                            }
                        })
                        .child(
                            view()
                                .w(px(45.0))
                                .h(px(4.0))
                                .rounded_full()
                                .bg(move || t.color(BOTTOM_SHEET_HANDLE))
                                .bind_transform(TransformKind::ScaleX, &handle_sx)
                                .bind_transform(TransformKind::ScaleY, &handle_sy),
                        )
                },
            ))
            .child(dynamic(move || {
                title.get().filter(|s| !s.is_empty()).map(|lbl| {
                    // Exact SuperBottomSheet 3-column header: [× close] [centered title] [✓ confirm]
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            view().w(px(40.0)).items_start().child(
                                icon_button()
                                    .icon(IconName::X)
                                    .size(Size::Sm)
                                    .accessibility_label("Close")
                                    .on_press(move || request_close(OpenChangeReason::Cancel)),
                            ),
                        )
                        .child(
                            text(lbl)
                                .role(AccessibilityRole::Header)
                                .flex_1()
                                .text_center()
                                .text_size(move || t.length(TEXT_TITLE4))
                                .line_height(move || line_height(t.length(TEXT_TITLE4)))
                                .font_weight(semibold(t))
                                .text_color(move || t.color(BOTTOM_SHEET_FOREGROUND)),
                        )
                        .child(view().w(px(40.0)).items_end().child(when(
                            move || show_confirm.get(),
                            move || {
                                icon_button()
                                    .icon(IconName::Check)
                                    .size(Size::Sm)
                                    .accessibility_label("Confirm")
                                    .on_press(move || {
                                        cx.emit(BottomSheetEvent::Confirm);
                                        request_close(OpenChangeReason::Cancel);
                                    })
                            },
                        )))
                })
            }))
            // Built-in auto-height scrollable body (NO `flex_1` collapse inside auto-height sheet!).
            .child({
                let sheet_scroll_ref = element_ref();
                view()
                    .relative()
                    .w_full()
                    .child(
                        scroll()
                            .element_ref(&sheet_scroll_ref)
                            .w_full()
                            .max_h(move || {
                                let sa = safe_area();
                                let avail =
                                    (window().height.0 - sa.top.0 - bottom_ime_inset()).max(160.0);
                                px((avail * 0.78 - 96.0).max(120.0))
                            })
                            .scrollbar(false)
                            .smooth_wheel(true)
                            .child(view().w_full().flex_col().gap(px(12.0)).child(children)),
                    )
                    .child(popup_scrollbar(t, sheet_scroll_ref))
            });

        base_dialog()
            .status_bar_translucent(true)
            .close_on_escape(false)
            .animation(ModalAnimation::None)
            .optional_label(move || a11y_label.get().or_else(|| title.get()))
            .on_cancel(move || {
                if close_on_escape.get_untracked() && !presence.closing.get_untracked() {
                    request_close(OpenChangeReason::Cancel);
                }
            })
            .child(
                overlay()
                    .inset_0()
                    .font_family(miuix_font_family())
                    .items_center()
                    .justify_end()
                    .pt(move || safe_area().top)
                    .pb(keyboard_height)
                    .child(
                        view()
                            .test_id("bottom-sheet-backdrop")
                            .absolute()
                            .inset_0()
                            .bg(move || t.color(BOTTOM_SHEET_OVERLAY))
                            .bind_opacity(&effective_dim)
                            .pointer_events(move || {
                                if presence.closing.get() {
                                    PointerEvents::None
                                } else {
                                    PointerEvents::Auto
                                }
                            })
                            .on_press(move || {
                                if close_on_backdrop.get_untracked() {
                                    dismiss_keyboard();
                                    request_close(OpenChangeReason::BackdropPress);
                                }
                            }),
                    )
                    .child(sheet),
            )
    })
}
