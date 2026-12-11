//! Unified control size scale (`xs`, `sm`, `md`, `lg`) with pointer and touch metrics.

use nsh_core::{
    element::is_desktop,
    geometry::{Points, px},
    prelude::*,
};

use crate::theme::{
    Theme, Token, kind,
    semantic::{
        CONTROL_HEIGHT_LG, CONTROL_HEIGHT_MD, CONTROL_HEIGHT_SM, CONTROL_HEIGHT_TOUCH_LG,
        CONTROL_HEIGHT_TOUCH_MD, CONTROL_HEIGHT_TOUCH_SM, CONTROL_HEIGHT_TOUCH_XS,
        CONTROL_HEIGHT_XS, TOUCH_TARGET,
    },
};

/// Control size scale shared across `nsh-miuix` controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum Size {
    /// Extra-small compact size.
    Xs,
    /// Small size.
    Sm,
    /// Default medium size.
    #[default]
    Md,
    /// Large prominent size.
    Lg,
}

impl Size {
    /// Selects one of four values by size.
    pub fn pick<T>(self, xs: T, sm: T, md: T, lg: T) -> T {
        match self {
            Size::Xs => xs,
            Size::Sm => sm,
            Size::Md => md,
            Size::Lg => lg,
        }
    }

    /// Lowercase size name (`"xs"`, `"sm"`, `"md"`, or `"lg"`).
    pub fn as_str(self) -> &'static str {
        self.pick("xs", "sm", "md", "lg")
    }
}

nsh_core::static_reactive!(Size: Size);

/// Whether the current device uses a pointer (desktop / desktop web).
pub fn pointer() -> bool {
    is_desktop()
}

/// Resolves the appropriate control height token for `size` on the current device.
pub fn control_height_token(size: Size) -> Token<kind::Length> {
    if pointer() {
        size.pick(
            CONTROL_HEIGHT_XS,
            CONTROL_HEIGHT_SM,
            CONTROL_HEIGHT_MD,
            CONTROL_HEIGHT_LG,
        )
    } else {
        size.pick(
            CONTROL_HEIGHT_TOUCH_XS,
            CONTROL_HEIGHT_TOUCH_SM,
            CONTROL_HEIGHT_TOUCH_MD,
            CONTROL_HEIGHT_TOUCH_LG,
        )
    }
}

/// Returns extra hit slop on touch screens so controls shorter than `touch-target`
/// still meet the 44pt minimum touch area.
pub fn hit_slop(t: Theme, height: Points) -> EdgeInsets {
    if pointer() {
        return EdgeInsets::default();
    }
    let target = t.length(TOUCH_TARGET);
    let slop = ((target - height) / 2.0).max(px(0.0));
    EdgeInsets::from(f32::from(slop))
}

/// Returns asymmetric touch hit slop (`[top, right, bottom, left]`) scaled by
/// `Theme::scale_factor()` so adjacent small controls reach the 44pt minimum
/// touch area on open sides while keeping inward expansion `<= half_gap`.
pub fn hit_slop_edges(
    t: Theme,
    top: Points,
    right: Points,
    bottom: Points,
    left: Points,
) -> EdgeInsets {
    if pointer() {
        return EdgeInsets::default();
    }
    let s = t.scale_factor();
    EdgeInsets {
        top: px((top.0 * s).max(0.0)),
        right: px((right.0 * s).max(0.0)),
        bottom: px((bottom.0 * s).max(0.0)),
        left: px((left.0 * s).max(0.0)),
    }
}
