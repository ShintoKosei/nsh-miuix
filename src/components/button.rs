//! `Button`: Miuix rounded action button built on `nsh_base::button`.

use nsh_base::button as base_button;
use nsh_core::prelude::*;

use crate::{
    foundation::{
        icon::{IconName, icon_size_token, icon_view, provide_icon_size, provide_text_color},
        motion,
        press::PressController,
        size::{Size, control_height_token, hit_slop},
        typography::{font_size_token, line_height},
    },
    theme::{
        TRANSPARENT, Theme, Token, kind,
        seeds::SPACING,
        semantic::{
            DISABLED_ON_PRIMARY_BUTTON, DISABLED_ON_SECONDARY_VARIANT, DISABLED_PRIMARY_BUTTON,
            DISABLED_SECONDARY_VARIANT, ERROR, ON_ERROR, ON_PRIMARY, ON_SECONDARY_VARIANT,
            ON_SURFACE, OPACITY_DISABLED, PRIMARY, RADIUS_MD, SECONDARY_VARIANT,
            SURFACE_CONTAINER_HIGH,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// Default button fill (`secondary-variant`).
    BUTTON_DEFAULT: Color = "button-default" => |t| t.color(SECONDARY_VARIANT),
    /// Default button foreground (`on-secondary-variant`).
    BUTTON_DEFAULT_FOREGROUND: Color = "button-default-foreground" => |t| t.color(ON_SECONDARY_VARIANT),
    /// Primary button fill (`primary`).
    BUTTON_PRIMARY: Color = "button-primary" => |t| t.color(PRIMARY),
    /// Primary button foreground (`on-primary`).
    BUTTON_PRIMARY_FOREGROUND: Color = "button-primary-foreground" => |t| t.color(ON_PRIMARY),
    /// Destructive button fill (`error`).
    BUTTON_DESTRUCTIVE: Color = "button-destructive" => |t| t.color(ERROR),
    /// Destructive button foreground (`on-error`).
    BUTTON_DESTRUCTIVE_FOREGROUND: Color = "button-destructive-foreground" => |t| t.color(ON_ERROR),
    /// Ghost button fill at rest (`transparent`).
    BUTTON_GHOST: Color = "button-ghost" => |_t| TRANSPARENT,
    /// Ghost button hover fill (`surface-container-high`).
    BUTTON_GHOST_HOVER: Color = "button-ghost-hover" => |t| t.color(SURFACE_CONTAINER_HIGH),
    /// Ghost button foreground (`on-surface`).
    BUTTON_GHOST_FOREGROUND: Color = "button-ghost-foreground" => |t| t.color(ON_SURFACE),
    /// Button corner radius (`radius-md`, `12px` by default for crisp Miuix rounded-rect proportions).
    BUTTON_RADIUS: Length = "button-radius" => |t| t.length(RADIUS_MD),
    /// Horizontal padding for `xs` buttons (`12px`).
    BUTTON_PADDING_X_XS: Length = "button-padding-x-xs" => |t| t.length(SPACING) * 3.0,
    /// Horizontal padding for `sm` buttons (`14px`).
    BUTTON_PADDING_X_SM: Length = "button-padding-x-sm" => |t| t.length(SPACING) * 3.5,
    /// Horizontal padding for `md` buttons (`18px`, aligned with `compose-miuix-ui/miuix` 16–18px).
    BUTTON_PADDING_X_MD: Length = "button-padding-x-md" => |t| t.length(SPACING) * 4.5,
    /// Horizontal padding for `lg` buttons (`24px`).
    BUTTON_PADDING_X_LG: Length = "button-padding-x-lg" => |t| t.length(SPACING) * 6.0,
    /// Gap between button icon and label.
    BUTTON_GAP: Length = "button-gap" => |t| t.length(SPACING) * 2.0,
}

/// Visual variant of [`Button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ButtonVariant {
    /// Miuix neutral filled button (`secondary-variant`).
    #[default]
    Default,
    /// Miuix accented primary button (`primary`).
    Primary,
    /// Destructive / danger button (`error`).
    Destructive,
    /// Minimal button without resting background fill.
    Ghost,
}

nsh_core::static_reactive!(ButtonVariant: ButtonVariant);

/// The props of [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// Visual tone (`"default"`, `"primary"`, `"destructive"`, or `"ghost"`).
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Control size (`"xs"`, `"sm"`, `"md"`, or `"lg"`).
    #[prop(default)]
    pub size: Prop<Size>,
    /// Disables presses, keyboard activation, and dims the button.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Shows a spinning loader and blocks presses.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Accessible label when the button has no visible text child.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Button label or child elements.
    pub children: Prop<Children>,
}

