//! `Snackbar` and `Toaster`: Miuix floating rounded notifications aligned 1:1
//! with `compose-miuix-ui/miuix` `Snackbar.kt` & `SnackbarHost.kt`:
//! - Full right main-content-pane width minus `24px` (`12px` left/right safe margins)
//!   anchored strictly inside [`crate::Scaffold`]'s main content pane (never overlapping
//!   the left sidebar) and automatically clearing `NavigationBar` / `GlassNavigationBar`.
//! - Guaranteed bottom spring entrance (`MutableTransitionState(false) -> true`,
//!   `spring(1.0, 400.0)`, `translateY: +12px -> 0`) on the 1st toast AND every stacked
//!   toast, plus smooth stack glide (`animate_layout`) and spring exit before removal.

use std::time::Duration;

use nsh_base::{button as base_button, toast as base_toast};
use nsh_core::{
    element::{LayoutTransition, animated_value},
    prelude::*,
};

use crate::{
    components::scaffold::ScaffoldContentContext,
    foundation::{
        icon::{IconName, icon_view, provide_text_color},
        motion::{MotionTokens, Presence, compose_spring},
        press::PressController,
        size::hit_slop_edges,
        typography::{line_height, medium, miuix_font_family, semibold},
    },
    theme::{
        seeds::SPACING,
        semantic::{
            ERROR, ON_ERROR, ON_PRIMARY, ON_SECONDARY_VARIANT, ON_SUCCESS,
            ON_SURFACE_CONTAINER_VARIANT, OUTLINE, PRIMARY, RADIUS_FULL, RADIUS_LG,
            SECONDARY_VARIANT, SUCCESS, TEXT_BODY2,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// Default snackbar inverse container fill (`on-secondary-variant`, exact `Snackbar.kt:516`).
    SNACKBAR_BACKGROUND: Color = "snackbar-background" => |t| t.color(ON_SECONDARY_VARIANT),
    /// Default snackbar foreground (`secondary-variant`, exact `Snackbar.kt:517`).
    SNACKBAR_FOREGROUND: Color = "snackbar-foreground" => |t| t.color(SECONDARY_VARIANT),
    /// Default snackbar border (`outline`).
    SNACKBAR_BORDER: Color = "snackbar-border" => |t| t.color(OUTLINE),
    /// Success snackbar fill (`success`).
    SNACKBAR_SUCCESS: Color = "snackbar-success" => |t| t.color(SUCCESS),
    /// Success snackbar foreground (`on-success`).
    SNACKBAR_SUCCESS_FOREGROUND: Color = "snackbar-success-foreground" => |t| t.color(ON_SUCCESS),
    /// Error snackbar fill (`error`).
    SNACKBAR_ERROR: Color = "snackbar-error" => |t| t.color(ERROR),
    /// Error snackbar foreground (`on-error`).
    SNACKBAR_ERROR_FOREGROUND: Color = "snackbar-error-foreground" => |t| t.color(ON_ERROR),
    /// Action button accent color (`primary`).
    SNACKBAR_ACTION_FOREGROUND: Color = "snackbar-action-foreground" => |t| t.color(PRIMARY),
    /// Snackbar corner radius (`16px`, exact `Snackbar.kt:501`).
    SNACKBAR_RADIUS: Length = "snackbar-radius" => |t| t.length(RADIUS_LG),
    /// Snackbar horizontal padding (`12px`, exact `Snackbar.kt:504` `InsideMargin`).
    SNACKBAR_PADDING_X: Length = "snackbar-padding-x" => |t| t.length(SPACING) * 3.0,
    /// Snackbar vertical padding (`12px`, exact `Snackbar.kt:504` `InsideMargin`).
    SNACKBAR_PADDING_Y: Length = "snackbar-padding-y" => |t| t.length(SPACING) * 3.0,
    /// Default auto-dismiss duration in milliseconds (`4000ms`, exact `SnackbarDuration.Short`).
    SNACKBAR_DURATION: Number = "snackbar-duration" => |t| t.value(4000.0),
}

/// Semantic tone of [`Snackbar`] / [`Toaster`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SnackbarVariant {
    /// Inverse high-contrast Miuix snackbar (`on-secondary-variant`).
    #[default]
    Default,
    /// Positive confirmation snackbar (`success`).
    Success,
    /// Error / failure snackbar (`error`).
    Error,
}

nsh_core::static_reactive!(SnackbarVariant: SnackbarVariant);

/// Screen edge where [`Snackbar`] / [`Toaster`] floats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SnackbarPosition {
    /// Floating near the bottom edge (default).
    #[default]
    Bottom,
    /// Floating near the top edge.
    Top,
}

