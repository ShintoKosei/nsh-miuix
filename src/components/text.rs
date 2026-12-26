//! `MiuixText`: Typography component providing all 14 Miuix text-style presets
//! (`main`, `paragraph`, `body1`, `body2`, `button`, `footnote1`, `footnote2`,
//! `headline1`, `headline2`, `subtitle`, `title1`..`title4`), aligned with
//! `compose-miuix-ui/miuix` `Text.kt`.

use nsh_core::{Color, prelude::*};

use crate::{
    foundation::typography::{bold, line_height, medium, miuix_font_family, semibold},
    theme::{
        Theme, Token, kind,
        semantic::{
            ON_SURFACE, ON_SURFACE_SECONDARY, ON_SURFACE_VARIANT_SUMMARY, TEXT_BODY1, TEXT_BODY2,
            TEXT_FOOTNOTE1, TEXT_FOOTNOTE2, TEXT_MAIN, TEXT_TITLE1, TEXT_TITLE2, TEXT_TITLE3,
            TEXT_TITLE4,
        },
        theme,
    },
};

/// Miuix typography preset (1:1 with `compose-miuix-ui/miuix` `MiuixTextType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MiuixTextType {
    /// Standard Miuix main text (`17px`).
    #[default]
    Main,
    /// Paragraph body copy (`16px`, generous line height).
    Paragraph,
    /// Body 1 (`16px`).
    Body1,
    /// Body 2 (`14px`).
    Body2,
    /// Button label (`17px`).
    Button,
    /// Footnote 1 (`13px`).
    Footnote1,
    /// Footnote 2 (`11px`).
    Footnote2,
    /// Headline 1 (`17px`).
    Headline1,
    /// Headline 2 (`16px`).
    Headline2,
    /// Subtitle (`14px`, bold).
    Subtitle,
    /// Title 1 (`32px`, large collapsing title).
    Title1,
    /// Title 2 (`24px`).
    Title2,
    /// Title 3 (`20px`, pinned top bar title).
    Title3,
    /// Title 4 (`18px`).
    Title4,
}

nsh_core::static_reactive!(MiuixTextType: MiuixTextType);

/// Semantic text color tone for [`MiuixText`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MiuixTextTone {
    /// Primary foreground (`on-surface`).
    #[default]
    Primary,
    /// Secondary foreground (`on-surface-secondary`).
    Secondary,
    /// Muted / summary foreground (`on-surface-variant-summary`).
    Muted,
}

nsh_core::static_reactive!(MiuixTextTone: MiuixTextTone);

/// Font weight preset for [`MiuixText`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum MiuixTextWeight {
    /// Regular (`400`).
    Normal,
    /// Medium (`500`).
    Medium,
    /// Semibold (`600`).
    Semibold,
    /// Bold (`700`).
    Bold,
}

nsh_core::static_reactive!(MiuixTextWeight: MiuixTextWeight);

fn size_token(preset: MiuixTextType) -> Token<kind::Length> {
    match preset {
        MiuixTextType::Main
        | MiuixTextType::Paragraph
        | MiuixTextType::Button
        | MiuixTextType::Headline1 => TEXT_MAIN,
        MiuixTextType::Body1 | MiuixTextType::Headline2 => TEXT_BODY1,
        MiuixTextType::Body2 | MiuixTextType::Subtitle => TEXT_BODY2,
        MiuixTextType::Footnote1 => TEXT_FOOTNOTE1,
        MiuixTextType::Footnote2 => TEXT_FOOTNOTE2,
        MiuixTextType::Title1 => TEXT_TITLE1,
        MiuixTextType::Title2 => TEXT_TITLE2,
        MiuixTextType::Title3 => TEXT_TITLE3,
        MiuixTextType::Title4 => TEXT_TITLE4,
    }
}

fn tone_color(t: Theme, tone: MiuixTextTone) -> AdaptiveColor {
    match tone {
        MiuixTextTone::Primary => t.color(ON_SURFACE),
        MiuixTextTone::Secondary => t.color(ON_SURFACE_SECONDARY),
        MiuixTextTone::Muted => t.color(ON_SURFACE_VARIANT_SUMMARY),
    }
}