/// Events emitted by [`Button`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// Emitted when activated via pointer, touch, keyboard, or assistive tech.
    Press,
}

fn padding_x_token(size: Size) -> Token<kind::Length> {
    size.pick(
        BUTTON_PADDING_X_XS,
        BUTTON_PADDING_X_SM,
        BUTTON_PADDING_X_MD,
        BUTTON_PADDING_X_LG,
    )
}

fn bg_color(t: Theme, variant: ButtonVariant, disabled: bool) -> AdaptiveColor {
    if disabled {
        return match variant {
            ButtonVariant::Primary => t.color(DISABLED_PRIMARY_BUTTON),
            ButtonVariant::Default => t.color(DISABLED_SECONDARY_VARIANT),
            ButtonVariant::Destructive => t
                .color(BUTTON_DESTRUCTIVE)
                .opacity(t.number(OPACITY_DISABLED)),
            ButtonVariant::Ghost => AdaptiveColor::TRANSPARENT,
        };
    }
    match variant {
        ButtonVariant::Default => t.color(BUTTON_DEFAULT),
        ButtonVariant::Primary => t.color(BUTTON_PRIMARY),
        ButtonVariant::Destructive => t.color(BUTTON_DESTRUCTIVE),
        ButtonVariant::Ghost => t.color(BUTTON_GHOST),
    }
}

fn fg_color(t: Theme, variant: ButtonVariant, disabled: bool) -> AdaptiveColor {
    if disabled {
        return match variant {
            ButtonVariant::Primary => t.color(DISABLED_ON_PRIMARY_BUTTON),
            ButtonVariant::Default => t.color(DISABLED_ON_SECONDARY_VARIANT),
            ButtonVariant::Destructive => t.color(BUTTON_DESTRUCTIVE_FOREGROUND).opacity(0.75),
            ButtonVariant::Ghost => t.color(DISABLED_ON_SECONDARY_VARIANT),
        };
    }
    match variant {
        ButtonVariant::Default => t.color(BUTTON_DEFAULT_FOREGROUND),
        ButtonVariant::Primary => t.color(BUTTON_PRIMARY_FOREGROUND),
        ButtonVariant::Destructive => t.color(BUTTON_DESTRUCTIVE_FOREGROUND),
        ButtonVariant::Ghost => t.color(BUTTON_GHOST_FOREGROUND),
    }
}

fn button_radius(t: Theme, size: Size) -> Points {
    let base = t.length(BUTTON_RADIUS);
    let max_r = (t.length(control_height_token(size)) * 0.30).max(px(6.0));
    let scaled = match size {
        Size::Xs => (base - px(4.0)).max(px(6.0)),
        Size::Sm => (base - px(2.0)).max(px(8.0)),
        Size::Md => base,
        Size::Lg => base + px(2.0),
    };
    scaled.min(max_r)
}

/// Miuix rounded action button wrapping `nsh_base::button`.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    provide_text_color();
    let size = props.size;
    provide_icon_size(move || size.get());
    let t = theme();
    let variant = props.variant;
    let disabled = props.disabled;
    let loading = props.loading;
    let idle = move || disabled.get() || loading.get();
    let height = move || t.length(control_height_token(size.get()));
    let font_size = move || t.length(font_size_token(size.get()));

    let press_ctrl = PressController::indication();
    let tooltip_lp = use_context::<crate::components::tooltip::TooltipLongPressContext>();

    let btn = base_button()
        .disabled(idle)
        .accessibility_label(props.accessibility_label)
        .hit_slop(move || hit_slop(t, height()))
        .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
        .on_mouse_enter(move |_: &MouseEvent| press_ctrl.hover_enter(!untracked(idle)))
        .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
        .on_press_down(move |_: &_| press_ctrl.down(!untracked(idle)))
        .on_press_up(move |_: &_| press_ctrl.up())
        .on_press(move |_: &_| cx.emit(ButtonEvent::Press))
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(move || t.length(BUTTON_GAP))
        .min_w(px(58.0))
        .h(height)
        .px(move || t.length(padding_x_token(size.get())))
        .rounded(move || button_radius(t, size.get()))
        .overflow_hidden()
        .bg(move || bg_color(t, variant.get(), disabled.get()))
        .text_color(move || fg_color(t, variant.get(), disabled.get()))
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .font_weight(FontWeight::NORMAL)
        .child(dynamic(move || match variant.get() {
            ButtonVariant::Primary | ButtonVariant::Destructive => {
                press_ctrl.indication_overlay_on_accent()
            }
            ButtonVariant::Default | ButtonVariant::Ghost => press_ctrl.indication_overlay(),
        }))
        .child(when(
            move || loading.get(),
            move || {
                let spin = motion::spin_angle(move || loading.get(), 850.0);
                view()
                    .items_center()
                    .justify_center()
                    .bind_rotate(&spin)
                    .child(icon_view(
                        t,
                        || IconName::LoaderCircle,
                        move || t.length(icon_size_token(size.get())),
                    ))
            },
        ))
        .children_each(props.children, move |child, _| {
            if child.is_text() {
                text("")
                    .text_size(font_size)
                    .line_height(move || line_height(font_size()))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(move || fg_color(t, variant.get(), disabled.get()))
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        });
    let btn = match tooltip_lp {
        Some(lp) => lp.bind_component_long_press(btn, move || untracked(idle)),
        None => btn,
    };
    press_ctrl.bind_component(btn)
}

