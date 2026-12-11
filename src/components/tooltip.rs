//! `Tooltip` (Plain) and `RichTooltip` (Rich floating card with title, body,
//! and optional action button), aligned 1:1 with `compose-miuix-ui/miuix`
//! `miuix-ui/.../basic/Tooltip.kt`:
//! - Desktop mouse Hover opens BOTH `PlainTooltip` (`0ms`) and `RichTooltip` (`0ms`).
//! - Leaving a `RichTooltip` trigger keeps the card open across a grace window so the
//!   pointer can travel onto the bubble and click its action (`"Got it"`); leaving both
//!   trigger and bubble closes smoothly (while also supporting click/press/Escape/outside).
//!
//! Engine boundary (`nsh-core 0.8.1`):
//! - `nsh_base::tooltip` (`PlainTooltip`) manages a single open/close transition style without
//!   separate enter/exit spring curves or mobile touch long-press gating; desktop hover (`0ms`)
//!   and keyboard focus remain native.
//! - `RichTooltip` uses `nsh_base::popover` with separate enter (`0.82, 362.5`) and exit
//!   (`1.0, 1500.0`) springs, full-card hover tracking (no dead padding rim), and persistent
//!   click-pinning matching `Tooltip.kt:320-322, 476-494`.

use std::time::Duration;

use nsh_base::{
    OpenChangeReason, PopoverEvent as BasePopoverEvent, TooltipEvent as BaseTooltipEvent,
    button as base_button, popover as base_popover, tooltip as base_tooltip,
};
use nsh_core::{
    element::{__hint_tooltip, ElNode, Spawned, is_desktop},
    prelude::*,
};

use crate::{
    components::dropdown_menu::DropdownTriggerOpenContext,
    foundation::{
        class::Classes,
        icon::provide_text_color,
        motion::{MotionTokens, popup_hidden_style, popup_motion_style},
        press::PressController,
        responsive::responsive_dialog_max_width,
        typography::{bold, line_height, medium, miuix_font_family},
    },
    theme::{
        capture_scope,
        seeds::SPACING,
        semantic::{
            ON_SECONDARY_VARIANT, ON_SURFACE_CONTAINER, ON_SURFACE_CONTAINER_VARIANT, PRIMARY,
            RADIUS_LG, RADIUS_MD, SECONDARY_VARIANT, SURFACE_CONTAINER, TEXT_BODY2, TEXT_MAIN,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// Plain tooltip inverted surface (`on-secondary-variant`, exact `TooltipDefaults.plainTooltipContainerColor`).
    TOOLTIP_BACKGROUND: Color = "tooltip-background" => |t| t.color(ON_SECONDARY_VARIANT),
    /// Plain tooltip inverted text (`secondary-variant`, exact `TooltipDefaults.plainTooltipContentColor`).
    TOOLTIP_FOREGROUND: Color = "tooltip-foreground" => |t| t.color(SECONDARY_VARIANT),
    /// Plain tooltip corner radius (`12px`, exact `TooltipDefaults.PlainTooltipCornerRadius`).
    TOOLTIP_RADIUS: Length = "tooltip-radius" => |t| t.length(RADIUS_MD),
    /// Plain tooltip horizontal padding (`12px`, exact `TooltipDefaults.PlainTooltipInsideMargin`).
    TOOLTIP_PADDING_X: Length = "tooltip-padding-x" => |t| t.length(SPACING) * 3.0,
    /// Plain tooltip vertical padding (`8px`, exact `TooltipDefaults.PlainTooltipInsideMargin`).
    TOOLTIP_PADDING_Y: Length = "tooltip-padding-y" => |t| t.length(SPACING) * 2.0,
    /// Tooltip body text size (`14px`, Miuix `body2`).
    TOOLTIP_FONT_SIZE: Length = "tooltip-font-size" => |t| t.length(TEXT_BODY2),
    /// Plain tooltip max width (`200px`, exact `TooltipDefaults.PlainTooltipMaxWidth`).
    TOOLTIP_MAX_WIDTH: Length = "tooltip-max-width" => |t| t.px(200.0),
    /// Rich tooltip max width (`320px`, exact `TooltipDefaults.RichTooltipMaxWidth`).
    RICH_TOOLTIP_MAX_WIDTH: Length = "rich-tooltip-max-width" => |t| t.px(320.0),
    /// Rich tooltip corner radius (`16px`, exact `TooltipDefaults.RichTooltipCornerRadius`).
    RICH_TOOLTIP_RADIUS: Length = "rich-tooltip-radius" => |t| t.length(RADIUS_LG),
    /// Rich tooltip surface fill (`surface-container`, exact `TooltipDefaults.richTooltipColors`).
    RICH_TOOLTIP_BACKGROUND: Color = "rich-tooltip-background" => |t| t.color(SURFACE_CONTAINER),
    /// Rich tooltip title color (`on-surface-container`).
    RICH_TOOLTIP_TITLE: Color = "rich-tooltip-title" => |t| t.color(ON_SURFACE_CONTAINER),
    /// Rich tooltip body color (`on-surface-container-variant`).
    RICH_TOOLTIP_BODY: Color = "rich-tooltip-body" => |t| t.color(ON_SURFACE_CONTAINER_VARIANT),
    /// Rich tooltip action button text color (`primary`).
    RICH_TOOLTIP_ACTION: Color = "rich-tooltip-action" => |t| t.color(PRIMARY),
    /// Gap between trigger element and tooltip bubble (`8px`, exact `SpacingBetweenTooltipAndAnchor`).
    TOOLTIP_OFFSET: Length = "tooltip-offset" => |t| t.px(8.0),
    /// Hover delay in milliseconds (`0ms`, exact `Tooltip.kt:484-485`).
    TOOLTIP_DELAY: Number = "tooltip-delay" => |t| t.value(0.0),
}

/// The props of [`Tooltip`] (`PlainTooltip`).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipProps {
    /// Preferred side of the trigger (`"bottom"` default, aligned with `Tooltip.kt`).
    #[prop(default = Placement::Bottom)]
    pub placement: Prop<Placement>,
    /// Alignment along the trigger edge (`"center"` by default).
    #[prop(default)]
    pub align: Prop<Align>,
    /// Optional hover delay in milliseconds (defaults to `tooltip-delay` = `0ms`).
    pub delay: Prop<Option<f64>>,
    /// Controlled open state (omit for hover/focus automatic control).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Disables showing the tooltip.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional trigger element wrapped by this tooltip (enables automatic mobile
    /// touch long-press opening for `1500ms` with light haptic feedback).
    pub trigger: Prop<Option<Slot>>,
    /// Tooltip text or content.
    pub children: Prop<Children>,
}

/// Events emitted by [`Tooltip`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TooltipEvent {
    /// Emitted when the tooltip opens or closes.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
    /// Emitted when shown.
    Open,
    /// Emitted when hidden after exit transition.
    Close,
}