nsh_core::static_reactive!(SnackbarPosition: SnackbarPosition);

fn snackbar_shadow() -> Vec<BoxShadow> {
    // Exact `Snackbar.kt:413-416`: `Shadow(radius = 10.dp, color = Color.Black, alpha = 0.1f)`.
    vec![BoxShadow {
        offset_x: px(0.0),
        offset_y: px(0.0),
        blur: px(10.0),
        spread: px(0.0),
        color: rgba(0x0000001a).into(),
        inset: false,
    }]
}

/// Exact `Snackbar.kt:439-452`: primary filled capsule (`minH = 26px`, `px = 12px`, `radius = 50`, `15sp`).
fn snackbar_action_pill(
    t: crate::theme::Theme,
    label: SharedString,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let press_ctrl = PressController::indication();
    press_ctrl.bind(
        base_button()
            // Asymmetric 44pt height touch slop: right edge capped at 3.5pt (< half of 8pt gap to dismiss button).
            .hit_slop(move || hit_slop_edges(t, px(9.0), px(3.5), px(9.0), px(8.0)))
            .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
            .on_mouse_enter(move |_: &MouseEvent| press_ctrl.hover_enter(true))
            .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
            .on_press_down(move |_: &_| press_ctrl.down(true))
            .on_press_up(move |_: &_| press_ctrl.up())
            .on_press(move |_: &_| on_press())
            .relative()
            .flex_shrink_0()
            .min_h(px(26.0))
            .px(px(12.0))
            .py(px(0.0))
            .rounded(move || t.length(RADIUS_FULL))
            .overflow_hidden()
            .items_center()
            .justify_center()
            .bg(move || t.color(PRIMARY))
            .child(press_ctrl.indication_overlay_on_accent())
            .child(
                text(label)
                    .text_size(px(15.0))
                    .line_height(px(20.0))
                    .font_weight(semibold(t))
                    .text_color(move || t.color(ON_PRIMARY)),
            ),
    )
}

/// Exact `Snackbar.kt:457-463`: `Close1` `20dp` icon button.
fn snackbar_dismiss_icon(
    t: crate::theme::Theme,
    variant: SnackbarVariant,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let icon_color = move || match variant {
        SnackbarVariant::Default => t.color(ON_SURFACE_CONTAINER_VARIANT),
        SnackbarVariant::Success | SnackbarVariant::Error => t.color(ON_PRIMARY).opacity(0.85),
    };
    base_button()
        .accessibility_label(Some(SharedString::from("Dismiss")))
        // Asymmetric 44x44 touch area: left edge capped at 3.5pt (< half of 8pt gap to action pill), right expands 16.5pt outward.
        .hit_slop(move || hit_slop_edges(t, px(10.0), px(16.5), px(10.0), px(3.5)))
        .on_press(move |_: &_| on_press())
        .flex_shrink_0()
        .w(px(24.0))
        .h(px(24.0))
        .rounded(move || t.length(RADIUS_FULL))
        .items_center()
        .justify_center()
        .text_color(icon_color)
        .child(icon_view(t, || IconName::Close1, || px(20.0)))
}