/// Visual tone of [`TextButton`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TextButtonVariant {
    /// Primary accent text (`primary`, default).
    #[default]
    Primary,
    /// Neutral foreground text (`on-surface`).
    Default,
    /// Destructive / danger text (`error`).
    Destructive,
}

nsh_core::static_reactive!(TextButtonVariant: TextButtonVariant);

/// The props of [`TextButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextButtonProps {
    /// Text color tone (`"primary"`, `"default"`, or `"destructive"`).
    #[prop(default)]
    pub variant: Prop<TextButtonVariant>,
    /// Control size (`"xs"`, `"sm"`, `"md"`, or `"lg"`).
    #[prop(default)]
    pub size: Prop<Size>,
    /// Disables presses and dims the label.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible label when no visible text child is present.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Button text or child elements.
    pub children: Prop<Children>,
}

/// Events emitted by [`TextButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextButtonEvent {
    /// Emitted when activated.
    Press,
}

/// Miuix borderless text action button wrapping `nsh_base::button`.
#[component]
pub fn TextButton(props: TextButtonProps, cx: Scope<TextButtonEvent>) -> impl IntoElement {
    provide_text_color();
    let size = props.size;
    provide_icon_size(move || size.get());
    let t = theme();
    let variant = props.variant;
    let disabled = props.disabled;
    let height = move || t.length(control_height_token(size.get()));
    let font_size = move || t.length(font_size_token(size.get()));

    let fg = move || {
        if disabled.get() {
            return t.color(DISABLED_ON_SECONDARY_VARIANT);
        }
        match variant.get() {
            TextButtonVariant::Primary => t.color(PRIMARY),
            TextButtonVariant::Default => t.color(ON_SURFACE),
            TextButtonVariant::Destructive => t.color(ERROR),
        }
    };

    let press_ctrl = PressController::indication();
    let tooltip_lp = use_context::<crate::components::tooltip::TooltipLongPressContext>();

    let btn = base_button()
        .disabled(disabled)
        .accessibility_label(props.accessibility_label)
        .hit_slop(move || hit_slop(t, height()))
        .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
        .on_mouse_enter(move |_: &MouseEvent| press_ctrl.hover_enter(!disabled.get_untracked()))
        .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
        .on_press_down(move |_: &_| press_ctrl.down(!disabled.get_untracked()))
        .on_press_up(move |_: &_| press_ctrl.up())
        .on_press(move |_: &_| cx.emit(TextButtonEvent::Press))
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(move || t.length(BUTTON_GAP))
        .h(height)
        .px(px(10.0))
        .rounded(move || button_radius(t, size.get()))
        .overflow_hidden()
        .bg(AdaptiveColor::TRANSPARENT)
        .text_color(fg)
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .font_weight(FontWeight::NORMAL)
        .child(press_ctrl.indication_overlay())
        .children_each(props.children, move |child, _| {
            if child.is_text() {
                text("")
                    .text_size(font_size)
                    .line_height(move || line_height(font_size()))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(fg)
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        });
    let btn = match tooltip_lp {
        Some(lp) => lp.bind_component_long_press(btn, move || disabled.get_untracked()),
        None => btn,
    };
    press_ctrl.bind_component(btn)
}
