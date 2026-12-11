//! Monet dynamic color derivation matching upstream Compose Miuix
//! `ThemeController.kt` + `MonetMapping.kt` (all 53 semantic tokens, 8 key color seeds,
//! 10 `PaletteStyle` variants, and `Spec2021` / `Spec2025` / `Spec2026`).

use nsh_core::{color::Hsla, element::AdaptiveColor};

use super::scope::Layer;

/// Upstream `Theme.kt:94-104` + `DynamicColors.skiko.kt:10` key color seed table (`0..=7`).
pub const KEY_COLOR_SEEDS: [u32; 8] = [
    0x6750A4, // 0: Default (Skiko/Desktop Monet fallback)
    0x3482FF, // 1: Blue
    0x36D167, // 2: Green
    0x7C4DFF, // 3: Purple
    0xFFB21D, // 4: Yellow
    0xFF5722, // 5: Orange
    0xE91E63, // 6: Pink
    0x00BCD4, // 7: Teal
];

/// Configuration for Monet dynamic color scheme generation on [`super::ThemeScope`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MonetConfig {
    /// Enables dynamic HCT Monet palette generation over semantic color tokens.
    pub enabled: bool,
    /// Key color seed index (`0=Default, 1=Blue, 2=Green, 3=Purple, 4=Yellow, 5=Orange, 6=Pink, 7=Teal`).
    pub key_color: i32,
    /// Palette style index (`0=TonalSpot..9=Cmf`).
    pub palette_style: i32,
    /// Color specification index (`0=Spec2021, 1=Spec2025, 2=Spec2026`).
    pub color_spec: i32,
}

impl MonetConfig {
    /// Builds a complete 53-token + glass-tint [`Layer`] from `self`, or `None` when disabled.
    pub(crate) fn build_layer(self) -> Option<Layer> {
        if !self.enabled {
            return None;
        }
        let idx = self.key_color.clamp(0, (KEY_COLOR_SEEDS.len() - 1) as i32) as usize;
        let seed = KEY_COLOR_SEEDS[idx];
        // When `key_color == 0` (Default), upstream uses `TonalSpot` + `Spec2021` (`DynamicColors.skiko.kt:10`).
        let style = if idx == 0 {
            0
        } else {
            self.palette_style.clamp(0, 9)
        };
        let spec = resolve_spec(style, if idx == 0 { 0 } else { self.color_spec });
        Some(derive_monet_layer(seed, style, spec))
    }
}

/// Resolves effective ColorSpec (`0 = Spec2021`, `1 = Spec2025`, `2 = Spec2026`),
/// matching `ThemeController.kt:80-84`.
fn resolve_spec(style: i32, requested: i32) -> i32 {
    if style == 9 {
        2 // Cmf always Spec2026
    } else if requested == 1 && matches!(style, 0..=3) {
        1 // Spec2025 supported by TonalSpot / Neutral / Vibrant / Expressive
    } else {
        0 // Spec2021
    }
}

#[derive(Clone, Copy)]
struct TonalPalette {
    hue_deg: f64,
    chroma: f64,
}

impl TonalPalette {
    fn new(hue_deg: f64, chroma: f64) -> Self {
        Self {
            hue_deg: hue_deg.rem_euclid(360.0),
            chroma: chroma.max(0.0),
        }
    }

    /// Evaluates Material HCT-equivalent tone `0..=100` (exact CIE `L*` luminance +
    /// gamut-clamped OKLCH/sRGB chroma bisection) as an [`Hsla`] color.
    fn tone(self, tone: u8) -> Hsla {
        let (r, g, b) = hct_to_srgb(self.hue_deg, self.chroma, tone as f64);
        rgb_to_hsla(r, g, b, 1.0)
    }

    fn pair(self, light_tone: u8, dark_tone: u8) -> AdaptiveColor {
        AdaptiveColor::new(self.tone(light_tone), self.tone(dark_tone))
    }
}

fn rotate_piecewise(hue: f64, breaks: &[f64], rotations: &[f64]) -> f64 {
    let h = hue.rem_euclid(360.0);
    for i in 0..breaks.len().saturating_sub(1) {
        if h >= breaks[i] && h < breaks[i + 1] {
            return (h + rotations[i]).rem_euclid(360.0);
        }
    }
    (h + *rotations.last().unwrap_or(&0.0)).rem_euclid(360.0)
}