/// The props of [`Snackbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SnackbarProps {
    /// Controls whether the snackbar is visible.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Primary notification message.
    pub message: Prop<SharedString>,
    /// Semantic variant (`"default"`, `"success"`, or `"error"`).
    #[prop(default)]
    pub variant: Prop<SnackbarVariant>,
    /// Floating placement (`"bottom"` or `"top"`).
    #[prop(default)]
    pub position: Prop<SnackbarPosition>,
    /// Optional trailing primary-pill action button label (e.g. `"Undo"`).
    pub action_label: Prop<Option<SharedString>>,
    /// Shows a clean trailing `×` close icon button (`false` by default).
    #[prop(default)]
    pub dismissible: Prop<bool>,
    /// Auto-dismiss duration in milliseconds (`0` disables auto-dismiss / Indefinite; defaults to `4000`).
    pub duration_ms: Prop<Option<u32>>,
}

/// Events emitted by [`Snackbar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SnackbarEvent {
    /// Emitted when the optional action button is pressed.
    Action,
    /// Emitted when the snackbar auto-dismisses or is closed via `×`.
    Dismiss,
}

/// Miuix wide full-content-width floating rounded notification with spring slide enter/exit.
#[component]
pub fn Snackbar(props: SnackbarProps, cx: Scope<SnackbarEvent>) -> impl IntoElement {
    let t = theme();
    let content_ctx = use_context::<ScaffoldContentContext>();
    let open = props.open;
    let message = props.message;
    let variant = props.variant;
    let position = props.position;
    let action_label = props.action_label;
    let dismissible = props.dismissible;
    let duration_ms = props.duration_ms;

    effect(move || {
        if !open.get() {
            return;
        }
        let ms = duration_ms
            .get()
            .map(u64::from)
            .unwrap_or_else(|| t.number(SNACKBAR_DURATION).max(0.0) as u64);
        if ms == 0 {
            return;
        }
        let timer = set_timeout(Duration::from_millis(ms), move || {
            cx.emit(SnackbarEvent::Dismiss);
        });
        cleanup(move || timer.cancel());
    });

    let presence = Presence::with_springs(
        move || open.get(),
        MotionTokens::snackbar(),
        MotionTokens::snackbar(),
    );

    when(presence.mounted, move || {
        provide_text_color();
        let bg = move || match variant.get() {
            SnackbarVariant::Default => t.color(SNACKBAR_BACKGROUND),
            SnackbarVariant::Success => t.color(SNACKBAR_SUCCESS),
            SnackbarVariant::Error => t.color(SNACKBAR_ERROR),
        };
        let fg = move || match variant.get() {
            SnackbarVariant::Default => t.color(SNACKBAR_FOREGROUND),
            SnackbarVariant::Success => t.color(SNACKBAR_SUCCESS_FOREGROUND),
            SnackbarVariant::Error => t.color(SNACKBAR_ERROR_FOREGROUND),
        };
        let from_y = match position.get_untracked() {
            SnackbarPosition::Top => -64.0,
            SnackbarPosition::Bottom => 64.0,
        };
        let slide_y = presence.progress.interpolate(&[0.0, 1.0], &[from_y, 0.0]);
        let fade_alpha = animated_value(1.0);
        let closing_memo = computed(move || presence.closing.get());
        effect(move || {
            let is_closing = closing_memo.get();
            untracked(|| {
                if reduce_motion() {
                    fade_alpha.set(if is_closing { 0.0 } else { 1.0 });
                } else if is_closing {
                    let _ = fade_alpha.spring(0.0, MotionTokens::snackbar());
                } else {
                    fade_alpha.set(1.0);
                }
            });
        });
        let pane_left = move || content_ctx.map_or(0.0, |c| c.left.get());
        let pane_w = move || {
            content_ctx.map_or_else(|| window().width.0.max(240.0), |c| c.width.get().max(240.0))
        };
        let bottom_pad = move || {
            12.0 + content_ctx.map_or_else(|| safe_area().bottom.0, |c| c.bottom_clearance.get())
        };
        let swipe_x = animated_value(0.0);
        let toast_w = stored(360.0_f32);

        let pill = view()
            .w_full()
            .on_layout(move |b: &Bounds<Points>| {
                if b.size.width.0 > 1.0 {
                    toast_w.replace(b.size.width.0);
                }
            })
            .claim_touches(
                TouchClaim::on_move()
                    .capture()
                    .ask(move |req: &ClaimRequest| {
                        let dx = req.event.gesture.delta.x.0.abs();
                        let dy = req.event.gesture.delta.y.0.abs();
                        if dx >= 8.0 && dx > dy {
                            req.claim();
                        }
                    }),
            )
            .keep_touches(true)
            .on_responder_move(move |ev: &ResponderEvent| {
                swipe_x.set(ev.gesture.delta.x.0);
            })
            .on_responder_release(move |ev: &ResponderEvent| {
                let dx = ev.gesture.delta.x.0;
                let thresh = (toast_w.get() * 0.35).min(120.0);
                if dx.abs() >= thresh {
                    let target = dx.signum() * toast_w.get().max(240.0);
                    if reduce_motion() {
                        swipe_x.set(target);
                    } else {
                        let _ = swipe_x.spring(target, MotionTokens::snackbar());
                    }
                    cx.emit(SnackbarEvent::Dismiss);
                } else if reduce_motion() {
                    swipe_x.set(0.0);
                } else {
                    let _ = swipe_x.spring(0.0, MotionTokens::snackbar());
                }
            })
            .on_responder_terminate(move |_: &ResponderEvent| {
                if reduce_motion() {
                    swipe_x.set(0.0);
                } else {
                    let _ = swipe_x.spring(0.0, MotionTokens::snackbar());
                }
            })
            .bind_translate_x(&swipe_x)
            .child(
                base_toast()
                    .test_id("snackbar-toast")
                    .on_dismiss_request(move || cx.emit(SnackbarEvent::Dismiss))
                    .w_full()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .min_h(px(48.0))
                    .px(move || t.length(SNACKBAR_PADDING_X))
                    .py(move || t.length(SNACKBAR_PADDING_Y))
                    .rounded(move || t.length(SNACKBAR_RADIUS))
                    .bg(bg)
                    .text_color(fg)
                    .shadow(snackbar_shadow())
                    .bind_opacity(&fade_alpha)
                    .bind_translate_y(&slide_y)
                    .pointer_events(move || {
                        if presence.closing.get() {
                            PointerEvents::None
                        } else {
                            PointerEvents::Auto
                        }
                    })
                    .child(
                        text(message)
                            .flex_1()
                            .min_w(px(0.0))
                            .text_size(move || t.length(TEXT_BODY2))
                            .line_height(move || line_height(t.length(TEXT_BODY2)))
                            .font_weight(medium(t))
                            .text_color(fg),
                    )
                    .child(dynamic(move || {
                        action_label.get().filter(|s| !s.is_empty()).map(|lbl| {
                            snackbar_action_pill(t, lbl, move || cx.emit(SnackbarEvent::Action))
                        })
                    }))
                    .child(dynamic(move || {
                        dismissible.get().then(|| {
                            snackbar_dismiss_icon(t, variant.get(), move || {
                                cx.emit(SnackbarEvent::Dismiss)
                            })
                        })
                    })),
            );

        overlay()
            .top(px(0.0))
            .bottom(px(0.0))
            .left(move || px(pane_left()))
            .w(move || px(pane_w()))
            .font_family(miuix_font_family())
            .pointer_events(PointerEvents::BoxNone)
            .items_center()
            .style_with(move |s| match position.get() {
                SnackbarPosition::Bottom => s.justify_end().pb(px(bottom_pad())),
                SnackbarPosition::Top => s.justify_start().pt(px(12.0 + safe_area().top.0)),
            })
            .pl(move || {
                let ls = if pane_left() <= 0.5 {
                    safe_area().left.0
                } else {
                    0.0
                };
                px(12.0 + ls)
            })
            .pr(move || px(12.0 + safe_area().right.0))
            .child(pill)
    })
}

