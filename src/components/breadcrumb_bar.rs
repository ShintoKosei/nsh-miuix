//! `BreadcrumbBar`: Miuix horizontal path breadcrumb bar aligned with
//! `compose-miuix-ui/miuix` `miuix-ui/.../basic/BreadcrumbBar.kt`, supporting
//! both the official rounded capsule pill style and a clean plain-text style
//! with horizontal scrolling and level click callbacks.

use nsh_base::button as base_button;
use nsh_core::prelude::*;

use crate::{
    foundation::{
        icon::{IconName, icon_view, provide_text_color},
        press::PressController,
        typography::{bold, line_height, medium},
    },
    theme::{
        semantic::{
            DISABLED_ON_SECONDARY_VARIANT, DISABLED_SECONDARY_VARIANT, ON_BACKGROUND,
            ON_SURFACE_VARIANT_ACTIONS, ON_SURFACE_VARIANT_SUMMARY, PRIMARY, RADIUS_FULL,
            TEXT_BODY2,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// BreadcrumbBar item pill height (`32px`, exact `BreadcrumbBarDefaults.ItemHeight`).
    BREADCRUMB_ITEM_HEIGHT: Length = "breadcrumb-item-height" => |t| t.px(32.0),
    /// BreadcrumbBar item max width before ellipsizing (`160px`, exact `BreadcrumbBarDefaults.ItemMaxWidth`).
    BREADCRUMB_ITEM_MAX_WIDTH: Length = "breadcrumb-item-max-width" => |t| t.px(160.0),
    /// Inactive capsule background (`on-background` at 10% alpha, exact `BreadcrumbBarDefaults`).
    BREADCRUMB_ITEM_BG: Color = "breadcrumb-item-bg" => |t| t.color(ON_BACKGROUND).opacity(0.10),
    /// Inactive capsule text (`on-background` at 55% alpha, exact `BreadcrumbBarDefaults`).
    BREADCRUMB_ITEM_FG: Color = "breadcrumb-item-fg" => |t| t.color(ON_BACKGROUND).opacity(0.55),
    /// Highlighted capsule background (`primary` at 20% alpha, exact `BreadcrumbBarDefaults`).
    BREADCRUMB_ACTIVE_BG: Color = "breadcrumb-active-bg" => |t| t.color(PRIMARY).opacity(0.20),
    /// Highlighted capsule text (`primary`, exact `BreadcrumbBarDefaults`).
    BREADCRUMB_ACTIVE_FG: Color = "breadcrumb-active-fg" => |t| t.color(PRIMARY),
    /// Disabled capsule background (`disabled-secondary-variant`).
    BREADCRUMB_DISABLED_BG: Color = "breadcrumb-disabled-bg" => |t| t.color(DISABLED_SECONDARY_VARIANT),
    /// Disabled capsule text (`disabled-on-secondary-variant`).
    BREADCRUMB_DISABLED_FG: Color = "breadcrumb-disabled-fg" => |t| t.color(DISABLED_ON_SECONDARY_VARIANT),
    /// Separator icon/glyph color (`on-surface-variant-actions`).
    BREADCRUMB_SEPARATOR: Color = "breadcrumb-separator" => |t| t.color(ON_SURFACE_VARIANT_ACTIONS),
}

/// Visual style of [`BreadcrumbBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BreadcrumbVariant {
    /// Official Miuix rounded capsule pills (`32px` height, `CircleShape`, `Next` chevron separator).
    #[default]
    Capsule,
    /// Clean plain-text path segments with `/` separators and primary-highlighted active segment.
    Plain,
}

nsh_core::static_reactive!(BreadcrumbVariant: BreadcrumbVariant);

/// Single path segment in [`BreadcrumbBar`].
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct BreadcrumbItem {
    /// Visible segment title (e.g. `"Internal storage"`).
    pub label: SharedString,
    /// Optional underlying path segment (defaults to `label` when omitted).
    pub path: Option<SharedString>,
}

/// The props of [`BreadcrumbBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbBarProps {
    /// Ordered list of path segments.
    #[prop(default)]
    pub items: Prop<Vec<BreadcrumbItem>>,
    /// Index of the highlighted segment (defaults to the last item; pass `-1` to disable highlight).
    pub highlight_index: Prop<Option<i32>>,
    /// Presentation style (`"capsule"` default or `"plain"`).
    #[prop(default)]
    pub variant: Prop<BreadcrumbVariant>,
    /// Disables activating segments while keeping horizontal scrolling enabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Horizontal scroll-edge fade length in points (`20.0` default; `<= 0.0` disables fading).
    #[prop(default = 20.0)]
    pub fading_edge_length: Prop<f32>,
}

