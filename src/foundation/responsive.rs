//! Responsive layout breakpoint helpers aligned 1:1 with `compose-miuix-ui/miuix`
//! `example/shared/src/commonMain/kotlin/utils/AdaptiveUtils.kt`.

use nsh_core::prelude::*;

/// Official wide-screen breakpoint width (`840px`, `AdaptiveUtils.kt:26`).
pub const WIDE_SCREEN_WIDTH: f32 = 840.0;

/// Official compact-landscape minimum width (`600px`, `AdaptiveUtils.kt:26`).
pub const COMPACT_LANDSCAPE_MIN_WIDTH: f32 = 600.0;

/// Official landscape aspect ratio ceiling (`height / width < 1.2`, `AdaptiveUtils.kt:26`).
pub const LANDSCAPE_MAX_RATIO: f32 = 1.2;

/// Official NavigationRail auto-expand breakpoint (`1200px`, `AdaptiveUtils.kt:56`).
pub const EXPAND_RAIL_WIDTH: f32 = 1200.0;

/// Official wide-screen check matching `AdaptiveUtils.kt` `shouldShowSplitPane()`:
/// `width >= 840 || (width >= 600 && (height / width) < 1.2)`.
pub fn is_wide_viewport(width: f32, height: f32) -> bool {
    if width <= 0.0 {
        return false;
    }
    width >= WIDE_SCREEN_WIDTH
        || (width >= COMPACT_LANDSCAPE_MIN_WIDTH && (height / width) < LANDSCAPE_MAX_RATIO)
}

/// Official NavigationRail auto-expand check matching `AdaptiveUtils.kt` `shouldExpandNavigationRail()`.
pub fn should_expand_rail_for(width: f32) -> bool {
    width >= EXPAND_RAIL_WIDTH
}

/// Reactive wide-screen query backed by `nsh_core::prelude::window()`.
pub fn is_wide_screen() -> bool {
    let size = window();
    is_wide_viewport(size.width.0, size.height.0)
}

/// Reactive NavigationRail expansion query backed by `nsh_core::prelude::window()`.
pub fn should_expand_navigation_rail() -> bool {
    should_expand_rail_for(window().width.0)
}

/// Official `IconPage.kt` responsive grid column count: `((width - 24) / 80).clamp(3, 8)`.
pub fn responsive_icon_columns(width: f32) -> usize {
    (((width - 24.0) / 80.0).floor() as i32).clamp(3, 8) as usize
}

/// Responsive dialog max width clamped safely inside the current viewport.
pub fn responsive_dialog_max_width(preferred_max: f32, outside_margin: f32) -> Points {
    let w = window().width.0;
    if w <= 1.0 {
        return px(preferred_max);
    }
    px((w - outside_margin * 2.0).max(220.0).min(preferred_max))
}