/// One queued toast entry rendered inside [`Toaster`].
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct ToastItem {
    /// Unique identifier for keying and dismissal callbacks.
    pub id: SharedString,
    /// Notification message text.
    pub message: SharedString,
    /// Semantic variant (`"default"`, `"success"`, or `"error"`).
    #[prop(default)]
    pub variant: SnackbarVariant,
    /// Optional trailing primary-pill action button label (e.g. `"Undo"`).
    pub action_label: Option<SharedString>,
    /// Shows a clean trailing `×` close icon button (`false` by default).
    #[prop(default)]
    pub dismissible: bool,
}

/// The props of [`Toaster`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToasterProps {
    /// Queued toast items (oldest top, newest bottom).
    #[prop(default)]
    pub items: Prop<Vec<ToastItem>>,
    /// Maximum simultaneously visible stacked toasts (`0` = unlimited, matching `SnackbarHost`).
    #[prop(default = 0)]
    pub max_visible: Prop<u32>,
    /// Floating placement (`"bottom"` or `"top"`).
    #[prop(default)]
    pub position: Prop<SnackbarPosition>,
}

/// Events emitted by [`Toaster`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToasterEvent {
    /// Emitted when a toast's action button is pressed.
    #[args(id)]
    Action(SharedString),
    /// Emitted when a toast is dismissed via `×` or swipe.
    #[args(id)]
    Dismiss(SharedString),
}

