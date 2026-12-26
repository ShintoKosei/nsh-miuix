//! `TextField`: Miuix soft-filled text input (`secondary-container` fill,
//! `16px` corner radius, `2px` `primary` focus border, single persistent
//! inside-box floating label animated via `AnimatedValue` `translateY` + `scale`
//! with `origin_left`, `Presence`-managed circular clear button, and optional
//! `maxLength` rejection), aligned 1:1 with `compose-miuix-ui/miuix` `TextField.kt`.

use nsh_base::button as base_button;
use nsh_core::{
    element::{LayoutTransition, animated_value, input as host_input},
    prelude::*,
};

use crate::{
    foundation::{
        icon::{IconName, icon_view},
        motion::{EASE_STANDARD, MotionTokens, Presence},
        press::PressController,
        size::{Size, control_height_token},
        typography::{font_size_token, line_height, medium, miuix_input_font_family},
    },
    theme::{
        TRANSPARENT,
        seeds::SPACING,
        semantic::{
            BORDER_WIDTH, DISABLED_ON_SURFACE, ERROR, ON_PRIMARY, ON_SECONDARY_CONTAINER,
            ON_SURFACE, ON_SURFACE_VARIANT_ACTIONS, OPACITY_DISABLED, PRIMARY, RADIUS_FULL,
            RADIUS_LG, SECONDARY_CONTAINER, TEXT_FOOTNOTE1, TEXT_FOOTNOTE2,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// TextField background fill (`secondary-container`, exact `TextFieldDefaults`).
    TEXT_FIELD_BACKGROUND: Color = "text-field-background" => |t| t.color(SECONDARY_CONTAINER),
    /// TextField text color (`on-surface`).
    TEXT_FIELD_FOREGROUND: Color = "text-field-foreground" => |t| t.color(ON_SURFACE),
    /// TextField placeholder and resting label color (`on-secondary-container`, exact `TextFieldDefaults`).
    TEXT_FIELD_PLACEHOLDER: Color = "text-field-placeholder" => |t| t.color(ON_SECONDARY_CONTAINER),
    /// TextField resting border (`transparent`, Miuix borderless soft fill).
    TEXT_FIELD_BORDER: Color = "text-field-border" => |_t| TRANSPARENT,
    /// TextField focused border (`primary`, `2px` width).
    TEXT_FIELD_BORDER_FOCUS: Color = "text-field-border-focus" => |t| t.color(PRIMARY),
    /// TextField error border (`error`).
    TEXT_FIELD_BORDER_ERROR: Color = "text-field-border-error" => |t| t.color(ERROR),
    /// TextField corner radius (`16px`, exact `TextFieldDefaults.CornerRadius`).
    TEXT_FIELD_RADIUS: Length = "text-field-radius" => |t| t.length(RADIUS_LG),
    /// TextField horizontal padding (`16px`, exact `TextFieldDefaults.InsideMargin`).
    TEXT_FIELD_PADDING_X: Length = "text-field-padding-x" => |t| t.length(SPACING) * 4.0,
    /// TextField circular clear button background (`on-surface-variant-actions` at 30% alpha).
    TEXT_FIELD_CLEAR_BG: Color = "text-field-clear-bg" => |t| t.color(ON_SURFACE_VARIANT_ACTIONS).opacity(0.30),
}

/// The props of [`TextField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextFieldProps {
    /// Controlled text value. When omitted, the field manages its own text from `defaultValue`.
    pub value: Prop<Option<SharedString>>,
    /// Initial text when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Optional floating label displayed inside the rounded input box (floats to top when focused or non-empty).
    pub label: Prop<Option<SharedString>>,
    /// When `true`, `label` behaves as a placeholder that hides once text is entered instead of floating.
    #[prop(default)]
    pub use_label_as_placeholder: Prop<bool>,
    /// Placeholder text shown while empty (used when `label` is omitted).
    pub placeholder: Prop<Option<SharedString>>,
    /// Optional leading inline text prefix (e.g. `"HEX: #"`).
    pub leading_text: Prop<Option<SharedString>>,
    /// Optional trailing inline text suffix (e.g. `"%"`).
    pub trailing_text: Prop<Option<SharedString>>,
    /// Optional character limit (rejects excess characters and shows a live `N / max` counter).
    pub max_length: Prop<Option<u32>>,
    /// Shows the circular gray clear (`×`) button when non-empty and editable (`true` by default).
    #[prop(default = true)]
    pub clearable: Prop<bool>,
    /// Optional validation error message (also tints the border with `error`).
    pub error: Prop<Option<SharedString>>,
    /// Control size (`"xs"`, `"sm"`, `"md"`, or `"lg"`).
    #[prop(default)]
    pub size: Prop<Size>,
    /// Disables editing and dims the field.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Masks typed text for password entry.
    #[prop(default)]
    pub masked: Prop<bool>,
    /// Accessible label for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`TextField`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextFieldEvent {
    /// Emitted on each text edit with the latest `value`.
    #[args(value)]
    Change(SharedString),
    /// Emitted when Return/Submit is pressed.
    #[args(value)]
    Submit(SharedString),
}

/// Miuix soft-filled text field with single-node spring-animated inside-box
/// floating label (`spring(1.0, 1500.0)`), `Presence`-managed circular clear
/// button, and optional `maxLength` enforcement.
#[component]
pub fn TextField(props: TextFieldProps, cx: Scope<TextFieldEvent>) -> impl IntoElement {
    let t = theme();
    let focused = signal(false);
    let internal_text = signal(props.default_value.get_untracked());
    let disabled = props.disabled;
    let masked = props.masked;
    let size = props.size;
    let label = props.label;
    let use_label_as_placeholder = props.use_label_as_placeholder;
    let max_length = props.max_length;
    let clearable = props.clearable;
    let leading_text = props.leading_text;
    let trailing_text = props.trailing_text;
    let is_controlled = props.value.get_untracked().is_some();

    let current_text = move || {
        if is_controlled {
            props.value.get().unwrap_or_default()
        } else {
            internal_text.get()
        }
    };
    let char_count = move || current_text().chars().count();
    let has_text = move || !current_text().is_empty();
    let has_label = move || label.get().is_some_and(|l| !l.is_empty());
    let floating = computed(move || {
        has_label() && !use_label_as_placeholder.get() && (has_text() || focused.get())
    });
    let label_shown =
        computed(move || has_label() && !(use_label_as_placeholder.get() && has_text()));
    let at_limit = move || max_length.get().is_some_and(|m| char_count() >= m as usize);
    let has_error = computed(move || props.error.get().is_some_and(|e| !e.is_empty()));
    let show_clear = computed(move || clearable.get() && has_text() && !disabled.get());
    let is_focus_border = computed(move || has_error.get() || (focused.get() && !disabled.get()));

    // Single-node continuous floating-label AnimatedValue (`TextField.kt:413`: spring(1, 1500)).
    let float_anim = animated_value(if floating.get_untracked() { 1.0 } else { 0.0 });
    let label_alpha = animated_value(if label_shown.get_untracked() {
        1.0
    } else {
        0.0
    });
    let focus_anim = animated_value(if is_focus_border.get_untracked() {
        1.0
    } else {
        0.0
    });

    let first_float = stored(true);
    effect(move || {
        let up = floating.get();
        if first_float.get() {
            first_float.replace(false);
            return;
        }
        let target = if up { 1.0 } else { 0.0 };
        untracked(|| {
            if reduce_motion() {
                float_anim.set(target);
            } else {
                let _ = float_anim.spring(target, MotionTokens::text_field());
            }
        });
    });

    let first_label_vis = stored(true);
    effect(move || {
        let vis = label_shown.get();
        if first_label_vis.get() {
            first_label_vis.replace(false);
            return;
        }
        let target = if vis { 1.0 } else { 0.0 };
        untracked(|| {
            if reduce_motion() {
                label_alpha.set(target);
            } else {
                let _ = label_alpha.timing(target, 140.0, EASE_STANDARD);
            }
        });
    });

    let first_focus = stored(true);
    effect(move || {
        let on = is_focus_border.get();
        if first_focus.get() {
            first_focus.replace(false);
            return;
        }
        let target = if on { 1.0 } else { 0.0 };
        untracked(|| {
            if reduce_motion() {
                focus_anim.set(target);
            } else {
                let _ = focus_anim.spring(target, MotionTokens::text_field());
            }
        });
    });

    // Presence-managed circular clear `×` button (`scale 0.55 <-> 1.0` + `opacity 0 <-> 1`).
    let box_ref = element_ref();
    let clear_presence = Presence::with_springs(
        move || show_clear.get(),
        MotionTokens::text_field(),
        MotionTokens::popup_exit(),
    );
    let first_clear = stored(true);
    effect(move || {
        let _ = show_clear.get();
        if first_clear.get() {
            first_clear.replace(false);
            return;
        }
        if !reduce_motion() {
            box_ref.animate_layout(LayoutTransition::spring(MotionTokens::text_field()));
        }
    });

    let height = move || {
        let base = t.length(control_height_token(size.get()));
        if has_label() && !use_label_as_placeholder.get() {
            base.max(px(54.0))
        } else {
            base.max(px(48.0))
        }
    };
    let font_size = move || t.length(font_size_token(size.get()));
    let pad_x = move || t.length(TEXT_FIELD_PADDING_X);

    let update_text = move |raw: &str| {
        let next: SharedString = match max_length.get_untracked() {
            Some(limit) => {
                let lim = limit as usize;
                if raw.chars().count() > lim {
                    raw.chars().take(lim).collect::<String>().into()
                } else {
                    raw.to_owned().into()
                }
            }
            None => raw.to_owned().into(),
        };
        if !is_controlled {
            internal_text.set(next.clone());
        }
        cx.emit(TextFieldEvent::Change(next));
    };

    let mut field = host_input()
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .pt(move || {
            if has_label() && !use_label_as_placeholder.get() {
                px(16.0)
            } else {
                px(0.0)
            }
        })
        .bg(AdaptiveColor::TRANSPARENT)
        .text_color(move || {
            if disabled.get() {
                t.color(DISABLED_ON_SURFACE)
            } else {
                t.color(TEXT_FIELD_FOREGROUND)
            }
        })
        .placeholder_color(move || {
            let c = t.color(TEXT_FIELD_PLACEHOLDER);
            if t.is_dark() { c.dark } else { c.light }
        })
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .font_family(miuix_input_font_family())
        .font_weight(FontWeight::NORMAL)
        .disabled(disabled)
        .masked(masked)
        .auto_correct(move || !masked.get())
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_change(update_text)
        .on_submit(move |v: &str| cx.emit(TextFieldEvent::Submit(v.to_owned().into())));

    if let Some(lbl) = props.accessibility_label.get_untracked() {
        field = field.label(lbl);
    } else if let Some(lbl) = label.get_untracked() {
        field = field.label(lbl);
    }
    if label.get_untracked().is_none()
        && let Some(ph) = props.placeholder.get_untracked()
    {
        field = field.placeholder(ph.to_string());
    }
    field = field.value(move || current_text().to_string());

    let clear_scale = clear_presence
        .progress
        .interpolate(&[0.0, 1.0], &[0.55, 1.0]);
    let clear_press = PressController::indication();
    let clear_btn = when(
        move || clear_presence.mounted.get(),
        move || {
            view()
                .flex_shrink_0()
                .h_full()
                .w(px(30.0))
                .items_center()
                .justify_center()
                .pointer_events(move || {
                    if clear_presence.closing.get() {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    }
                })
                .bind_opacity(&clear_presence.progress)
                .bind_scale(&clear_scale)
                .child(
                    clear_press.bind(
                        base_button()
                            .accessibility_label(Some(SharedString::from("Clear")))
                            .hit_slop(move || crate::foundation::size::hit_slop(t, px(28.0)))
                            .on_layout(move |b: &Bounds<Points>| clear_press.record_layout(b))
                            .on_press_down(move |_: &_| clear_press.down(true))
                            .on_press_up(move |_: &_| clear_press.up())
                            .on_press(move |_: &_| {
                                let empty = SharedString::default();
                                if !is_controlled {
                                    internal_text.set(empty.clone());
                                }
                                cx.emit(TextFieldEvent::Change(empty));
                            })
                            .w(px(28.0))
                            .h(px(28.0))
                            .items_center()
                            .justify_center()
                            .child(
                                view()
                                    .w(px(20.0))
                                    .h(px(20.0))
                                    .rounded(move || t.length(RADIUS_FULL))
                                    .bg(move || t.color(TEXT_FIELD_CLEAR_BG))
                                    .items_center()
                                    .justify_center()
                                    .text_color(move || t.color(ON_PRIMARY))
                                    .child(icon_view(t, || IconName::Close1, || px(11.0))),
                            ),
                    ),
                )
        },
    );

    let counter_badge = dynamic(move || {
        max_length.get().map(|lim| {
            text(move || format!("{}/{}", char_count(), lim))
                .text_size(move || t.length(TEXT_FOOTNOTE2))
                .line_height(move || line_height(t.length(TEXT_FOOTNOTE2)))
                .font_weight(medium(t))
                .text_color(move || {
                    if at_limit() {
                        t.color(TEXT_FIELD_BORDER_ERROR)
                    } else {
                        t.color(TEXT_FIELD_PLACEHOLDER)
                    }
                })
                .flex_shrink_0()
        })
    });

    // Single persistent floating label driven continuously by `float_anim` (`translateY` + `scale`).
    let label_ty = float_anim.interpolate(&[0.0, 1.0], &[0.0, -13.0]);
    let label_scale = float_anim.interpolate(&[0.0, 1.0], &[1.0, 0.72]);
    let floating_label = when(has_label, move || {
        view()
            .absolute()
            .left(pad_x)
            .right(px(48.0))
            .top(px(0.0))
            .bottom(px(0.0))
            .justify_center()
            .origin_left()
            .pointer_events(PointerEvents::None)
            .bind_translate_y(&label_ty)
            .bind_scale(&label_scale)
            .bind_opacity(&label_alpha)
            .child(
                text(move || label.get().unwrap_or_default())
                    .text_size(font_size)
                    .line_height(move || line_height(font_size()))
                    .font_weight(medium(t))
                    .text_color(move || {
                        if has_error.get() {
                            t.color(TEXT_FIELD_BORDER_ERROR)
                        } else if focused.get() && floating.get() {
                            t.color(TEXT_FIELD_BORDER_FOCUS)
                        } else {
                            t.color(TEXT_FIELD_PLACEHOLDER)
                        }
                    })
                    .truncate(),
            )
    });

    let box_radius = move || {
        let max_r = (height() * 0.34).max(px(10.0));
        t.length(TEXT_FIELD_RADIUS).min(max_r)
    };
    let focus_ring = view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .rounded(box_radius)
        .border(move || t.length(BORDER_WIDTH) * 2.0)
        .border_color(move || t.color(TEXT_FIELD_BORDER_FOCUS))
        .bind_opacity(&focus_anim);

    let box_container = view()
        .element_ref(&box_ref)
        .relative()
        .w_full()
        .h(height)
        .px(pad_x)
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .rounded(box_radius)
        .overflow_hidden()
        .border(move || t.length(BORDER_WIDTH) * 2.0)
        .border_color(move || {
            if has_error.get() {
                t.color(TEXT_FIELD_BORDER_ERROR)
            } else {
                t.color(TEXT_FIELD_BORDER)
            }
        })
        .bg(move || t.color(TEXT_FIELD_BACKGROUND))
        .opacity(move || {
            if disabled.get() {
                t.number(OPACITY_DISABLED)
            } else {
                1.0
            }
        })
        .child(when(move || !has_error.get(), move || focus_ring.clone()))
        .child(dynamic(move || {
            leading_text.get().filter(|s| !s.is_empty()).map(|pre| {
                text(pre)
                    .text_size(font_size)
                    .line_height(move || line_height(font_size()))
                    .font_weight(medium(t))
                    .text_color(move || t.color(TEXT_FIELD_PLACEHOLDER))
                    .flex_shrink_0()
            })
        }))
        .child(field)
        .child(counter_badge)
        .child(dynamic(move || {
            trailing_text.get().filter(|s| !s.is_empty()).map(|suf| {
                text(suf)
                    .text_size(font_size)
                    .line_height(move || line_height(font_size()))
                    .font_weight(medium(t))
                    .text_color(move || t.color(TEXT_FIELD_PLACEHOLDER))
                    .flex_shrink_0()
            })
        }))
        .child(clear_btn)
        .child(floating_label);

    view()
        .w_full()
        .flex_col()
        .gap(px(4.0))
        .child(box_container)
        .child(dynamic(move || {
            props.error.get().filter(|e| !e.is_empty()).map(|err| {
                text(err)
                    .pl(px(4.0))
                    .text_size(move || t.length(TEXT_FOOTNOTE1))
                    .line_height(move || line_height(t.length(TEXT_FOOTNOTE1)))
                    .text_color(move || t.color(TEXT_FIELD_BORDER_ERROR))
            })
        }))
}