/// Trigger-to-tooltip long-press pulse context used on touch devices (`!is_desktop()`)
/// so `PlainTooltip` (`Tooltip`) opens for `1500ms` on long-press with light haptic feedback.
#[derive(Clone, Copy)]
pub(crate) struct TooltipLongPressContext(pub Signal<u64>);

impl TooltipLongPressContext {
    pub(crate) fn provide() -> Self {
        let ctx = Self(signal(0_u64));
        provide_context(ctx);
        ctx
    }

    pub(crate) fn fire_mobile(self) {
        if !is_desktop() {
            self.0.update(|v| *v = v.wrapping_add(1));
        }
    }

    pub(crate) fn bind_component_long_press<E: ComponentBuilder>(
        self,
        el: E,
        is_disabled: impl Fn() -> bool + 'static,
    ) -> E {
        el.__listen(
            nsh_core::EventKind::LongPress,
            nsh_core::element::Listener::from(move |_: &nsh_core::EventPayload| {
                if !is_disabled() {
                    self.fire_mobile();
                }
            }),
        )
    }
}

/// Miuix compact inverse `PlainTooltip` wrapping `nsh_base::tooltip`.
#[component]
pub fn Tooltip(props: TooltipProps, cx: Scope<TooltipEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let font_size = move || t.length(TOOLTIP_FONT_SIZE);

    let placement = props.placement;
    let align = props.align;
    let trigger_menu = use_context::<DropdownTriggerOpenContext>();
    let suppressed_by_menu = move || trigger_menu.is_some_and(|c| c.open.get());

    // Mobile (`!is_desktop()`) long-press bridge with monotonic `gen_id` + cancel handle
    // so repeated long-presses or unmounts never let stale timers close a newer bubble.
    let has_trigger = props.trigger.get_untracked().is_some();
    let lp_ctx = if has_trigger {
        Some(TooltipLongPressContext::provide())
    } else {
        use_context::<TooltipLongPressContext>()
    };
    let mobile_open = signal(false);
    let mobile_gen = stored(0_u64);
    let mobile_timer = stored(None::<Spawned<()>>);
    cleanup(move || {
        let _ = mobile_gen.try_with(|g| *g = g.wrapping_add(1));
        if let Some(Some(handle)) = mobile_timer.try_with(Option::take) {
            handle.cancel();
        }
    });

    if let Some(ctx) = lp_ctx {
        let first_lp = stored(true);
        effect(move || {
            let seq = ctx.0.get();
            if first_lp.replace(false) || seq == 0 {
                return;
            }
            untracked(|| {
                if is_desktop() || props.disabled.get_untracked() || untracked(suppressed_by_menu) {
                    return;
                }
                let token = mobile_gen.get().wrapping_add(1);
                mobile_gen.replace(token);
                if let Some(prev) = mobile_timer.replace(None) {
                    prev.cancel();
                }
                crate::foundation::haptics::haptic_toggle();
                mobile_open.set(true);
                let handle = set_timeout(Duration::from_millis(1500), move || {
                    if mobile_gen.try_with(|g| *g) == Some(token) {
                        let _ = mobile_open.try_set(false);
                    }
                });
                mobile_timer.replace(Some(handle));
            });
        });
    }

    let root = base_tooltip()
        .placement(placement)
        .align(align)
        .delay(move || {
            props
                .delay
                .get()
                .unwrap_or_else(|| f64::from(t.number(TOOLTIP_DELAY)))
        })
        .offset(move || t.length(TOOLTIP_OFFSET))
        .margin(px(12.0))
        .open(move || {
            if suppressed_by_menu() {
                Some(false)
            } else if let Some(controlled) = props.open.get() {
                Some(controlled)
            } else if !is_desktop() {
                Some(mobile_open.get())
            } else {
                None
            }
        })
        .default_open(props.default_open)
        .disabled(move || props.disabled.get() || suppressed_by_menu())
        .starting_style(move |s| popup_hidden_style(s, placement.get(), align.get(), 0.90))
        .ending_style(move |s| {
            if suppressed_by_menu() {
                s.opacity(0.0_f32).duration(0.0_f32)
            } else {
                popup_hidden_style(s, placement.get(), align.get(), 0.90)
            }
        })
        .on_open_change(move |e: &BaseTooltipEvent| {
            if let BaseTooltipEvent::OpenChange(open, reason) = e {
                cx.emit(TooltipEvent::OpenChange(*open, *reason));
            }
        })
        .on_open(move || cx.emit(TooltipEvent::Open))
        .on_close(move || cx.emit(TooltipEvent::Close))
        .flex_row()
        .items_center()
        .max_w(move || {
            let pref = f32::from(t.length(TOOLTIP_MAX_WIDTH));
            responsive_dialog_max_width(pref, 12.0)
        })
        .px(move || t.length(TOOLTIP_PADDING_X))
        .py(move || t.length(TOOLTIP_PADDING_Y))
        .rounded(move || t.length(TOOLTIP_RADIUS))
        .bg(move || t.color(TOOLTIP_BACKGROUND))
        .text_color(move || t.color(TOOLTIP_FOREGROUND))
        .font_family(miuix_font_family())
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .whitespace_normal()
        .font_weight(FontWeight::NORMAL)
        // Exact `Tooltip.kt:680`: `Shadow(radius = 10.dp, color = Black, alpha = 0.1f)`, zero Y offset.
        .shadow(vec![BoxShadow {
            offset_x: px(0.0),
            offset_y: px(0.0),
            blur: px(10.0),
            spread: px(0.0),
            color: rgba(0x0000001a).into(),
            inset: false,
        }])
        .style_when(
            move || !reduce_motion() && !suppressed_by_menu(),
            move |s| {
                popup_motion_style(
                    s,
                    placement.get(),
                    align.get(),
                    MotionTokens::tooltip_enter(),
                )
            },
        );

    let bubble = root.children_each(props.children, move |child, _| {
        if child.is_text() {
            text("")
                .flex_shrink(1.0_f32)
                .min_w(px(0.0))
                .text_size(font_size)
                .line_height(move || line_height(font_size()))
                .font_weight(FontWeight::NORMAL)
                .text_color(move || t.color(TOOLTIP_FOREGROUND))
                .child(child)
                .into_element()
        } else {
            child.into_element()
        }
    });

    if has_trigger {
        let lp = lp_ctx.expect("own TooltipLongPressContext provided when trigger is set");
        view()
            .flex_shrink_0()
            .on_long_press(move |_: &PressEvent| {
                if !props.disabled.get_untracked() {
                    lp.fire_mobile();
                }
            })
            .tooltip(bubble)
            .child(props.trigger.place(|s| s))
            .into_element()
    } else {
        bubble.into_element()
    }
}