#[derive(Clone, PartialEq)]
struct LiveToast {
    item: ToastItem,
    active: bool,
}

/// Multi-toast vertical stacking queue (`Toaster`) aligned 1:1 with
/// `compose-miuix-ui/miuix` `Snackbar.kt` (`SnackbarHost`):
/// - Anchored strictly inside `Scaffold`'s right main content pane (`w_full` minus `24px` margins).
/// - Every toast — **including the very first toast** — enters via `0.0 -> 1.0` `spring(1.0, 400.0)`
///   bottom slide (`+12px -> 0`).
/// - Existing stacked toasts glide upward smoothly via persistent `stack_ref.animate_layout`.
/// - Dismissed/timed-out toasts play their spring exit (`spring(1.0, 400.0)` newest /
///   `fadeOut(spring(1.0, 1500.0))` older) before unmounting while remaining toasts glide into place.
#[component]
pub fn Toaster(props: ToasterProps, cx: Scope<ToasterEvent>) -> impl IntoElement {
    let t = theme();
    let content_ctx = use_context::<ScaffoldContentContext>();
    let items = props.items;
    let max_visible = props.max_visible;
    let position = props.position;

    let stack_ref = element_ref();
    let retained = signal(Vec::<LiveToast>::new());

    let incoming_memo = computed(move || {
        let list = items.get();
        let cap = max_visible.get() as usize;
        if cap == 0 || list.len() <= cap {
            list
        } else {
            let start = list.len() - cap;
            list.into_iter().skip(start).collect::<Vec<_>>()
        }
    });
    effect(move || {
        let incoming = incoming_memo.get();
        untracked(|| {
            let current = retained.get_untracked();
            let had_existing = !current.is_empty();
            let mut next = Vec::with_capacity(current.len().max(incoming.len()));
            let mut changed = false;

            for mut entry in current {
                if let Some(updated) = incoming.iter().find(|it| it.id == entry.item.id) {
                    if !entry.active || entry.item != *updated {
                        entry.item = updated.clone();
                        entry.active = true;
                        changed = true;
                    }
                    next.push(entry);
                } else {
                    if entry.active {
                        entry.active = false;
                        changed = true;
                    }
                    next.push(entry);
                }
            }
            let mut added_any = false;
            for it in incoming {
                if !next.iter().any(|e| e.item.id == it.id) {
                    next.push(LiveToast {
                        item: it,
                        active: true,
                    });
                    added_any = true;
                    changed = true;
                }
            }
            if changed {
                if added_any && had_existing && !reduce_motion() {
                    stack_ref.animate_layout(LayoutTransition::spring(MotionTokens::snackbar()));
                }
                retained.set(next);
            }
        });
    });

    let pane_left = move || content_ctx.map_or(0.0, |c| c.left.get());
    let pane_w = move || {
        content_ctx.map_or_else(|| window().width.0.max(240.0), |c| c.width.get().max(240.0))
    };
    let bottom_pad = move || {
        4.0 + content_ctx.map_or_else(|| safe_area().bottom.0, |c| c.bottom_clearance.get())
    };

    // Keep the overlay + `stack_ref` permanently mounted with `BoxNone` so the VERY FIRST toast
    // triggers both its own `0 -> 1` spring entrance AND `stack_ref.animate_layout` cleanly!
    overlay()
        .top(px(0.0))
        .bottom(px(0.0))
        .left(move || px(pane_left()))
        .w(move || px(pane_w()))
        .font_family(miuix_font_family())
        .pointer_events(PointerEvents::BoxNone)
        .items_stretch()
        .style_with(move |s| match position.get() {
            SnackbarPosition::Bottom => s.justify_end().pb(px(bottom_pad())),
            SnackbarPosition::Top => s.justify_start().pt(px(12.0 + safe_area().top.0)),
        })
        .pl(move || {
            let ls = if pane_left() <= 0.5 {
                safe_area().left.0
            } else {
                0.0
            };
            px(12.0 + ls)
        })
        .pr(move || px(12.0 + safe_area().right.0))
        .child(
            view()
                .element_ref(&stack_ref)
                .w_full()
                .flex_col()
                .items_stretch()
                .pointer_events(PointerEvents::BoxNone)
                .child(each(
                    move || retained.get(),
                    |entry| entry.item.id.clone(),
                    move |entry_sig, _| {
                        provide_text_color();
                        let initial = entry_sig.get_untracked();
                        let row_id = initial.item.id.clone();
                        let remove_id = row_id.clone();
                        let id_action = row_id.clone();
                        let id_dismiss = row_id.clone();
                        let id_swipe = row_id.clone();
                        let id_x = row_id.clone();

                        // Pure GPU `AnimatedValue` per row + single native `stack_ref.animate_layout`
                        // (`Snackbar.kt:358-375`: `clip = false`, zero per-row `FrameDriver` / CPU re-layout).
                        let enter_spring = MotionTokens::snackbar();
                        let init_p = if reduce_motion() { 1.0_f32 } else { 0.0_f32 };
                        let progress = animated_value(init_p);
                        let fade_alpha = animated_value(init_p);
                        let swipe_x = animated_value(0.0);
                        let toast_w = stored(360.0_f32);
                        let closing = signal(false);
                        let exit_gen = stored(0_u64);

                        let start_enter = move || {
                            if reduce_motion() {
                                progress.set(1.0);
                                fade_alpha.set(1.0);
                                return;
                            }
                            let _ = progress.spring(1.0, enter_spring);
                            let _ = fade_alpha.spring(1.0, compose_spring(1.0, 1200.0));
                        };

                        // Launch entrance on the first post-mount frame so initial `0.0` state
                        // commits to the GPU tree before springing `0.0 -> 1.0`.
                        if !reduce_motion() {
                            let enter_tok = exit_gen.get();
                            spawn(async move {
                                let _ = next_frame().await;
                                if exit_gen.try_with(|v| *v) == Some(enter_tok)
                                    && !untracked(|| closing.try_get()).unwrap_or(true)
                                {
                                    start_enter();
                                }
                            });
                        }

                        let active_memo = computed(move || entry_sig.get().active);
                        let check_id = row_id.clone();
                        let first_active = stored(true);
                        effect(move || {
                            let is_active = active_memo.get();
                            if first_active.get() {
                                first_active.replace(false);
                                if is_active {
                                    return;
                                }
                            }
                            untracked(|| {
                                if is_active {
                                    exit_gen.replace(exit_gen.get().wrapping_add(1));
                                    closing.set(false);
                                    if !reduce_motion() {
                                        stack_ref
                                            .animate_layout(LayoutTransition::spring(enter_spring));
                                    }
                                    start_enter();
                                } else if !closing.get_untracked() {
                                    let token = exit_gen.get().wrapping_add(1);
                                    exit_gen.replace(token);
                                    let remove_id_cb = remove_id.clone();
                                    let finish = move || {
                                        if exit_gen.try_with(|v| *v) == Some(token)
                                            && untracked(|| closing.try_get()).unwrap_or(false)
                                        {
                                            retained.update(|list| {
                                                list.retain(|e| e.item.id != remove_id_cb);
                                            });
                                        }
                                    };
                                    if reduce_motion() {
                                        closing.set(true);
                                        finish();
                                        return;
                                    }
                                    closing.set(true);
                                    // Single native layout spring collapses the row slot smoothly to 0px.
                                    stack_ref
                                        .animate_layout(LayoutTransition::spring(enter_spring));
                                    let is_newest = retained
                                        .get_untracked()
                                        .last()
                                        .is_some_and(|e| e.item.id == check_id);
                                    let end = if is_newest {
                                        let end = progress.spring(0.0, enter_spring);
                                        let _ = fade_alpha.spring(0.0, enter_spring);
                                        end
                                    } else {
                                        fade_alpha.spring(0.0, compose_spring(1.0, 1500.0))
                                    };
                                    let finish_spawn = finish.clone();
                                    spawn(async move {
                                        if end.await {
                                            finish_spawn();
                                        }
                                    });
                                    set_timeout(Duration::from_millis(480), finish);
                                }
                            });
                        });

                        let from_y = match position.get_untracked() {
                            SnackbarPosition::Top => -24.0,
                            SnackbarPosition::Bottom => 24.0,
                        };
                        let slide_y = progress.interpolate(&[0.0, 1.0], &[from_y, 0.0]);

                        let item_memo = computed(move || entry_sig.get().item);
                        let bg = move || match item_memo.get().variant {
                            SnackbarVariant::Default => t.color(SNACKBAR_BACKGROUND),
                            SnackbarVariant::Success => t.color(SNACKBAR_SUCCESS),
                            SnackbarVariant::Error => t.color(SNACKBAR_ERROR),
                        };
                        let fg = move || match item_memo.get().variant {
                            SnackbarVariant::Default => t.color(SNACKBAR_FOREGROUND),
                            SnackbarVariant::Success => t.color(SNACKBAR_SUCCESS_FOREGROUND),
                            SnackbarVariant::Error => t.color(SNACKBAR_ERROR_FOREGROUND),
                        };

                        // Unclipped outer slot (`Snackbar.kt:362`: `clip = false` preserves shadow & slide):
                        // collapses to `h(0) pb(0)` once when `closing` so `stack_ref.animate_layout`
                        // smoothly glides surviving toasts together without per-frame Signal re-layouts.
                        view()
                            .w_full()
                            .flex_col()
                            .style_when(move || !closing.get(), |s| s.pb(px(8.0)))
                            .style_when(move || closing.get(), |s| s.h(px(0.0)).pb(px(0.0)))
                            .pointer_events(move || {
                                if closing.get() {
                                    PointerEvents::None
                                } else {
                                    PointerEvents::Auto
                                }
                            })
                            .child(
                                view()
                                    .w_full()
                                    .on_layout(move |b: &Bounds<Points>| {
                                        if b.size.width.0 > 1.0 {
                                            toast_w.replace(b.size.width.0);
                                        }
                                    })
                                    .claim_touches(TouchClaim::on_move().capture().ask(
                                        move |req: &ClaimRequest| {
                                            let dx = req.event.gesture.delta.x.0.abs();
                                            let dy = req.event.gesture.delta.y.0.abs();
                                            if dx >= 8.0 && dx > dy {
                                                req.claim();
                                            }
                                        },
                                    ))
                                    .keep_touches(true)
                                    .on_responder_move(move |ev: &ResponderEvent| {
                                        swipe_x.set(ev.gesture.delta.x.0);
                                    })
                                    .on_responder_release(move |ev: &ResponderEvent| {
                                        let dx = ev.gesture.delta.x.0;
                                        let thresh = (toast_w.get() * 0.35).min(120.0);
                                        if dx.abs() >= thresh {
                                            cx.emit(ToasterEvent::Dismiss(id_swipe.clone()));
                                        } else if reduce_motion() {
                                            swipe_x.set(0.0);
                                        } else {
                                            let _ = swipe_x.spring(0.0, MotionTokens::snackbar());
                                        }
                                    })
                                    .on_responder_terminate(move |_: &ResponderEvent| {
                                        if reduce_motion() {
                                            swipe_x.set(0.0);
                                        } else {
                                            let _ = swipe_x.spring(0.0, MotionTokens::snackbar());
                                        }
                                    })
                                    .bind_translate_x(&swipe_x)
                                    .child(
                                        base_toast()
                                            .test_id("snackbar-toast")
                                            .on_dismiss_request(move || {
                                                cx.emit(ToasterEvent::Dismiss(id_dismiss.clone()))
                                            })
                                            .w_full()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(8.0))
                                            .min_h(px(48.0))
                                            .px(move || t.length(SNACKBAR_PADDING_X))
                                            .py(move || t.length(SNACKBAR_PADDING_Y))
                                            .rounded(move || t.length(SNACKBAR_RADIUS))
                                            .bg(bg)
                                            .text_color(fg)
                                            .shadow(snackbar_shadow())
                                            .pointer_events(move || {
                                                if closing.get() {
                                                    PointerEvents::None
                                                } else {
                                                    PointerEvents::Auto
                                                }
                                            })
                                            .bind_opacity(&fade_alpha)
                                            .bind_translate_y(&slide_y)
                                            .child(
                                                text(move || item_memo.get().message)
                                                    .flex_1()
                                                    .min_w(px(0.0))
                                                    .text_size(move || t.length(TEXT_BODY2))
                                                    .line_height(move || {
                                                        line_height(t.length(TEXT_BODY2))
                                                    })
                                                    .font_weight(medium(t))
                                                    .text_color(fg),
                                            )
                                            .child(dynamic(move || {
                                                let act_id = id_action.clone();
                                                item_memo
                                                    .get()
                                                    .action_label
                                                    .filter(|s| !s.is_empty())
                                                    .map(|lbl| {
                                                        snackbar_action_pill(t, lbl, move || {
                                                            cx.emit(ToasterEvent::Action(
                                                                act_id.clone(),
                                                            ))
                                                        })
                                                    })
                                            }))
                                            .child(dynamic(move || {
                                                let item = item_memo.get();
                                                let x_id = id_x.clone();
                                                item.dismissible.then(|| {
                                                    snackbar_dismiss_icon(
                                                        t,
                                                        item.variant,
                                                        move || {
                                                            cx.emit(ToasterEvent::Dismiss(
                                                                x_id.clone(),
                                                            ))
                                                        },
                                                    )
                                                })
                                            })),
                                    ),
                            )
                    },
                )),
        )
}
