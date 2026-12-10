//! Seed tokens: the global knobs that scale radii, spacing, typography,
//! control heights, and motion across all `nsh-miuix` components.

use crate::tokens;

tokens! {
    /// Miuix base corner radius (`16px` for cards, buttons, inputs, dialogs).
    RADIUS: Length = "radius" => |t| t.px(16.0),
    /// Base spacing unit (`4px`, matching Tailwind 4 `--spacing`).
    SPACING: Length = "spacing" => |t| t.px(4.0),
    /// Base body text size (`16px`, matching Miuix `body1`).
    FONT_SIZE: Length = "font-size" => |t| t.px(16.0),
    /// Medium control height on pointer/desktop devices (`42px`, aligned with `compose-miuix-ui/miuix` min-height 40–44px).
    CONTROL_HEIGHT: Length = "control-height" => |t| t.px(42.0),
    /// Medium control height on touch devices (`48px`, HyperOS touch ergonomics).
    CONTROL_HEIGHT_TOUCH: Length = "control-height-touch" => |t| t.px(48.0),
    /// Base transition duration in milliseconds (`180ms`).
    DURATION: Number = "duration" => |t| t.value(180.0),
}
