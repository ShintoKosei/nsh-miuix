//! Typography helpers aligned with Miuix `TextStyles.kt` and NSH font weights.

use nsh_core::{
    geometry::{Points, px},
    prelude::*,
};

/// Pure bundled MiSans family name registered via `r.assets(assets!())` in `src/lib.rs`
/// (4 static full Simplified Chinese + Latin weights: `MiSans-{Regular,Medium,Demibold,Bold}.woff2`,
/// without duplicating proc-macro WOFF2 Brotli decompression in this module).
pub const MISANS_FAMILY: &str = "MiSans";

/// Returns the pure bundled Miuix font family (`"MiSans"`) with zero system fallbacks.
pub fn miuix_font_family() -> SharedString {
    SharedString::from(MISANS_FAMILY)
}

/// Returns the pure bundled Miuix font family (`"MiSans"`) for native `<Input>` controls
/// (`TextField`, `SearchBar`, `ColorPalette`, `ColorPicker`) backed by the 4 static WOFF2 weights.
pub fn miuix_input_font_family() -> SharedString {
    SharedString::from(MISANS_FAMILY)
}

use super::size::Size;
use crate::theme::{
    Theme, Token, kind,
    semantic::{
        FONT_SIZE_LG, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, FONT_WEIGHT_BOLD,
        FONT_WEIGHT_MEDIUM, FONT_WEIGHT_SEMIBOLD,
    },
};

/// Control text size token for `size`.
pub fn font_size_token(size: Size) -> Token<kind::Length> {
    size.pick(FONT_SIZE_XS, FONT_SIZE_SM, FONT_SIZE_MD, FONT_SIZE_LG)
}

/// Pairs a readable line height with `font_size`.
pub fn line_height(font_size: Points) -> Points {
    let f = f32::from(font_size);
    let lh = if f <= 18.0 {
        (f * 1.35).round().max(f + 4.0)
    } else {
        (f * 1.25).round()
    };
    px(lh)
}

/// Medium font weight (`500`).
pub fn medium(t: Theme) -> FontWeight {
    weight(t.number(FONT_WEIGHT_MEDIUM))
}

/// Semibold font weight (`600`).
pub fn semibold(t: Theme) -> FontWeight {
    weight(t.number(FONT_WEIGHT_SEMIBOLD))
}

/// Bold font weight (`700`, used by Miuix `subtitle` / `SmallTitle`).
pub fn bold(t: Theme) -> FontWeight {
    weight(t.number(FONT_WEIGHT_BOLD))
}

/// Converts a numeric weight token into an NSH [`FontWeight`].
pub fn weight(n: f32) -> FontWeight {
    FontWeight(n.round().clamp(1.0, 1000.0) as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn misans_family_uses_pure_bundled_name_with_zero_system_fallback() {
        assert_eq!(MISANS_FAMILY, "MiSans");
        assert_eq!(miuix_font_family().as_str(), "MiSans");
        assert_eq!(miuix_input_font_family().as_str(), "MiSans");
    }
}