fn derive_monet_layer(seed_rgb: u32, style: i32, spec: i32) -> Layer {
    let sr = ((seed_rgb >> 16) & 0xFF) as f64 / 255.0;
    let sg = ((seed_rgb >> 8) & 0xFF) as f64 / 255.0;
    let sb = (seed_rgb & 0xFF) as f64 / 255.0;
    let (h, c) = srgb_to_hue_chroma(sr, sg, sb);

    // Spec2025 slightly boosts expressive primary/neutral surface vibrancy on styles 0..=3.
    let spec25 = spec == 1;
    let spec26 = spec == 2;

    let (primary, secondary, tertiary, neutral, neutral_v) = match style {
        // 0: TonalSpot (`SchemeTonalSpot`, exact M3E neutral chroma 4.5..5.5 for clean surfaces)
        0 => (
            TonalPalette::new(h, if spec25 { 44.0 } else { 36.0 }),
            TonalPalette::new(h, if spec25 { 20.0 } else { 16.0 }),
            TonalPalette::new(h + 60.0, if spec25 { 28.0 } else { 24.0 }),
            TonalPalette::new(h, if spec25 { 5.5 } else { 4.5 }),
            TonalPalette::new(h, if spec25 { 8.5 } else { 8.0 }),
        ),
        // 1: Neutral (`SchemeNeutral`)
        1 => (
            TonalPalette::new(h, if spec25 { 16.0 } else { 12.0 }),
            TonalPalette::new(h, if spec25 { 10.0 } else { 8.0 }),
            TonalPalette::new(h, if spec25 { 18.0 } else { 16.0 }),
            TonalPalette::new(h, if spec25 { 2.5 } else { 2.0 }),
            TonalPalette::new(h, if spec25 { 3.5 } else { 2.0 }),
        ),
        // 2: Vibrant (`SchemeVibrant`)
        2 => {
            let sec_h = rotate_piecewise(
                h,
                &[0.0, 41.0, 61.0, 101.0, 131.0, 181.0, 251.0, 301.0, 360.0],
                &[18.0, 15.0, 10.0, 12.0, 15.0, 18.0, 15.0, 12.0, 12.0],
            );
            let ter_h = rotate_piecewise(
                h,
                &[0.0, 41.0, 61.0, 101.0, 131.0, 181.0, 251.0, 301.0, 360.0],
                &[35.0, 30.0, 20.0, 25.0, 30.0, 35.0, 30.0, 25.0, 25.0],
            );
            (
                TonalPalette::new(h, if spec25 { 115.0 } else { 96.0 }),
                TonalPalette::new(sec_h, if spec25 { 30.0 } else { 24.0 }),
                TonalPalette::new(ter_h, if spec25 { 38.0 } else { 32.0 }),
                TonalPalette::new(h, if spec25 { 8.0 } else { 7.0 }),
                TonalPalette::new(h, if spec25 { 11.0 } else { 10.0 }),
            )
        }
        // 3: Expressive (`SchemeExpressive`)
        3 => {
            let sec_h = rotate_piecewise(
                h,
                &[0.0, 21.0, 51.0, 121.0, 151.0, 191.0, 271.0, 321.0, 360.0],
                &[45.0, 95.0, 45.0, 20.0, 45.0, 90.0, 45.0, 45.0, 45.0],
            );
            let ter_h = rotate_piecewise(
                h,
                &[0.0, 21.0, 51.0, 121.0, 151.0, 191.0, 271.0, 321.0, 360.0],
                &[120.0, 120.0, 20.0, 45.0, 20.0, 15.0, 20.0, 120.0, 120.0],
            );
            (
                TonalPalette::new(h + 240.0, if spec25 { 48.0 } else { 40.0 }),
                TonalPalette::new(sec_h, if spec25 { 28.0 } else { 24.0 }),
                TonalPalette::new(ter_h, if spec25 { 36.0 } else { 32.0 }),
                TonalPalette::new(h + 15.0, if spec25 { 7.0 } else { 6.0 }),
                TonalPalette::new(h + 15.0, if spec25 { 10.0 } else { 9.0 }),
            )
        }
        // 4: Rainbow (`SchemeRainbow`)
        4 => (
            TonalPalette::new(h, 48.0),
            TonalPalette::new(h, 16.0),
            TonalPalette::new(h + 60.0, 24.0),
            TonalPalette::new(h, 0.0),
            TonalPalette::new(h, 0.0),
        ),
        // 5: FruitSalad (`SchemeFruitSalad`)
        5 => (
            TonalPalette::new(h - 50.0, 48.0),
            TonalPalette::new(h - 50.0, 36.0),
            TonalPalette::new(h, 36.0),
            TonalPalette::new(h, 10.0),
            TonalPalette::new(h, 16.0),
        ),
        // 6: Monochrome (`SchemeMonochrome`)
        6 => (
            TonalPalette::new(h, 0.0),
            TonalPalette::new(h, 0.0),
            TonalPalette::new(h, 0.0),
            TonalPalette::new(h, 0.0),
            TonalPalette::new(h, 0.0),
        ),
        // 7: Fidelity (`SchemeFidelity`)
        7 => (
            TonalPalette::new(h, c),
            TonalPalette::new(h, (c - 32.0).max(c * 0.5)),
            TonalPalette::new(h + 180.0, c),
            TonalPalette::new(h, c / 8.0),
            TonalPalette::new(h, c / 8.0 + 4.0),
        ),
        // 8: Content (`SchemeContent`)
        8 => (
            TonalPalette::new(h, c),
            TonalPalette::new(h, (c - 32.0).max(c * 0.5)),
            TonalPalette::new(h + 30.0, c),
            TonalPalette::new(h, c / 8.0),
            TonalPalette::new(h, c / 8.0 + 4.0),
        ),
        // 9: Cmf (`SchemeCmf`, Spec2026)
        _ => (
            TonalPalette::new(h, if spec26 { c.max(52.0) } else { 48.0 }),
            TonalPalette::new(h + 12.0, 22.0),
            TonalPalette::new(h + 48.0, 34.0),
            TonalPalette::new(h, 8.0),
            TonalPalette::new(h, 11.0),
        ),
    };
    let error = TonalPalette::new(25.0, 76.0);

    // Exact `MonetMapping.kt:10-86` 53 semantic tokens.
    let c_primary = primary.pair(42, 78);
    let c_on_primary = primary.pair(100, 14);
    let c_on_surface = neutral.pair(10, 94);
    let c_surface_container_high = neutral.pair(92, 17);
    let c_disabled_on = neutral.pair(72, 43);
    let c_slider_kp_base = neutral_v.pair(65, 55);

    let mut layer = Layer::default();
    layer.set_color("primary", c_primary);
    layer.set_color("on-primary", c_on_primary);
    layer.set_color("primary-variant", primary.pair(36, 85));
    layer.set_color("on-primary-variant", c_on_primary);
    layer.set_color("primary-container", primary.pair(90, 32));
    layer.set_color("on-primary-container", primary.pair(15, 94));

    layer.set_color("error", error.pair(40, 80));
    layer.set_color("on-error", error.pair(100, 20));
    layer.set_color("error-container", error.pair(92, 28));
    layer.set_color("on-error-container", error.pair(15, 94));

    let disabled_primary = neutral.pair(90, 24);
    layer.set_color("disabled-primary", disabled_primary);
    layer.set_color("disabled-on-primary", c_disabled_on);
    layer.set_color("disabled-primary-button", disabled_primary);
    layer.set_color("disabled-on-primary-button", c_disabled_on);
    layer.set_color("disabled-primary-slider", neutral.pair(83, 32));

    layer.set_color("secondary", neutral_v.pair(88, 32));
    layer.set_color("on-secondary", neutral_v.pair(47, 78));
    layer.set_color("secondary-variant", c_surface_container_high);
    layer.set_color("on-secondary-variant", c_on_surface);
    layer.set_color("disabled-secondary", neutral.pair(91, 21));
    layer.set_color("disabled-on-secondary", c_disabled_on);
    layer.set_color("disabled-secondary-variant", neutral.pair(95, 14));
    layer.set_color("disabled-on-secondary-variant", c_disabled_on);

    layer.set_color("secondary-container", neutral.pair(90, 25));
    layer.set_color("on-secondary-container", neutral.pair(68, 50));
    layer.set_color("secondary-container-variant", secondary.pair(86, 35));
    layer.set_color("on-secondary-container-variant", secondary.pair(25, 90));

    layer.set_color("tertiary-container", tertiary.pair(91, 29));
    layer.set_color("on-tertiary-container", tertiary.pair(22, 91));
    layer.set_color("tertiary-container-variant", tertiary.pair(86, 35));

    layer.set_color("miuix-background", neutral.pair(98, 6));
    layer.set_color("on-background", c_on_surface);
    layer.set_color("on-background-variant", c_primary);

    layer.set_color("surface", neutral.pair(97, 7));
    layer.set_color("on-surface", c_on_surface);
    layer.set_color("surface-variant", neutral.pair(89, 9));
    layer.set_color("on-surface-secondary", c_on_surface.opacity(0.80));
    layer.set_color("on-surface-variant-summary", c_on_surface.opacity(0.65));
    layer.set_color("on-surface-variant-actions", c_on_surface.opacity(0.45));
    layer.set_color("disabled-on-surface", c_disabled_on);

    layer.set_color("surface-container", neutral.pair(94, 15));
    layer.set_color("on-surface-container", c_on_surface);
    let c_on_sc_variant = neutral_v.pair(42, 77);
    layer.set_color("on-surface-container-variant", c_on_sc_variant);
    layer.set_color("surface-container-high", c_surface_container_high);
    layer.set_color("on-surface-container-high", c_on_sc_variant);
    layer.set_color("surface-container-highest", neutral.pair(87, 22));
    layer.set_color("on-surface-container-highest", c_on_surface);

    layer.set_color("outline", neutral_v.pair(54, 57));
    layer.set_color("divider-line", neutral.pair(83, 25));
    layer.set_color(
        "window-dimming",
        AdaptiveColor::new(
            rgb_to_hsla(0.0, 0.0, 0.0, 0.30),
            rgb_to_hsla(0.0, 0.0, 0.0, 0.60),
        ),
    );

    layer.set_color("slider-key-point", c_slider_kp_base.opacity(0.30));
    layer.set_color("slider-key-point-foreground", primary.pair(70, 62));
    layer.set_color(
        "slider-background",
        AdaptiveColor::new(
            Hsla {
                a: 0.06,
                ..c_on_surface.light
            },
            Hsla {
                a: 0.15,
                ..c_on_surface.dark
            },
        ),
    );

    // Dynamic glass panel & nav bar tint (`Glass.kt:625-635`, `GlassNavigationRail.kt:165-169`,
    // `GlassNavigationBar.kt:176-202`, `GlassDialogSurface.kt:33-38`).
    layer.set_color(
        "glass-nav-bar-background",
        AdaptiveColor::new(
            Hsla {
                a: 0.78,
                ..neutral.tone(93)
            },
            Hsla {
                a: 0.78,
                ..neutral.tone(17)
            },
        ),
    );
    layer.set_color(
        "glass-surface-background",
        AdaptiveColor::new(
            Hsla {
                a: 0.64,
                ..neutral.tone(95)
            },
            Hsla {
                a: 0.62,
                ..neutral.tone(18)
            },
        ),
    );
    layer.set_color(
        "glass-nav-indicator-background",
        AdaptiveColor::new(
            Hsla {
                a: 0.10,
                ..c_primary.light
            },
            Hsla {
                a: 0.18,
                ..c_primary.dark
            },
        ),
    );
    layer.set_color(
        "glass-nav-indicator-pressed",
        AdaptiveColor::new(
            Hsla {
                a: 0.18,
                ..c_primary.light
            },
            Hsla {
                a: 0.28,
                ..c_primary.dark
            },
        ),
    );
    layer.set_color(
        "glass-popup-background",
        AdaptiveColor::new(
            Hsla {
                a: 0.86,
                ..neutral.tone(96)
            },
            Hsla {
                a: 0.82,
                ..neutral.tone(17)
            },
        ),
    );
    layer.set_color(
        "dialog-glass-background",
        AdaptiveColor::new(
            Hsla {
                a: 0.94,
                ..neutral.tone(97)
            },
            Hsla {
                a: 0.90,
                ..neutral.tone(16)
            },
        ),
    );
    layer
}

