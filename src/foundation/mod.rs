//! Shared foundations used by all `nsh-miuix` components: size scale, press
//! feedback, typography helpers, responsive breakpoints, token-driven class
//! builder, and official `miuix-icons-symbol` variable icons.

pub mod checkmark;
pub mod class;
pub mod drag_pill;
pub mod haptics;
pub mod icon;
pub mod motion;
pub mod press;
pub mod responsive;
pub mod size;
pub mod symbol;
pub mod symbol_data;
pub mod typography;

pub use checkmark::{
    AnimatedCheckmark, AnimatedCheckmarkElement, AnimatedCheckmarkProps, animated_checkmark,
};
pub use class::Classes;
pub use haptics::{
    interaction_haptic_count, reset_interaction_haptic_count, trigger_interaction_haptic,
};
pub use icon::{
    Icon, IconElement, IconName, IconProps, IconWeight, Icons, icon, provide_icon_side,
    provide_icon_size, provide_text_color,
};
pub use press::{
    BUTTON_SCALE, CARD_SCALE, PressController, ROW_SCALE, SMALL_SCALE, TILT_DEGREES, press_strength,
};
pub use responsive::{
    COMPACT_LANDSCAPE_MIN_WIDTH, EXPAND_RAIL_WIDTH, LANDSCAPE_MAX_RATIO, WIDE_SCREEN_WIDTH,
    is_wide_screen, is_wide_viewport, responsive_dialog_max_width, responsive_icon_columns,
    should_expand_navigation_rail, should_expand_rail_for,
};
pub use size::Size;
pub use typography::line_height;
