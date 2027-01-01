//! `TextFieldPreference`: single-line Miuix preference row with an inline
//! trailing `input`, aligned 1:1 with `compose-miuix-ui/miuix`
//! `miuix-preference/.../TextFieldPreference.kt`.
//!
//! Wraps `BasicComponent` text/slot conventions and native
//! `nsh_core::element::input` with right-aligned value editing, optional
//! `max_length` enforcement, `masked` password mode (disabling `auto_correct`),
//! and `onChange` / `onSubmit` events.

use nsh_core::{element::input, prelude::*};

use crate::{
    components::basic_component::{
        PREFERENCE_BACKGROUND, PREFERENCE_GAP, PREFERENCE_PADDING_X, PREFERENCE_PADDING_Y,
        preference_text_column,
    },
    foundation::{
        icon::provide_text_color,
        typography::{line_height, medium},
    },
    theme::{
        semantic::{
            DISABLED_ON_SECONDARY_VARIANT, ON_SURFACE_CONTAINER, ON_SURFACE_VARIANT_SUMMARY,
            PRIMARY, TEXT_BODY1,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// TextFieldPreference inline value foreground (`on-surface-container`).
    TEXT_FIELD_PREF_FOREGROUND: Color = "text-field-pref-foreground" => |t| t.color(ON_SURFACE_CONTAINER),
    /// TextFieldPreference disabled foreground (`disabled-on-secondary-variant`).
    TEXT_FIELD_PREF_DISABLED_FOREGROUND: Color = "text-field-pref-disabled-foreground" => |t| t.color(DISABLED_ON_SECONDARY_VARIANT),
    /// TextFieldPreference placeholder foreground (`on-surface-variant-summary`).
    TEXT_FIELD_PREF_PLACEHOLDER: Color = "text-field-pref-placeholder" => |t| t.color(ON_SURFACE_VARIANT_SUMMARY),
    /// TextFieldPreference cursor / focus accent (`primary`).
    TEXT_FIELD_PREF_CURSOR: Color = "text-field-pref-cursor" => |t| t.color(PRIMARY),
    /// TextFieldPreference inline value font size (`body1`).
    TEXT_FIELD_PREF_FONT_SIZE: Length = "text-field-pref-font-size" => |t| t.length(TEXT_BODY1),
}

/// The props of [`TextFieldPreference`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextFieldPreferenceProps {
    /// Primary row title.
    pub title: Prop<SharedString>,
    /// Optional secondary summary line below the title.
    pub summary: Prop<Option<SharedString>>,
    /// Controlled text value. Omit to manage state internally from `defaultValue`.
    pub value: Prop<Option<SharedString>>,
    /// Initial text value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Optional placeholder shown when the field is empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Disables editing and dims the row and value text.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional maximum character count (Unicode scalar values).
    pub max_length: Prop<Option<usize>>,
    /// Masks entered characters as a password field and disables `auto_correct`.
    #[prop(default)]
    pub masked: Prop<bool>,
    /// Optional leading icon or badge slot.
    pub start_action: Prop<Option<Slot>>,
    /// Optional trailing slot placed after the inline input.
    pub end_action: Prop<Option<Slot>>,
    /// Optional symmetric horizontal padding override in points.
    pub inside_margin: Prop<Option<f32>>,
}

/// Events emitted by [`TextFieldPreference`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextFieldPreferenceEvent {
    /// Emitted whenever the input text changes.
    #[args(value)]
    Change(SharedString),
    /// Emitted when the user submits the field (Enter / Done).
    #[args(value)]
    Submit(SharedString),
}

fn clamp_chars(s: &str, max_len: Option<usize>) -> String {
    match max_len {
        Some(limit) => s.chars().take(limit).collect(),
        None => s.to_owned(),
    }
}

/// Single-line Miuix preference row with an inline right-aligned text input.
#[component]
pub fn TextFieldPreference(
    props: TextFieldPreferenceProps,
    cx: Scope<TextFieldPreferenceEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let internal = signal(props.default_value.get_untracked());
    let value_prop = props.value;
    let disabled = props.disabled;
    let max_length = props.max_length;
    let masked = props.masked;

    let current = move || value_prop.get().unwrap_or_else(|| internal.get());
    let placeholder_text = move || props.placeholder.get().unwrap_or_default().to_string();
    let font_size = move || t.length(TEXT_FIELD_PREF_FONT_SIZE);

    let pad_x = move || {
        props
            .inside_margin
            .get()
            .filter(|v| *v >= 0.0)
            .map(px)
            .unwrap_or_else(|| t.length(PREFERENCE_PADDING_X))
    };

    let field_fg = move || {
        if disabled.get() {
            t.color(TEXT_FIELD_PREF_DISABLED_FOREGROUND)
        } else {
            t.color(TEXT_FIELD_PREF_FOREGROUND)
        }
    };

    let placeholder_hsla = move || {
        let c = if disabled.get() {
            t.color(TEXT_FIELD_PREF_DISABLED_FOREGROUND)
        } else {
            t.color(TEXT_FIELD_PREF_PLACEHOLDER)
        };
        c.dark
    };

    let input_el = input()
        .test_id("text-field-pref-input")
        .w_full()
        .min_w(px(0.0))
        .bg(move || t.color(PREFERENCE_BACKGROUND))
        .p(px(0.0))
        .text_right()
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .font_weight(medium(t))
        .text_color(field_fg)
        .placeholder_color(placeholder_hsla)
        .placeholder(placeholder_text)
        .value(move || current().to_string())
        .disabled(disabled)
        .masked(masked)
        .auto_correct(move || !masked.get())
        .on_change(move |v: &str| {
            let next: SharedString = clamp_chars(v, max_length.get_untracked()).into();
            if value_prop.get_untracked().is_none() {
                internal.set(next.clone());
            }
            cx.emit(TextFieldPreferenceEvent::Change(next));
        })
        .on_submit(move |v: &str| {
            let next: SharedString = clamp_chars(v, max_length.get_untracked()).into();
            cx.emit(TextFieldPreferenceEvent::Submit(next));
        });

    view()
        .flex_row()
        .items_center()
        .w_full()
        .min_h(px(56.0))
        .gap(move || t.length(PREFERENCE_GAP))
        .px(pad_x)
        .py(move || t.length(PREFERENCE_PADDING_Y))
        .bg(move || t.color(PREFERENCE_BACKGROUND))
        .child(
            view()
                .flex_shrink_0()
                .child(props.start_action.place(|s| s)),
        )
        .child(view().flex_1().min_w(px(0.0)).child(preference_text_column(
            props.title,
            props.summary,
            disabled,
        )))
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .items_end()
                .justify_center()
                .child(input_el),
        )
        .child(view().flex_shrink_0().child(props.end_action.place(|s| s)))
}