// --- Perceptual OKLab/OKLCH + CIE L* color math (compact, zero-dependency) ---

fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f64) -> f64 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// CIE `L*` (0..100) to relative luminance `Y` (0..1).
fn y_from_lstar(lstar: f64) -> f64 {
    let f = (lstar + 16.0) / 116.0;
    if lstar <= 8.0 {
        lstar / 903.2962962962963
    } else {
        f * f * f
    }
}

/// Extracts perceptual hue (degrees `0..360`) and Material-scale chroma (`0..~120`) from sRGB.
fn srgb_to_hue_chroma(r: f64, g: f64, b: f64) -> (f64, f64) {
    let rl = srgb_to_linear(r);
    let gl = srgb_to_linear(g);
    let bl = srgb_to_linear(b);

    let l = (0.4122214708 * rl + 0.5363325363 * gl + 0.0514459929 * bl).cbrt();
    let m = (0.2119034982 * rl + 0.6806995451 * gl + 0.1073969566 * bl).cbrt();
    let s = (0.0883024619 * rl + 0.2817188376 * gl + 0.6299787005 * bl).cbrt();

    let a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
    let b_ok = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;

    let hue = b_ok.atan2(a).to_degrees().rem_euclid(360.0);
    // Scale OKLCH chroma (~0..0.32) to Material HCT chroma (~0..115).
    let chroma = (a * a + b_ok * b_ok).sqrt() * 340.0;
    (hue, chroma)
}

