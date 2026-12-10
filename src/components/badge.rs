//! `Badge`: Miuix pill status label or compact notification dot.

use nsh_core::prelude::*;

use crate::{
    foundation::{icon::provide_text_color, typography::bold},
    theme::{
        semantic::{
            ERROR, ON_ERROR, ON_PRIMARY, ON_SECONDARY_VARIANT, ON_TERTIARY_CONTAINER, PRIMARY,
            RADIUS_FULL, SECONDARY_VARIANT, TERTIARY_CONTAINER, TEXT_FOOTNOTE2,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// Default badge background (`tertiary-container`).
    BADGE_DEFAULT: Color = "badge-default" => |t| t.color(TERTIARY_CONTAINER),
    /// Default badge foreground (`on-tertiary-container`).
    BADGE_DEFAULT_FOREGROUND: Color = "badge-default-foreground" => |t| t.color(ON_TERTIARY_CONTAINER),
    /// Primary badge background (`primary`).
    BADGE_PRIMARY: Color = "badge-primary" => |t| t.color(PRIMARY),
    /// Primary badge foreground (`on-primary`).
    BADGE_PRIMARY_FOREGROUND: Color = "badge-primary-foreground" => |t| t.color(ON_PRIMARY),
    /// Secondary badge background (`secondary-variant`).
    BADGE_SECONDARY: Color = "badge-secondary" => |t| t.color(SECONDARY_VARIANT),
    /// Secondary badge foreground (`on-secondary-variant`).
    BADGE_SECONDARY_FOREGROUND: Color = "badge-secondary-foreground" => |t| t.color(ON_SECONDARY_VARIANT),
    /// Destructive badge background (`error`).
    BADGE_DESTRUCTIVE: Color = "badge-destructive" => |t| t.color(ERROR),
    /// Destructive badge foreground (`on-error`).
    BADGE_DESTRUCTIVE_FOREGROUND: Color = "badge-destructive-foreground" => |t| t.color(ON_ERROR),
    /// Badge font size (`11px`, Miuix `footnote2`).
    BADGE_FONT_SIZE: Length = "badge-font-size" => |t| t.length(TEXT_FOOTNOTE2),
    /// Badge horizontal padding (`4.5px`, compact pill matching `Badge.kt` `16px` height).
    BADGE_PADDING_X: Length = "badge-padding-x" => |t| t.px(4.5),
    /// Badge vertical padding (`0px`, exact `Badge.kt` `16px` compact pill).
    BADGE_PADDING_Y: Length = "badge-padding-y" => |t| t.px(0.0),
    /// Dot badge diameter (`6px`, exact `Badge.kt` red dot).
    BADGE_DOT_SIZE: Length = "badge-dot-size" => |t| t.px(6.0),
}

/// Visual tone of [`Badge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BadgeVariant {
    /// Soft tinted pill (`tertiary-container`).
    #[default]
    Default,
    /// Solid accent pill (`primary`).
    Primary,
    /// Neutral pill (`secondary-variant`).
    Secondary,
    /// Alert / unread count pill (`error`).
    Destructive,
}

nsh_core::static_reactive!(BadgeVariant: BadgeVariant);

/// The props of [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// Visual tone (`"default"`, `"primary"`, `"secondary"`, or `"destructive"`).
    #[prop(default)]
    pub variant: Prop<BadgeVariant>,
    /// Renders a compact circular dot instead of a text pill.
    #[prop(default)]
    pub dot: Prop<bool>,
    /// Optional short label text.
    pub text: Prop<Option<SharedString>>,
    /// Optional child content.
    pub children: Prop<Children>,
}

/// Miuix pill badge or notification dot.
#[component]
pub fn Badge(props: BadgeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let variant = props.variant;
    let bg = move || match variant.get() {
        BadgeVariant::Default => t.color(BADGE_DEFAULT),
        BadgeVariant::Primary => t.color(BADGE_PRIMARY),
        BadgeVariant::Secondary => t.color(BADGE_SECONDARY),
        BadgeVariant::Destructive => t.color(BADGE_DESTRUCTIVE),
    };
    let fg = move || match variant.get() {
        BadgeVariant::Default => t.color(BADGE_DEFAULT_FOREGROUND),
        BadgeVariant::Primary => t.color(BADGE_PRIMARY_FOREGROUND),
        BadgeVariant::Secondary => t.color(BADGE_SECONDARY_FOREGROUND),
        BadgeVariant::Destructive => t.color(BADGE_DESTRUCTIVE_FOREGROUND),
    };

    if props.dot.get_untracked() {
        return view()
            .w(move || t.length(BADGE_DOT_SIZE))
            .h(move || t.length(BADGE_DOT_SIZE))
            .rounded(move || t.length(RADIUS_FULL))
            .bg(bg)
            .into_element();
    }

    let font_size = move || t.length(BADGE_FONT_SIZE);
    let pill_h = move || px(16.0 * t.scale_factor());
    view()
        .flex_row()
        .items_center()
        .justify_center()
        .min_w(pill_h)
        .h(pill_h)
        .px(move || t.length(BADGE_PADDING_X))
        .py(move || t.length(BADGE_PADDING_Y))
        .rounded(move || t.length(RADIUS_FULL))
        .bg(bg)
        .text_color(fg)
        .child(dynamic(move || {
            props.text.get().map(|label| {
                text(label)
                    .text_size(font_size)
                    .line_height(pill_h)
                    .font_weight(bold(t))
                    .text_color(fg)
            })
        }))
        .children_each(props.children, move |child, _| {
            if child.is_text() {
                text("")
                    .text_size(font_size)
                    .line_height(pill_h)
                    .font_weight(bold(t))
                    .text_color(fg)
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
        .into_element()
}
