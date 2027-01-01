//! `nsh-miuix`: A Miuix / HyperOS-style component library for Native Shell (NSH)
//! apps, built once in Rust (`#[native_module("nsh-miuix")]`) for both TSX and
//! Rust applications.
//!
//! - [`theme`]: three-tier design tokens (seeds, semantic Miuix palette,
//!   component tokens), reactive resolution, [`ThemeScope`], and
//!   `themes/default.json` generation.
//! - [`foundation`]: size scale, native press feedback & motion tokens, typography,
//!   and 920 official `miuix-icons-symbol` variable glyphs ([`Icon`] + [`Icons`]).
//! - [`components`]: styled Miuix components built on `nsh-core` and `nsh-base`.

pub mod components;
pub mod foundation;
pub mod theme;

pub use nsh_base::{OpenChangeReason, SelectItem, SelectValue};
pub use nsh_core::SharedResize;
use nsh_core::prelude::*;

pub use crate::{
    components::{
        arrow_preference::{
            ArrowPreference, ArrowPreferenceElement, ArrowPreferenceEvent, ArrowPreferenceProps,
            arrow_preference,
        },
        badge::{Badge, BadgeElement, BadgeProps, BadgeVariant, badge},
        basic_component::{
            BasicComponent, BasicComponentElement, BasicComponentEvent, BasicComponentProps,
            basic_component,
        },
        blur::{
            BgEffectSurface, BgEffectSurfaceElement, BgEffectSurfaceProps, BgEffectVariant,
            BlurBlendLayer, BlurDirection, BlurMode, BlurSurface, BlurSurfaceElement,
            BlurSurfaceProps, EdgeStrokeSize, bg_effect_frame_count, bg_effect_surface,
            blur_surface,
        },
        bottom_sheet::{
            BottomSheet, BottomSheetElement, BottomSheetEvent, BottomSheetProps, bottom_sheet,
        },
        breadcrumb_bar::{
            BreadcrumbBar, BreadcrumbBarElement, BreadcrumbBarEvent, BreadcrumbBarProps,
            BreadcrumbItem, BreadcrumbVariant, breadcrumb_bar,
        },
        button::{
            Button, ButtonElement, ButtonEvent, ButtonProps, ButtonVariant, TextButton,
            TextButtonElement, TextButtonEvent, TextButtonProps, TextButtonVariant, button,
            text_button,
        },
        card::{
            Card, CardElement, CardEvent, CardPressFeedback, CardProps, CardShape, CardVariant,
            card,
        },
        checkbox::{Checkbox, CheckboxElement, CheckboxEvent, CheckboxProps, checkbox},
        checkbox_preference::{
            CheckboxPreference, CheckboxPreferenceElement, CheckboxPreferenceEvent,
            CheckboxPreferenceProps, checkbox_preference,
        },
        collapsible::{Collapsible, CollapsibleElement, CollapsibleProps, collapsible},
        color_palette::{
            COLOR_SLIDER_THUMB_SIZE, ColorPalette, ColorPaletteElement, ColorPaletteEvent,
            ColorPaletteProps, color_palette, color_slider_thumb_center, color_slider_value_at,
        },
        color_picker::{
            ColorPicker, ColorPickerElement, ColorPickerEvent, ColorPickerProps, ColorSpace,
            color_picker,
        },
        dialog::{Dialog, DialogElement, DialogEvent, DialogProps, dialog},
        divider::{
            HorizontalDivider, HorizontalDividerElement, HorizontalDividerProps, VerticalDivider,
            VerticalDividerElement, VerticalDividerProps, horizontal_divider, vertical_divider,
        },
        dropdown_menu::{
            DropdownMenu, DropdownMenuElement, DropdownMenuEvent, DropdownMenuItem,
            DropdownMenuItemElement, DropdownMenuItemEvent, DropdownMenuItemProps,
            DropdownMenuProps, DropdownMenuSeparator, DropdownMenuSeparatorElement,
            DropdownMenuSeparatorProps, DropdownMenuSub, DropdownMenuSubElement,
            DropdownMenuSubEvent, DropdownMenuSubProps, DropdownMenuSubTrigger,
            DropdownMenuSubTriggerElement, DropdownMenuSubTriggerProps, dropdown_menu,
            dropdown_menu_item, dropdown_menu_separator, dropdown_menu_sub,
            dropdown_menu_sub_trigger,
        },
        dropdown_preference::{
            DropdownGroup, DropdownPreference, DropdownPreferenceElement, DropdownPreferenceEvent,
            DropdownPreferenceProps, dropdown_preference,
        },
        fab::{
            FloatingActionButton, FloatingActionButtonElement, FloatingActionButtonEvent,
            FloatingActionButtonProps, floating_action_button,
        },
        floating_toolbar::{
            FloatingToolbar, FloatingToolbarElement, FloatingToolbarOrientation,
            FloatingToolbarPosition, FloatingToolbarProps, floating_toolbar,
        },
        glass_action_bar::{
            GlassActionBar, GlassActionBarElement, GlassActionBarEvent, GlassActionBarItem,
            GlassActionBarProps, action_bar_max_width, glass_action_bar,
        },
        icon_button::{
            IconButton, IconButtonElement, IconButtonEvent, IconButtonProps, icon_button,
        },
        morph_overlay::{
            MorphOverlay, MorphOverlayElement, MorphOverlayEvent, MorphOverlayProps, MorphTrigger,
            MorphTriggerElement, MorphTriggerEvent, MorphTriggerProps, morph_overlay,
            morph_trigger,
        },
        nav_transition::{
            NavStack, NavStackElement, NavStackEvent, NavStackProps, NavTransitionStyle,
            PagerGestureMode, TabDeck, TabDeckElement, TabDeckEvent, TabDeckProps, TabPane,
            TabPaneElement, TabPaneProps, nav_stack, tab_deck, tab_pane,
        },
        navigation_bar::{
            NavigationBar, NavigationBarDisplayMode, NavigationBarElement, NavigationBarItem,
            NavigationBarItemElement, NavigationBarItemEvent, NavigationBarItemProps,
            NavigationBarProps, navigation_bar, navigation_bar_item,
        },
        navigation_rail::{
            GlassNavItem, GlassNavigationRail, GlassNavigationRailElement,
            GlassNavigationRailEvent, GlassNavigationRailProps, NavigationRail,
            NavigationRailElement, NavigationRailItem, NavigationRailItemElement,
            NavigationRailItemEvent, NavigationRailItemProps, NavigationRailProps,
            TopNavigationCapsule, TopNavigationCapsuleElement, TopNavigationCapsuleProps,
            glass_navigation_rail, navigation_rail, navigation_rail_item, top_navigation_capsule,
        },
        number_picker::{
            NumberPicker, NumberPickerElement, NumberPickerEvent, NumberPickerProps, number_picker,
        },
        progress::{
            ProgressIndicator, ProgressIndicatorElement, ProgressIndicatorProps, ProgressVariant,
            progress_indicator,
        },
        radio_button_preference::{
            RadioButtonPreference, RadioButtonPreferenceElement, RadioButtonPreferenceEvent,
            RadioButtonPreferenceProps, radio_button_preference,
        },
        radio_group::{
            Radio, RadioElement, RadioGroup, RadioGroupElement, RadioGroupEvent, RadioGroupProps,
            RadioProps, radio, radio_group,
        },
        range_slider::{
            RangeSlider, RangeSliderElement, RangeSliderEvent, RangeSliderProps, range_slider,
        },
        scaffold::{FabPosition, Scaffold, ScaffoldElement, ScaffoldProps, scaffold},
        scroll_area::{
            ScrollArea, ScrollAreaElement, ScrollAreaEvent, ScrollAreaOrientation, ScrollAreaProps,
            ScrollSync, ScrollSyncElement, ScrollSyncProps, ScrollbarMode, overscroll_damped,
            reset_scroll_end_haptic_count, scroll_area, scroll_end_haptic_count, scroll_sync,
        },
        search_bar::{
            GlassSearchOverlay, GlassSearchOverlayElement, GlassSearchOverlayEvent,
            GlassSearchOverlayProps, SearchBar, SearchBarElement, SearchBarEvent, SearchBarProps,
            glass_search_overlay, search_bar,
        },
        slider::{
            Slider, SliderElement, SliderEvent, SliderProps, VerticalSlider, VerticalSliderElement,
            VerticalSliderProps, slider, vertical_slider,
        },
        slider_preference::{
            SliderPreference, SliderPreferenceElement, SliderPreferenceEvent,
            SliderPreferenceProps, slider_preference,
        },
        small_title::{SmallTitle, SmallTitleElement, SmallTitleProps, small_title},
        snackbar::{
            Snackbar, SnackbarElement, SnackbarEvent, SnackbarPosition, SnackbarProps,
            SnackbarVariant, ToastItem, Toaster, ToasterElement, ToasterEvent, ToasterProps,
            snackbar, toaster,
        },
        spinner_preference::{
            SpinnerGroup, SpinnerItem, SpinnerMode, SpinnerPreference, SpinnerPreferenceElement,
            SpinnerPreferenceEvent, SpinnerPreferenceProps, spinner_preference,
        },
        surface::{Surface, SurfaceElement, SurfaceProps, surface},
        switch::{Switch, SwitchElement, SwitchEvent, SwitchProps, switch},
        switch_preference::{
            SwitchPreference, SwitchPreferenceElement, SwitchPreferenceEvent,
            SwitchPreferenceProps, switch_preference,
        },
        tab_row::{
            Tab, TabElement, TabProps, TabRow, TabRowElement, TabRowEvent, TabRowProps,
            TabRowVariant, tab, tab_row,
        },
        text::{
            MiuixText, MiuixTextElement, MiuixTextProps, MiuixTextTone, MiuixTextType,
            MiuixTextWeight, miuix_text,
        },
        text_field::{TextField, TextFieldElement, TextFieldEvent, TextFieldProps, text_field},
        text_field_preference::{
            TextFieldPreference, TextFieldPreferenceElement, TextFieldPreferenceEvent,
            TextFieldPreferenceProps, text_field_preference,
        },
        tooltip::{
            RichTooltip, RichTooltipElement, RichTooltipEvent, RichTooltipProps, Tooltip,
            TooltipElement, TooltipEvent, TooltipProps, rich_tooltip, tooltip,
        },
        top_app_bar::{TopAppBar, TopAppBarElement, TopAppBarProps, top_app_bar},
    },
    foundation::{
        AnimatedCheckmark, AnimatedCheckmarkElement, AnimatedCheckmarkProps, Classes, Icon,
        IconElement, IconName, IconProps, IconWeight, Icons, Size, animated_checkmark, icon,
        interaction_haptic_count, is_wide_screen, is_wide_viewport, provide_icon_side,
        provide_icon_size, provide_text_color, reset_interaction_haptic_count,
        responsive_dialog_max_width, responsive_icon_columns, should_expand_navigation_rail,
        should_expand_rail_for, trigger_interaction_haptic,
    },
    theme::{
        ScopeTokens, Theme, ThemeAppearance, ThemeScope, ThemeScopeElement, ThemeScopeProps,
        ThemeStyle, provide_theme_scope, provide_theme_scope_full, provide_theme_scope_with, theme,
        theme_scope,
    },
};