/// Events emitted by [`BreadcrumbBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreadcrumbBarEvent {
    /// Emitted when a path segment is pressed with `(index, path)`.
    #[args(index, path)]
    Select(i32, SharedString),
}

/// Miuix horizontal path breadcrumb bar (`Capsule` and `Plain` variants).
#[component]
pub fn BreadcrumbBar(props: BreadcrumbBarProps, cx: Scope<BreadcrumbBarEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let items = props.items;
    let highlight_index = props.highlight_index;
    let variant = props.variant;
    let disabled = props.disabled;
    let fading_edge_length = props.fading_edge_length;
    let font_size = move || t.length(TEXT_BODY2);

    scroll()
        .horizontal()
        .scrollbar(false)
        .fading_edge_length(move || {
            nsh_core::FadingEdge::both(px(fading_edge_length.get().max(0.0) * t.scale_factor()))
        })
        .w_full()
        .child(dynamic(move || {
            let list = items.get();
            let count = list.len();
            let active_idx = match highlight_index.get() {
                Some(idx) => idx,
                None => (count as i32) - 1,
            };
            let is_plain = variant.get() == BreadcrumbVariant::Plain;
            let is_disabled = disabled.get();

            let mut row = view()
                .flex_row()
                .items_center()
                .px(px(12.0))
                .py(px(8.0))
                .gap(px(0.0));

            for (idx, item) in list.into_iter().enumerate() {
                let idx_i32 = idx as i32;
                let highlighted = active_idx >= 0 && idx_i32 == active_idx;
                let path_value = item.path.unwrap_or_else(|| item.label.clone());
                let label_text = item.label;

                let fg = move || {
                    if is_disabled {
                        t.color(BREADCRUMB_DISABLED_FG)
                    } else if highlighted {
                        t.color(BREADCRUMB_ACTIVE_FG)
                    } else if is_plain {
                        t.color(ON_SURFACE_VARIANT_SUMMARY)
                    } else {
                        t.color(BREADCRUMB_ITEM_FG)
                    }
                };
                let bg = move || {
                    if is_plain {
                        AdaptiveColor::TRANSPARENT
                    } else if is_disabled {
                        t.color(BREADCRUMB_DISABLED_BG)
                    } else if highlighted {
                        t.color(BREADCRUMB_ACTIVE_BG)
                    } else {
                        t.color(BREADCRUMB_ITEM_BG)
                    }
                };

                let press_ctrl = PressController::indication();
                let item_btn = press_ctrl.bind(
                    base_button()
                        .disabled(is_disabled)
                        .accessibility_label(Some(label_text.clone()))
                        .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
                        .on_press_down(move |_: &_| press_ctrl.down(!is_disabled))
                        .on_press_up(move |_: &_| press_ctrl.up())
                        .on_press(move |_: &_| {
                            cx.emit(BreadcrumbBarEvent::Select(idx_i32, path_value.clone()));
                        })
                        .h(move || t.length(BREADCRUMB_ITEM_HEIGHT))
                        .max_w(move || t.length(BREADCRUMB_ITEM_MAX_WIDTH))
                        .px(px(if is_plain { 6.0 } else { 10.0 }))
                        .rounded(move || t.length(RADIUS_FULL))
                        .bg(bg)
                        .items_center()
                        .justify_center()
                        .child(
                            text(label_text)
                                .text_size(font_size)
                                .line_height(move || line_height(font_size()))
                                .font_weight(if highlighted {
                                    if is_plain { bold(t) } else { medium(t) }
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(fg)
                                .truncate(),
                        ),
                );
                row = row.child(item_btn);

                if idx + 1 < count {
                    let sep_color = move || {
                        if is_disabled {
                            t.color(BREADCRUMB_DISABLED_FG)
                        } else {
                            t.color(BREADCRUMB_SEPARATOR)
                        }
                    };
                    let sep = if is_plain {
                        view().px(px(2.0)).items_center().justify_center().child(
                            text("/")
                                .text_size(font_size)
                                .line_height(move || line_height(font_size()))
                                .text_color(sep_color),
                        )
                    } else {
                        view()
                            .px(px(4.0))
                            .h(move || t.length(BREADCRUMB_ITEM_HEIGHT))
                            .items_center()
                            .justify_center()
                            .text_color(sep_color)
                            .child(icon_view(t, || IconName::Next, || px(12.0)))
                    };
                    row = row.child(sep);
                }
            }

            row
        }))
}