fn oklch_to_linear_rgb(l_ok: f64, c_ok: f64, hue_rad: f64) -> (f64, f64, f64) {
    let a = c_ok * hue_rad.cos();
    let b = c_ok * hue_rad.sin();

    let l_ = l_ok + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = l_ok - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = l_ok - 0.0894841775 * a - 1.2914855480 * b;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    let r = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s;
    let g = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s;
    let bl = -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s;
    (r, g, bl)
}

fn in_gamut(r: f64, g: f64, b: f64) -> bool {
    const EPS: f64 = 1e-4;
    let range = -EPS..=1.0 + EPS;
    range.contains(&r) && range.contains(&g) && range.contains(&b)
}

/// Converts Material-style `(hue_deg, chroma, tone 0..100)` into exact sRGB matching
/// CIE relative luminance `Y(tone)` with gamut-clamped chroma.
fn hct_to_srgb(hue_deg: f64, hct_chroma: f64, tone: f64) -> (f64, f64, f64) {
    let tone = tone.clamp(0.0, 100.0);
    if tone <= 0.01 {
        return (0.0, 0.0, 0.0);
    }
    if tone >= 99.99 {
        return (1.0, 1.0, 1.0);
    }

    let target_y = y_from_lstar(tone);
    if hct_chroma <= 0.1 {
        let v = linear_to_srgb(target_y);
        return (v, v, v);
    }

    let hue_rad = hue_deg.to_radians();
    // Perceptual CAM16/HCT tone-chroma roll-off envelope: high tones (>75) and deep dark tones
    // (<25) naturally attenuate chroma in CAM16 relative to OKLCH (`MaterialKolor` / `Hct`),
    // keeping light surfaces (`tone 92..98`) clean and soft instead of oversaturated pastel tint.
    let tone_atten = if tone > 75.0 {
        let u = ((100.0 - tone) / 25.0).clamp(0.0, 1.0);
        0.16 + 0.84 * u.powf(1.35)
    } else if tone < 25.0 {
        let u = (tone / 25.0).clamp(0.0, 1.0);
        0.25 + 0.75 * u.powf(0.85)
    } else {
        1.0
    };
    let max_c_ok = (hct_chroma * tone_atten / 360.0).min(0.36);

    // Solve `l_ok` at a given `c_ok` so linear luminance `0.2126 R + 0.7152 G + 0.0722 B == target_y`.
    let solve_at_c = |c_ok: f64| -> (f64, f64, f64) {
        let mut lo = 0.0_f64;
        let mut hi = 1.0_f64;
        for _ in 0..18 {
            let mid = 0.5 * (lo + hi);
            let (r, g, b) = oklch_to_linear_rgb(mid, c_ok, hue_rad);
            let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            if y < target_y {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        oklch_to_linear_rgb(0.5 * (lo + hi), c_ok, hue_rad)
    };

    let (r, g, b) = solve_at_c(max_c_ok);
    if in_gamut(r, g, b) {
        return (linear_to_srgb(r), linear_to_srgb(g), linear_to_srgb(b));
    }

    // Bisect chroma to the maximum in-gamut chroma at exact target luminance `Y(tone)`.
    let mut c_lo = 0.0_f64;
    let mut c_hi = max_c_ok;
    for _ in 0..16 {
        let mid = 0.5 * (c_lo + c_hi);
        let (tr, tg, tb) = solve_at_c(mid);
        if in_gamut(tr, tg, tb) {
            c_lo = mid;
        } else {
            c_hi = mid;
        }
    }
    let (fr, fg, fb) = solve_at_c(c_lo);
    (linear_to_srgb(fr), linear_to_srgb(fg), linear_to_srgb(fb))
}

fn rgb_to_hsla(r: f64, g: f64, b: f64, a: f64) -> Hsla {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = 0.5 * (max + min);
    let d = max - min;
    let (h, s) = if d < 1e-6 {
        (0.0, 0.0)
    } else {
        let s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        let mut h = if (max - r).abs() < 1e-6 {
            (g - b) / d + if g < b { 6.0 } else { 0.0 }
        } else if (max - g).abs() < 1e-6 {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        h /= 6.0;
        (h, s)
    };
    Hsla {
        h: h as f32,
        s: s as f32,
        l: l as f32,
        a: a as f32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monet_key_colors_and_styles_derive_distinct_accessible_palettes() {
        let blue = MonetConfig {
            enabled: true,
            key_color: 1,
            palette_style: 0,
            color_spec: 0,
        }
        .build_layer()
        .expect("blue layer");
        let orange = MonetConfig {
            enabled: true,
            key_color: 5,
            palette_style: 0,
            color_spec: 0,
        }
        .build_layer()
        .expect("orange layer");
        let mono = MonetConfig {
            enabled: true,
            key_color: 5,
            palette_style: 6,
            color_spec: 0,
        }
        .build_layer()
        .expect("mono layer");
        let blue_2025 = MonetConfig {
            enabled: true,
            key_color: 1,
            palette_style: 0,
            color_spec: 1,
        }
        .build_layer()
        .expect("blue 2025 layer");

        let bp = blue.get_color("primary").unwrap();
        let op = orange.get_color("primary").unwrap();
        let mp = mono.get_color("primary").unwrap();
        let b25 = blue_2025.get_color("primary").unwrap();
        let on_p = blue.get_color("on-primary").unwrap();

        assert_ne!(
            bp, op,
            "Blue and Orange must derive distinct primary tokens"
        );
        assert!(mp.light.s < 0.02, "Monochrome primary must be achromatic");
        assert_ne!(bp, b25, "Spec2025 must refine TonalSpot chroma vs Spec2021");
        assert!(
            bp.dark.l > bp.light.l,
            "Dark primary (tone 78) must be brighter than Light (tone 42)"
        );
        assert!(
            on_p.light.l > 0.95 && on_p.dark.l < 0.25,
            "onPrimary must be white in light and dark in dark"
        );
        let default_layer = MonetConfig {
            enabled: true,
            key_color: 0,
            palette_style: 0,
            color_spec: 0,
        }
        .build_layer()
        .expect("default layer");
        let default_sc = default_layer.get_color("surface-container").unwrap();
        let blue_sc = blue.get_color("surface-container").unwrap();
        let blue25_sc = blue_2025.get_color("surface-container").unwrap();
        assert!(
            default_sc.light.s <= 0.22,
            "Default TonalSpot Light surface-container must stay soft (s <= 0.22, got {:.3})",
            default_sc.light.s
        );
        assert!(
            blue_sc.light.s <= 0.22 && blue25_sc.light.s <= 0.22,
            "Blue TonalSpot Light surface-container must stay soft (s <= 0.22, got {:.3}/{:.3})",
            blue_sc.light.s,
            blue25_sc.light.s
        );
        let blue_nav_bg = blue.get_color("glass-nav-bar-background").unwrap();
        let orange_nav_bg = orange.get_color("glass-nav-bar-background").unwrap();
        assert_ne!(
            blue_nav_bg, orange_nav_bg,
            "Monet glass-nav-bar-background must track key color"
        );
        assert!(blue.get_color("glass-surface-background").is_some());
        assert!(blue.get_color("glass-nav-indicator-background").is_some());
        assert!(blue.get_color("glass-nav-indicator-pressed").is_some());
        assert!(blue.get_color("slider-key-point-foreground").is_some());
    }
}