impl IntoTooltip for TooltipElement {
    fn apply_tooltip(self, node: &mut ElNode) {
        __hint_tooltip(node, self.into_element());
    }
}

/// The props of [`RichTooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RichTooltipProps {
    /// Element that opens the rich tooltip on hover or press (e.g. an `IconButton`).
    pub trigger: Prop<Option<Slot>>,
    /// Optional bold header title (`14px Bold`, `on-surface-container`).
    pub title: Prop<Option<SharedString>>,
    /// Supporting body text (`14px`, `on-surface-container-variant`).
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// Optional trailing action button label (e.g. `"Got it"`).
    pub action_label: Prop<Option<SharedString>>,
    /// Preferred side of the trigger (`"bottom"` by default).
    #[prop(default = Placement::Bottom)]
    pub placement: Prop<Placement>,
    /// Alignment along the trigger edge (`"center"` by default).
    #[prop(default)]
    pub align: Prop<Align>,
    /// Controlled open state (omit for automatic hover/press control).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional extra custom children inside the card.
    pub children: Prop<Children>,
}

/// Events emitted by [`RichTooltip`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RichTooltipEvent {
    /// Emitted when the rich tooltip opens or closes.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
    /// Emitted when the action button (e.g. `"Got it"`) is pressed.
    Action,
}