#[native_module("nsh-miuix")]
fn module(r: &mut Registry) {
    r.assets(assets!());
    r.register::<AnimatedCheckmark>();
    r.register::<ArrowPreference>();
    r.register::<Badge>();
    r.register::<BasicComponent>();
    r.register::<BgEffectSurface>();
    r.register::<BlurSurface>();
    r.register::<BottomSheet>();
    r.register::<BreadcrumbBar>();
    r.register::<Button>();
    r.register::<Card>();
    r.register::<Checkbox>();
    r.register::<CheckboxPreference>();
    r.register::<Collapsible>();
    r.register::<ColorPalette>();
    r.register::<ColorPicker>();
    r.register::<Dialog>();
    r.register::<DropdownMenu>();
    r.register::<DropdownMenuItem>();
    r.register::<DropdownMenuSeparator>();
    r.register::<DropdownMenuSub>();
    r.register::<DropdownMenuSubTrigger>();
    r.register::<DropdownPreference>();
    r.register::<FloatingActionButton>();
    r.register::<FloatingToolbar>();
    r.register::<GlassActionBar>();
    r.register::<GlassNavigationRail>();
    r.register::<GlassSearchOverlay>();
    r.register::<HorizontalDivider>();
    r.register::<Icon>();
    r.register::<IconButton>();
    r.register::<MiuixText>();
    r.register::<MorphOverlay>();
    r.register::<MorphTrigger>();
    r.register::<NavStack>();
    r.register::<NavigationBar>();
    r.register::<NavigationBarItem>();
    r.register::<NavigationRail>();
    r.register::<NavigationRailItem>();
    r.register::<NumberPicker>();
    r.register::<ProgressIndicator>();
    r.register::<Radio>();
    r.register::<RadioButtonPreference>();
    r.register::<RadioGroup>();
    r.register::<RangeSlider>();
    r.register::<RichTooltip>();
    r.register::<Scaffold>();
    r.register::<ScrollArea>();
    r.register::<ScrollSync>();
    r.register::<SearchBar>();
    r.register::<Slider>();
    r.register::<SliderPreference>();
    r.register::<SmallTitle>();
    r.register::<Snackbar>();
    r.register::<SpinnerPreference>();
    r.register::<Surface>();
    r.register::<Switch>();
    r.register::<SwitchPreference>();
    r.register::<Tab>();
    r.register::<TabDeck>();
    r.register::<TabPane>();
    r.register::<TabRow>();
    r.register::<TextButton>();
    r.register::<TextField>();
    r.register::<TextFieldPreference>();
    r.register::<ThemeScope>();
    r.register::<Toaster>();
    r.register::<Tooltip>();
    r.register::<TopAppBar>();
    r.register::<TopNavigationCapsule>();
    r.register::<VerticalDivider>();
    r.register::<VerticalSlider>();
    r.module::<foundation::icon::Icons>();
}
