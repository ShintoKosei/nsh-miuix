//! `SliderPreference`: Miuix preference row combining a title/value header
//! with an embedded HyperOS thick-capsule `Slider`.

use nsh_core::prelude::*;

use crate::{
    components::{
        basic_component::{
            PREFERENCE_ACTION, PREFERENCE_GAP, PREFERENCE_PADDING_X, PREFERENCE_PADDING_Y,
            preference_text_column,
        },
        slider::slider,
    },
    foundation::{icon::provide_text_color, typography::line_height},
    theme::{
        semantic::{DISABLED_ON_SURFACE, TEXT_BODY2},
        theme,
    },
};

/// The props of [`SliderPreference`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderPreferenceProps {
    /// Primary row title.
    pub title: Prop<SharedString>,
    /// Optional summary below the title.
    pub summary: Prop<Option<SharedString>>,
    /// Optional formatted value text (hidden when omitted).
    pub value_text: Prop<Option<SharedString>>,
    /// Controlled numeric slider value.
    pub value: Prop<Option<f64>>,
    /// Initial value when uncontrolled (`0.0` by default).
    #[prop(default)]
    pub default_value: Prop<f64>,
    /// Minimum bound (`0.0` by default).
    #[prop(default)]
    pub min: Prop<f64>,
    /// Maximum bound (`100.0` by default).
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Step increment (`1.0` by default).
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// Number of discrete intervals (`0` = continuous, matching `Slider::steps`).
    #[prop(default)]
    pub steps: Prop<u32>,
    /// Optional magnetic key points along `[min, max]`.
    #[prop(default)]
    pub key_points: Prop<Vec<f64>>,
    /// Renders visual dots at `keyPoints` (`false` by default).
    #[prop(default)]
    pub show_key_points: Prop<bool>,
    /// Magnetic snap radius as a normalized fraction of `[min, max]` (`0.025` default).
    #[prop(default = 0.025)]
    pub magnet_threshold: Prop<f64>,
    /// Disables the embedded slider and dims the header.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional leading icon slot.
    pub start_action: Prop<Option<Slot>>,
    /// Optional accessible label override.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`SliderPreference`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderPreferenceEvent {
    /// Emitted continuously while dragging or adjusting the slider.
    #[args(value)]
    Change(f64),
    /// Emitted once when the adjustment finishes.
    #[args(value)]
    ChangeEnd(f64),
}

/// Miuix preference row with an embedded HyperOS thick-capsule [`crate::Slider`].
#[component]
pub fn SliderPreference(
    props: SliderPreferenceProps,
    cx: Scope<SliderPreferenceEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let disabled = props.disabled;
    let value = props.value;
    let default_value = props.default_value;
    let value_text = props.value_text;

    view()
        .w_full()
        .flex_col()
        .gap(px(10.0))
        .px(move || t.length(PREFERENCE_PADDING_X))
        .py(move || t.length(PREFERENCE_PADDING_Y))
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .gap(move || t.length(PREFERENCE_GAP))
                .child(props.start_action.place(|s| s.flex_shrink_0()))
                .child(preference_text_column(props.title, props.summary, disabled))
                // Exact `SliderPreference.kt:132`: render value text ONLY when provided (`Some`).
                .child(dynamic(move || {
                    value_text.get().filter(|s| !s.is_empty()).map(|lbl| {
                        text(lbl)
                            .text_size(move || t.length(TEXT_BODY2))
                            .line_height(move || line_height(t.length(TEXT_BODY2)))
                            .text_color(move || {
                                if disabled.get() {
                                    t.color(DISABLED_ON_SURFACE)
                                } else {
                                    t.color(PREFERENCE_ACTION)
                                }
                            })
                    })
                })),
        )
        .child(
            slider()
                .value(value)
                .default_value(default_value)
                .min(props.min)
                .max(props.max)
                .step(props.step)
                .steps(props.steps)
                .key_points(props.key_points)
                .show_key_points(props.show_key_points)
                .magnet_threshold(props.magnet_threshold)
                .disabled(disabled)
                .accessibility_label(move || {
                    props
                        .accessibility_label
                        .get()
                        .or_else(|| Some(props.title.get()))
                })
                .on_change(move |v: &f64| {
                    cx.emit(SliderPreferenceEvent::Change(*v));
                })
                .on_change_end(move |v: &f64| {
                    cx.emit(SliderPreferenceEvent::ChangeEnd(*v));
                }),
        )
}