/// Miuix `RichTooltip` floating card with desktop hover-to-open, hover-into-bubble
/// persistence (for clicking `"Got it"`), delayed hover-out close, and click/Escape fallback.
#[component]
pub fn RichTooltip(props: RichTooltipProps, cx: Scope<RichTooltipEvent>) -> impl IntoElement {
    let t = theme();
    let scope = capture_scope();
    let own_open = signal(props.default_open.get_untracked());
    let is_controlled = props.open.get_untracked().is_some();
    let effective_open = move || {
        if is_controlled {
            props.open.get()
        } else {
            Some(own_open.get())
        }
    };

    let hover_trigger = stored(false);
    let hover_popup = stored(false);
    let opened_by_hover = stored(false);
    let hover_gen = stored(0_u64);

    let set_open = move |next: bool, reason: OpenChangeReason| {
        let was = effective_open().unwrap_or(false);
        if !next {
            opened_by_hover.replace(false);
        }
        if !is_controlled {
            own_open.set(next);
        }
        if was != next {
            cx.emit(RichTooltipEvent::OpenChange(next, reason));
        }
    };

    let cancel_hover_close = move || {
        hover_gen.replace(hover_gen.get().wrapping_add(1));
    };

    let schedule_hover_close = move |delay_ms: u64| {
        // Explicit click/press opens persistently (`Tooltip.kt:320-322`); only hover-opened
        // tooltips auto-close when the pointer leaves both trigger and bubble.
        if !opened_by_hover.get() {
            return;
        }
        let token = hover_gen.get().wrapping_add(1);
        hover_gen.replace(token);
        set_timeout(Duration::from_millis(delay_ms), move || {
            if hover_gen.get() != token || !opened_by_hover.get() {
                return;
            }
            if !hover_trigger.get() && !hover_popup.get() {
                set_open(false, OpenChangeReason::Hover);
            }
        });
    };

    let close = move || {
        cancel_hover_close();
        hover_trigger.replace(false);
        hover_popup.replace(false);
        opened_by_hover.replace(false);
        set_open(false, OpenChangeReason::Cancel);
    };

    let title = props.title;
    let body = props.text;
    let action_label = props.action_label;
    let title_font_size = move || t.length(TOOLTIP_FONT_SIZE);
    let font_size = move || t.length(TOOLTIP_FONT_SIZE);
    let action_font_size = move || t.length(TEXT_MAIN);

    let placement = props.placement;
    let align = props.align;
    let side = signal(placement.get_untracked());

    let popup_shadow = vec![BoxShadow {
        offset_x: px(0.0),
        offset_y: px(0.0),
        blur: px(10.0),
        spread: px(0.0),
        color: rgba(0x0000001a).into(),
        inset: false,
    }];

    base_popover()
        .open(effective_open)
        .placement(placement)
        .align(align)
        .offset(move || t.length(TOOLTIP_OFFSET))
        .margin(px(12.0))
        .close_on_escape(true)
        .close_on_press_outside(true)
        .on_open_change(move |ev: &BasePopoverEvent| {
            if let BasePopoverEvent::OpenChange(open, reason) = ev {
                if *reason == OpenChangeReason::TriggerPress {
                    return;
                }
                cancel_hover_close();
                if !*open {
                    hover_trigger.replace(false);
                    hover_popup.replace(false);
                    opened_by_hover.replace(false);
                }
                if !is_controlled {
                    own_open.set(*open);
                }
                cx.emit(RichTooltipEvent::OpenChange(*open, *reason));
            }
        })
        .on_position(move |ev: &BasePopoverEvent| {
            if let BasePopoverEvent::Position(p, ..) = ev {
                side.set(*p);
            }
        })
        .popup_starting_style(move |s| popup_hidden_style(s, side.get(), align.get(), 0.90))
        .popup_ending_style(move |s| popup_hidden_style(s, side.get(), align.get(), 0.90))
        .popup_style(move |s| {
            let spring = if effective_open().unwrap_or(false) {
                MotionTokens::tooltip_enter()
            } else {
                MotionTokens::tooltip_exit()
            };
            popup_motion_style(s, side.get(), align.get(), spring).shadow(popup_shadow.clone())
        })
        .popup_class(move || {
            let pref_max = f32::from(t.length(RICH_TOOLTIP_MAX_WIDTH));
            let max_w = responsive_dialog_max_width(pref_max, 12.0);
            // Padding sits inside the hover-tracked card below (not on outer popover) so the
            // entire visible card receives `on_mouse_enter`/`on_mouse_leave` with zero dead rim.
            let c = Classes::new()
                .push("p-0 overflow-hidden")
                .length("", "max-w", max_w)
                .length("", "rounded", t.length(RICH_TOOLTIP_RADIUS))
                .color("", "bg", t.color(RICH_TOOLTIP_BACKGROUND))
                .color("", "text", t.color(RICH_TOOLTIP_TITLE));
            Some(c.build())
        })
        .trigger(
            view()
                .on_mouse_enter(move |_: &MouseEvent| {
                    hover_trigger.replace(true);
                    cancel_hover_close();
                    if !effective_open().unwrap_or(false) {
                        opened_by_hover.replace(true);
                        set_open(true, OpenChangeReason::Hover);
                    }
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    hover_trigger.replace(false);
                    // Grace window allows cursor to cross gap into bubble and click `Got it`.
                    schedule_hover_close(320);
                })
                .child(props.trigger.place(move |s| {
                    s.on_press(move || {
                        cancel_hover_close();
                        if effective_open().unwrap_or(false) && opened_by_hover.get() {
                            // Hover-then-click upgrades to persistent open instead of closing.
                            opened_by_hover.replace(false);
                        } else {
                            let next = !effective_open().unwrap_or(false);
                            opened_by_hover.replace(false);
                            set_open(next, OpenChangeReason::TriggerPress);
                        }
                    })
                })),
        )
        .child({
            scope.provide();
            provide_text_color();
            view()
                .w_full()
                .p(px(16.0))
                .flex_col()
                .gap(px(8.0))
                .font_family(miuix_font_family())
                .on_mouse_enter(move |_: &MouseEvent| {
                    hover_popup.replace(true);
                    cancel_hover_close();
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    hover_popup.replace(false);
                    schedule_hover_close(220);
                })
                .child(dynamic(move || {
                    title.get().filter(|s| !s.is_empty()).map(|lbl| {
                        text(lbl)
                            .text_size(title_font_size)
                            .line_height(move || line_height(title_font_size()))
                            .font_weight(bold(t))
                            .text_color(move || t.color(RICH_TOOLTIP_TITLE))
                    })
                }))
                .child(when(
                    move || !body.get().is_empty(),
                    move || {
                        text(move || body.get())
                            .text_size(font_size)
                            .line_height(move || line_height(font_size()))
                            .whitespace_normal()
                            .text_color(move || t.color(RICH_TOOLTIP_BODY))
                    },
                ))
                .child(props.children)
                .child(dynamic(move || {
                    action_label.get().filter(|s| !s.is_empty()).map(|lbl| {
                        let act_press = PressController::indication();
                        view().w_full().flex_row().justify_end().child(
                            act_press.bind(
                                base_button()
                                    .accessibility_label(Some(lbl.clone()))
                                    .on_layout(move |b: &Bounds<Points>| act_press.record_layout(b))
                                    .on_press_down(move |_: &_| act_press.down(true))
                                    .on_press_up(move |_: &_| act_press.up())
                                    .on_press(move |_: &_| {
                                        cx.emit(RichTooltipEvent::Action);
                                        close();
                                    })
                                    .px(px(12.0))
                                    .py(px(6.0))
                                    .rounded(px(8.0))
                                    .child(
                                        text(lbl)
                                            .text_size(action_font_size)
                                            .line_height(move || line_height(action_font_size()))
                                            .font_weight(medium(t))
                                            .text_color(move || t.color(RICH_TOOLTIP_ACTION)),
                                    ),
                            ),
                        )
                    })
                }))
        })
}