/// The props of [`MiuixText`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MiuixTextProps {
    /// Typography preset (`"main"` by default).
    #[prop(default)]
    pub text_type: Prop<MiuixTextType>,
    /// Semantic foreground tone (`"primary"`, `"secondary"`, or `"muted"`).
    #[prop(default)]
    pub tone: Prop<MiuixTextTone>,
    /// Optional font weight override.
    pub weight: Prop<Option<MiuixTextWeight>>,
    /// Clips background colors/gradients to text glyphs with transparent fill (`backgroundClip: "text"`, `nsh 0.11+`).
    #[prop(default)]
    pub bg_clip_text: Prop<bool>,
    /// Optional linear gradient start color (automatically enables `bgClipText`).
    pub gradient_from: Prop<Option<Color>>,
    /// Optional linear gradient midpoint color.
    pub gradient_via: Prop<Option<Color>>,
    /// Optional linear gradient end color (automatically enables `bgClipText`).
    pub gradient_to: Prop<Option<Color>>,
    /// Linear gradient angle in degrees (`0` = up, `90` = left-to-right default).
    pub gradient_angle: Prop<Option<f32>>,
    /// Optional CSS `font-variation-settings` axes (e.g. `"'wght' 520, 'wdth' 95"`, or `"normal"`; `nsh 0.11+`).
    pub font_variation_settings: Prop<Option<SharedString>>,
    /// Text content or inline children.
    pub children: Prop<Children>,
}

/// Miuix typography helper applying semantic size, line-height, weight, and tone.
#[component]
pub fn MiuixText(props: MiuixTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let preset = props.text_type;
    let tone = props.tone;
    let weight = props.weight;
    let bg_clip_text = props.bg_clip_text;
    let gradient_from = props.gradient_from;
    let gradient_via = props.gradient_via;
    let gradient_to = props.gradient_to;
    let gradient_angle = props.gradient_angle;
    let fvs = props.font_variation_settings;

    // Exact `TextStyles.kt:146-231`: ONLY `Subtitle` defaults to Bold; all other 13 default to Normal.
    let resolved_weight = move || match weight.get() {
        Some(w) => w,
        None => match preset.get() {
            MiuixTextType::Subtitle => MiuixTextWeight::Bold,
            _ => MiuixTextWeight::Normal,
        },
    };

    let font_size = move || t.length(size_token(preset.get()));
    let lh = move || {
        let fs = font_size();
        if preset.get() == MiuixTextType::Paragraph {
            px((f32::from(fs) * 1.2).round())
        } else {
            line_height(fs)
        }
    };

    let has_stops = move || gradient_from.get().is_some() || gradient_to.get().is_some();
    let clip_text = move || bg_clip_text.get() || has_stops();

    text("")
        .font_family(miuix_font_family())
        .text_size(font_size)
        .line_height(lh)
        .text_color(move || {
            if clip_text() {
                AdaptiveColor::TRANSPARENT
            } else {
                tone_color(t, tone.get())
            }
        })
        .font_weight(FontWeight::NORMAL)
        .style_when(
            move || resolved_weight() == MiuixTextWeight::Medium,
            move |s| s.font_weight(medium(t)),
        )
        .style_when(
            move || resolved_weight() == MiuixTextWeight::Semibold,
            move |s| s.font_weight(semibold(t)),
        )
        .style_when(
            move || resolved_weight() == MiuixTextWeight::Bold,
            move |s| s.font_weight(bold(t)),
        )
        .style_when(clip_text, |s| s.bg_clip_text())
        .style_with(move |mut s| {
            let from = gradient_from.get();
            let to = gradient_to.get();
            if from.is_some() || to.is_some() {
                s = s
                    .bg_linear(deg(gradient_angle.get().unwrap_or(90.0)))
                    .gradient_from(
                        from.map(AdaptiveColor::from)
                            .unwrap_or(AdaptiveColor::TRANSPARENT),
                    )
                    .gradient_to(
                        to.map(AdaptiveColor::from)
                            .unwrap_or(AdaptiveColor::TRANSPARENT),
                    );
                if let Some(via) = gradient_via.get() {
                    s = s.gradient_via(AdaptiveColor::from(via));
                }
            }
            if let Some(axes) = fvs.get() {
                let normalized = if axes.trim().is_empty() {
                    SharedString::new_static("normal")
                } else {
                    axes
                };
                s = s.font_variation_settings(normalized);
            }
            s
        })
        .child(props.children)
}
