//! `ColorPalette`: Miuix 2D hue × lightness grid palette (`ColorPalette.kt`),
//! checkerboard Alpha capsule slider (`ColorPicker.kt`), and optional synced
//! `HEX: #` input + circular live color preview.

use nsh_core::{
    TouchEvent,
    element::{ImageSrc, Painter, input as host_input},
    prelude::*,
};

use crate::{
    components::nav_transition::HorizontalLockGuard,
    foundation::{
        motion,
        typography::{line_height, miuix_input_font_family},
    },
    theme::{
        semantic::{
            CHECKERBOARD_DARK, CHECKERBOARD_LIGHT, ON_PRIMARY, ON_SURFACE, ON_SURFACE_CONTAINER,
            OUTLINE, PRIMARY, RADIUS_FULL, RADIUS_LG, SECONDARY_CONTAINER, TEXT_BODY1,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// ColorPalette 2D grid height (`180px`, exact `ColorPalette.kt`).
    COLOR_PALETTE_HEIGHT: Length = "color-palette-height" => |t| t.px(180.0),
    /// ColorPalette grid corner radius (`16px`, exact `ColorPalette.kt`).
    COLOR_PALETTE_RADIUS: Length = "color-palette-radius" => |t| t.length(RADIUS_LG),
    /// ColorPalette alpha slider height (`26px`, exact `ColorPicker.kt`).
    COLOR_PALETTE_SLIDER_HEIGHT: Length = "color-palette-slider-height" => |t| t.px(26.0),
    /// Selection ring stroke color (`on-primary`, crisp white).
    COLOR_PALETTE_RING: Color = "color-palette-ring" => |t| t.color(ON_PRIMARY),
    /// Selection ring ambient glow shadow (`rgba(0, 0, 0, 0.25)`, exact `ColorPalette.kt`).
    COLOR_PALETTE_RING_SHADOW: Color = "color-palette-ring-shadow" => |t| t.css("rgba(0, 0, 0, 0.25)"),
    /// Alpha slider outer hairline border (`outline`).
    COLOR_PALETTE_SLIDER_BORDER: Color = "color-palette-slider-border" => |t| t.color(OUTLINE),
}

const DEFAULT_S_7: [f32; 7] = [0.10, 0.35, 0.70, 1.00, 1.00, 1.00, 1.00];
const DEFAULT_V_7: [f32; 7] = [1.00, 1.00, 1.00, 0.85, 0.65, 0.45, 0.20];

/// Capsule color slider thumb diameter (`20px`, exact `ColorPicker.kt`).
pub const COLOR_SLIDER_THUMB_SIZE: f32 = 20.0;

/// Computes the horizontal center X of a Miuix capsule color slider thumb (`ColorPicker.kt:1680-1683`).
/// Keeps center X strictly within `[R, width - R]` (`R = height / 2`) so the circular ring
/// stays concentric inside the semicircular caps and never clips at `0%` or `100%`.
pub fn color_slider_thumb_center(value: f32, width: f32, height: f32) -> f32 {
    let r = height * 0.5;
    let effective_w = (width - height).max(0.0);
    r + value.clamp(0.0, 1.0) * effective_w
}

/// Inverse of [`color_slider_thumb_center`] (`ColorPicker.kt:1725-1736`):
/// maps local pointer X onto `[0.0, 1.0]` within the semicircular cap centers `[R, width - R]`.
pub fn color_slider_value_at(pointer_x: f32, width: f32, height: f32) -> f32 {
    let r = height * 0.5;
    let effective_w = (width - height).max(0.0);
    if effective_w <= 1e-4 {
        return 0.0;
    }
    ((pointer_x.clamp(r, width - r) - r) / effective_w).clamp(0.0, 1.0)
}

/// Computes `(diameter, stroke_width, glow_spread)` for the [`ColorPalette`] selection ring
/// scaled proportionally to `min(cell_w, cell_h).min(25.0)` (exact `ColorPalette.kt` v0.9.5-rc07:
/// `radius = 0.4`, `stroke = 0.24`, `glowSpread = 0.08`, reference swatch `25.dp`).
pub fn palette_indicator_metrics(cell_w: f32, cell_h: f32) -> (f32, f32, f32) {
    let swatch = cell_w.min(cell_h).max(0.0);
    let scale = swatch.min(25.0);
    (scale * 0.8, scale * 0.24, scale * 0.08)
}

/// Computes the compact responsive [`ColorPalette`] grid height for a given width,
/// clamping to `max_height` (`180px` default) per `ColorPalette.kt` v0.9.5-rc07.
pub fn palette_grid_height(width: f32, cols: usize, rows: usize, max_height: f32) -> f32 {
    if width <= 1.0 || cols == 0 || rows == 0 {
        return max_height;
    }
    let aspect = cols as f32 / rows as f32;
    (width / aspect).min(max_height).max(1.0)
}

/// Computes the `(s, v)` saturation/value ramp for row `row` out of `rows`,
/// matching `ColorPalette.kt` `buildRowSV`.
pub fn palette_row_sv(row: usize, rows: usize) -> (f32, f32) {
    if rows == 7 {
        return (DEFAULT_S_7[row], DEFAULT_V_7[row]);
    }
    if rows <= 1 {
        return (1.0, 1.0);
    }
    let t = row as f32 / (rows - 1) as f32;
    let top_bright_cut = (2.0 / (rows - 1) as f32).min(0.34);
    let s = (0.10 + 0.90 * (t / 0.35).clamp(0.0, 1.0)).clamp(0.0, 1.0);
    let v = if t <= top_bright_cut {
        1.0
    } else {
        let u = ((t - top_bright_cut) / (1.0 - top_bright_cut)).clamp(0.0, 1.0);
        1.0 + (0.20 - 1.0) * u
    };
    (s, v)
}

/// Computes the `(h, s, v)` tuple (`h in 0..360`, `s, v in 0..=1`) for cell `(row, col)`
/// matching `ColorPalette.kt`.
pub fn palette_cell_hsv(
    row: usize,
    col: usize,
    rows: usize,
    hue_columns: usize,
    include_gray: bool,
    gray_start: bool,
) -> (f32, f32, f32) {
    let hue_cols = hue_columns.max(1);
    let gray_col = if include_gray {
        if gray_start { Some(0) } else { Some(hue_cols) }
    } else {
        None
    };

    if Some(col) == gray_col {
        let v = if rows <= 1 {
            1.0
        } else {
            (1.0 - row as f32 / (rows - 1) as f32).clamp(0.0, 1.0)
        };
        return (0.0, 0.0, v);
    }

    let hue_idx = if gray_col == Some(0) {
        col.saturating_sub(1)
    } else {
        col
    }
    .min(hue_cols - 1);
    let h = ((hue_idx as f32) * (360.0 / hue_cols as f32)) % 360.0;
    let (s, v) = palette_row_sv(row.min(rows.saturating_sub(1)), rows);
    (h, s, v)
}

/// Converts HSV (`h in 0..360`, `s, v in 0..=1`) to `(r, g, b)` bytes.
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    (
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

/// Converts `(r, g, b)` bytes to `(h in 0..360, s in 0..=1, v in 0..=1)`.
pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = f32::from(r) / 255.0;
    let gf = f32::from(g) / 255.0;
    let bf = f32::from(b) / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;
    let h = if delta <= 1e-6 {
        0.0
    } else if (max - rf).abs() <= 1e-6 {
        60.0 * (((gf - bf) / delta).rem_euclid(6.0))
    } else if (max - gf).abs() <= 1e-6 {
        60.0 * ((bf - rf) / delta + 2.0)
    } else {
        60.0 * ((rf - gf) / delta + 4.0)
    };
    let s = if max <= 1e-6 { 0.0 } else { delta / max };
    (h.rem_euclid(360.0), s, max)
}

pub(crate) fn rgba_from_bytes(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    rgba((u32::from(r) << 24) | (u32::from(g) << 16) | (u32::from(b) << 8) | u32::from(a))
}

/// Parses `#RRGGBB`, `#RRGGBBAA`, `RRGGBB`, or `AARRGGBB` (when `argb_8 = true`)
/// into `(r, g, b, a)`.
pub fn parse_hex_rgba(input: &str, argb_8: bool) -> Option<(u8, u8, u8, u8)> {
    let s = input.trim().trim_start_matches('#');
    match s.len() {
        6 => {
            let v = u32::from_str_radix(s, 16).ok()?;
            Some((
                ((v >> 16) & 0xFF) as u8,
                ((v >> 8) & 0xFF) as u8,
                (v & 0xFF) as u8,
                255,
            ))
        }
        8 => {
            let v = u32::from_str_radix(s, 16).ok()?;
            if argb_8 {
                Some((
                    ((v >> 16) & 0xFF) as u8,
                    ((v >> 8) & 0xFF) as u8,
                    (v & 0xFF) as u8,
                    ((v >> 24) & 0xFF) as u8,
                ))
            } else {
                Some((
                    ((v >> 24) & 0xFF) as u8,
                    ((v >> 16) & 0xFF) as u8,
                    ((v >> 8) & 0xFF) as u8,
                    (v & 0xFF) as u8,
                ))
            }
        }
        _ => None,
    }
}

pub(crate) fn format_css_hex(r: u8, g: u8, b: u8, a: u8) -> SharedString {
    if a == 255 {
        SharedString::from(format!("#{r:02x}{g:02x}{b:02x}"))
    } else {
        SharedString::from(format!("#{r:02x}{g:02x}{b:02x}{a:02x}"))
    }
}

pub(crate) fn format_argb_upper(r: u8, g: u8, b: u8, a: u8) -> String {
    format!("{a:02X}{r:02X}{g:02X}{b:02X}")
}

/// Formats `RGBA: R, G, B, A` with float alpha `0.0..=1.0` (`ColorPickerSection.kt:64-70`).
pub(crate) fn format_rgba_readout(r: u8, g: u8, b: u8, a: u8) -> String {
    let af = ((f32::from(a) / 255.0) * 100.0).round() / 100.0;
    if (af - 1.0).abs() < 1e-4 {
        format!("RGBA: {r}, {g}, {b}, 1.0")
    } else if af.abs() < 1e-4 {
        format!("RGBA: {r}, {g}, {b}, 0.0")
    } else {
        let s = format!("{af:.2}");
        let trimmed = s.trim_end_matches('0');
        format!("RGBA: {r}, {g}, {b}, {trimmed}")
    }
}

fn nearest_cell(
    r: u8,
    g: u8,
    b: u8,
    rows: usize,
    hue_columns: usize,
    include_gray: bool,
    gray_start: bool,
) -> (usize, usize) {
    let (h, s, v) = rgb_to_hsv(r, g, b);
    let hue_cols = hue_columns.max(1);
    let total_cols = hue_cols + usize::from(include_gray);

    if include_gray && s < 0.05 {
        let gray_col = if gray_start { 0 } else { total_cols - 1 };
        let mut best_row = 0;
        let mut best_dist = f32::MAX;
        for row in 0..rows {
            let gv = if rows <= 1 {
                1.0
            } else {
                1.0 - row as f32 / (rows - 1) as f32
            };
            let d = (gv - v).abs();
            if d < best_dist {
                best_dist = d;
                best_row = row;
            }
        }
        return (best_row, gray_col);
    }

    let hue_idx = ((h / 360.0) * hue_cols as f32).round() as usize % hue_cols;
    let col = if include_gray && gray_start {
        hue_idx + 1
    } else {
        hue_idx
    };
    let mut best_row = 0;
    let mut best_dist = f32::MAX;
    for row in 0..rows {
        let (rs, rv) = palette_row_sv(row, rows);
        let d = (rs - s).powi(2) + (rv - v).powi(2);
        if d < best_dist {
            best_dist = d;
            best_row = row;
        }
    }
    (best_row, col)
}

pub(crate) fn checkerboard_src() -> ImageSrc {
    use std::fmt::Write as _;
    use std::sync::OnceLock;
    static SRC: OnceLock<ImageSrc> = OnceLock::new();
    SRC.get_or_init(|| {
        let mut d = String::with_capacity(4096);
        // Exact `ColorPicker.kt:1506`: 3dp checkerboard cells.
        let cell = 3;
        for row in 0..10 {
            let y = row * cell;
            for col in 0..128 {
                if (row + col) % 2 == 0 {
                    let x = col * cell;
                    let _ = write!(d, "M{x} {y}h{cell}v{cell}h-{cell}z");
                }
            }
        }
        let markup = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="384" height="30" viewBox="0 0 384 30" preserveAspectRatio="xMinYMin slice"><path d="{d}" fill="currentColor"/></svg>"#
        );
        ImageSrc::svg_markup(&markup)
    })
    .clone()
}

/// The props of [`ColorPalette`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorPaletteProps {
    /// Controlled CSS hex color (`"#3482ff"` or `"#3482ff80"`).
    pub value: Prop<Option<SharedString>>,
    /// Initial color when uncontrolled (`"#3482ff"` by default).
    #[prop(default = SharedString::from("#3482ff"))]
    pub default_value: Prop<SharedString>,
    /// Number of lightness rows (`7` by default, exact `ColorPalette.kt`).
    #[prop(default = 7)]
    pub rows: Prop<u32>,
    /// Number of hue columns (`12` by default, exact `ColorPalette.kt`).
    #[prop(default = 12)]
    pub hue_columns: Prop<u32>,
    /// Include the grayscale column (`true` by default).
    #[prop(default = true)]
    pub include_gray_column: Prop<bool>,
    /// Places the grayscale column on the left edge when `true`, or right edge when `false` (`ColorPalette.kt` default).
    #[prop(default)]
    pub gray_column_start: Prop<bool>,
    /// Shows the top color preview capsule (`false` by default, matching `ColorPickerSection.kt`).
    #[prop(default)]
    pub show_preview: Prop<bool>,
    /// Shows the checkerboard Alpha capsule slider (`true` by default).
    #[prop(default = true)]
    pub show_alpha: Prop<bool>,
    /// Shows the `HEX: #` input with a live circular swatch preview (`true` by default).
    #[prop(default = true)]
    pub show_hex: Prop<bool>,
    /// Shows the `RGBA: R, G, B, A` readout line above the grid (`false` by default).
    #[prop(default)]
    pub show_rgba: Prop<bool>,
    /// Disables all pointer and text interactions.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`ColorPalette`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorPaletteEvent {
    /// Emitted whenever the selected color or alpha changes (`#rrggbb` or `#rrggbbaa`).
    #[args(value)]
    Change(SharedString),
}

/// Miuix 2D grid color palette with white ring selection indicator, checkerboard
/// Alpha capsule slider, and optional synced HEX + circular preview.
#[component]
pub fn ColorPalette(props: ColorPaletteProps, cx: Scope<ColorPaletteEvent>) -> impl IntoElement {
    let t = theme();
    let rows = props.rows.get_untracked().clamp(2, 12) as usize;
    let hue_cols = props.hue_columns.get_untracked().clamp(3, 24) as usize;
    let include_gray = props.include_gray_column.get_untracked();
    let gray_start = props.gray_column_start.get_untracked();
    let total_cols = hue_cols + usize::from(include_gray);
    let disabled = props.disabled;

    let initial_str = props
        .value
        .get_untracked()
        .unwrap_or_else(|| props.default_value.get_untracked());
    let init_rgba = parse_hex_rgba(&initial_str, false).unwrap_or((52, 130, 255, 255));
    let init_cell = nearest_cell(
        init_rgba.0,
        init_rgba.1,
        init_rgba.2,
        rows,
        hue_cols,
        include_gray,
        gray_start,
    );

    let sel_rgb = signal((init_rgba.0, init_rgba.1, init_rgba.2));
    let sel_alpha = signal(f32::from(init_rgba.3) / 255.0_f32);
    let sel_cell = signal(init_cell);
    let hex_draft = signal(format_argb_upper(
        init_rgba.0,
        init_rgba.1,
        init_rgba.2,
        init_rgba.3,
    ));
    let hex_focused = signal(false);

    // Sync controlled `value` prop into internal visual state.
    let controlled_value = props.value;
    effect(move || {
        let ext = controlled_value.get();
        untracked(|| {
            if let Some(ext) = ext
                && let Some((r, g, b, a)) = parse_hex_rgba(&ext, false)
            {
                let cur_rgb = sel_rgb.get_untracked();
                let cur_a = (sel_alpha.get_untracked() * 255.0).round() as u8;
                if cur_rgb != (r, g, b) || cur_a != a {
                    sel_rgb.set((r, g, b));
                    sel_alpha.set(f32::from(a) / 255.0);
                    sel_cell.set(nearest_cell(
                        r,
                        g,
                        b,
                        rows,
                        hue_cols,
                        include_gray,
                        gray_start,
                    ));
                    if !hex_focused.get_untracked() {
                        hex_draft.set(format_argb_upper(r, g, b, a));
                    }
                }
            }
        });
    });

    let emit_color = move |r: u8, g: u8, b: u8, alpha_f: f32| {
        let a = (alpha_f.clamp(0.0, 1.0) * 255.0).round() as u8;
        sel_rgb.set((r, g, b));
        sel_alpha.set(f32::from(a) / 255.0);
        if !hex_focused.get_untracked() {
            hex_draft.set(format_argb_upper(r, g, b, a));
        }
        cx.emit(ColorPaletteEvent::Change(format_css_hex(r, g, b, a)));
    };

    let grid_w = signal(0.0_f32);
    let grid_h = signal(0.0_f32);

    let pick_at = move |x: f32, y: f32, dedup: bool| {
        if disabled.get_untracked() {
            return;
        }
        let w = grid_w.get_untracked().max(1.0);
        let h = grid_h.get_untracked().max(1.0);
        let col = ((x / w) * total_cols as f32)
            .floor()
            .clamp(0.0, (total_cols - 1) as f32) as usize;
        let row = ((y / h) * rows as f32)
            .floor()
            .clamp(0.0, (rows - 1) as f32) as usize;
        if dedup && sel_cell.get_untracked() == (row, col) {
            return;
        }
        sel_cell.set((row, col));
        let (hv, sv, vv) = palette_cell_hsv(row, col, rows, hue_cols, include_gray, gray_start);
        let (r, g, b) = hsv_to_rgb(hv, sv, vv);
        emit_color(r, g, b, sel_alpha.get_untracked());
    };

    // Precompute the static `rows × total_cols` palette once and paint it in ONE `canvas()` node
    // (replacing ~106 nested Views with a single draw node while keeping hit-testing on `grid`).
    let mut cell_colors = Vec::with_capacity(rows * total_cols);
    for r_idx in 0..rows {
        for c_idx in 0..total_cols {
            let (hv, sv, vv) =
                palette_cell_hsv(r_idx, c_idx, rows, hue_cols, include_gray, gray_start);
            let (cr, cg, cb) = hsv_to_rgb(hv, sv, vv);
            cell_colors.push(rgba_from_bytes(cr, cg, cb, 255));
        }
    }
    let grid_canvas = canvas(move || {
        let w = grid_w.get();
        let h = grid_h.get();
        let draw_w = if w > 1.0 { w } else { 320.0 };
        let draw_h = if h > 1.0 {
            h
        } else {
            f32::from(t.length(COLOR_PALETTE_HEIGHT))
        };
        let cell_w = draw_w / total_cols as f32;
        let cell_h = draw_h / rows as f32;
        let mut p = Painter::new();
        for r_idx in 0..rows {
            let y0 = (r_idx as f32 * cell_h).floor();
            let y1 = if r_idx + 1 == rows {
                draw_h.ceil()
            } else {
                ((r_idx + 1) as f32 * cell_h).ceil()
            };
            let rh = (y1 - y0).max(1.0);
            for c_idx in 0..total_cols {
                let x0 = (c_idx as f32 * cell_w).floor();
                let x1 = if c_idx + 1 == total_cols {
                    draw_w.ceil()
                } else {
                    ((c_idx + 1) as f32 * cell_w).ceil()
                };
                let rw = (x1 - x0).max(1.0);
                let col = cell_colors[r_idx * total_cols + c_idx];
                p = p.fill_style(col).fill_rect(px(x0), px(y0), px(rw), px(rh));
            }
        }
        p.finish()
    })
    .test_id("color-palette-grid-canvas")
    .w_full()
    .h_full()
    .pointer_events(PointerEvents::None);

    // Exact `ColorPalette.kt:316-319`: 6dp white ring + centered 2dp spread glow (`offset_y = 0`).
    let ring_shadow = {
        let sh = t.color(COLOR_PALETTE_RING_SHADOW);
        vec![BoxShadow {
            offset_x: px(0.0),
            offset_y: px(0.0),
            blur: px(4.0),
            spread: px(2.0),
            color: sh.light.into(),
            inset: false,
        }]
    };

    // Exact `ColorPalette.kt` v0.9.5-rc07: scale ring diameter/stroke/glow proportionally
    // to `min(cell_w, cell_h).min(25.0)` (`0.8 / 0.24 / 0.08` normalized to 25dp swatch).
    let indicator_metrics = move || {
        let max_h = f32::from(t.length(COLOR_PALETTE_HEIGHT));
        let gw = grid_w.get();
        let gh = if grid_h.get() > 1.0 {
            grid_h.get()
        } else {
            palette_grid_height(gw, total_cols, rows, max_h)
        };
        let cw = if gw > 1.0 {
            gw / total_cols as f32
        } else {
            25.0
        };
        let ch = if gh > 1.0 { gh / rows as f32 } else { 25.0 };
        palette_indicator_metrics(cw, ch)
    };
    let ring_shadow_base = t.color(COLOR_PALETTE_RING_SHADOW).light;

    let grid_indicator = view()
        .test_id("color-palette-grid-indicator")
        .absolute()
        .w(move || px(indicator_metrics().0))
        .h(move || px(indicator_metrics().0))
        .rounded(move || t.length(RADIUS_FULL))
        .border(move || px(indicator_metrics().1))
        .border_color(move || t.color(COLOR_PALETTE_RING))
        .shadow(vec![BoxShadow {
            offset_x: px(0.0),
            offset_y: px(0.0),
            blur: px(4.0),
            spread: px(2.0),
            color: ring_shadow_base.into(),
            inset: false,
        }])
        .pointer_events(PointerEvents::None)
        .left(move || {
            let (_, col) = sel_cell.get();
            relative((col as f32 + 0.5) / total_cols as f32)
        })
        .top(move || {
            let (row, _) = sel_cell.get();
            relative((row as f32 + 0.5) / rows as f32)
        })
        .translate_x(move || px(-indicator_metrics().0 * 0.5))
        .translate_y(move || px(-indicator_metrics().0 * 0.5));

    let grid = view()
        .test_id("color-palette-grid")
        .relative()
        .w_full()
        .h(move || {
            let max_h = f32::from(t.length(COLOR_PALETTE_HEIGHT));
            px(palette_grid_height(grid_w.get(), total_cols, rows, max_h))
        })
        .rounded(move || t.length(COLOR_PALETTE_RADIUS))
        .overflow_hidden()
        .on_touch({
            let hlock = HorizontalLockGuard::new();
            move |ev: &TouchEvent| hlock.on_touch(ev.phase, !disabled.get_untracked())
        })
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 1.0 {
                grid_w.set(b.size.width.0);
                grid_h.set(b.size.height.0);
            }
        })
        .claim_touches(TouchClaim::on_start().ask(move |req: &ClaimRequest| {
            if !disabled.get_untracked() {
                req.claim();
            }
        }))
        .keep_touches(true)
        .on_responder_grant(move |ev: &ResponderEvent| {
            pick_at(ev.location.x.0, ev.location.y.0, false);
        })
        .on_responder_move(move |ev: &ResponderEvent| {
            pick_at(ev.location.x.0, ev.location.y.0, true);
        })
        .child(grid_canvas)
        .child(grid_indicator);

    let alpha_w = signal(0.0_f32);
    let alpha_h = signal(26.0_f32);
    let update_alpha_at = move |x: f32| {
        if disabled.get_untracked() {
            return;
        }
        let h_px = alpha_h.get_untracked().max(COLOR_SLIDER_THUMB_SIZE);
        let w = alpha_w.get_untracked().max(h_px);
        let frac = color_slider_value_at(x, w, h_px);
        let (r, g, b) = sel_rgb.get_untracked();
        emit_color(r, g, b, frac);
    };

    let alpha_slider = when(
        move || props.show_alpha.get(),
        move || {
            let h = move || t.length(COLOR_PALETTE_SLIDER_HEIGHT);
            let alpha_hlock = HorizontalLockGuard::new();
            view()
                .test_id("color-palette-alpha-track")
                .relative()
                .w_full()
                .h(h)
                .rounded(move || t.length(RADIUS_FULL))
                .overflow_hidden()
                .on_touch(move |ev: &TouchEvent| {
                    alpha_hlock.on_touch(ev.phase, !disabled.get_untracked());
                })
                .on_layout(move |b: &Bounds<Points>| {
                    if b.size.width.0 > 1.0 {
                        alpha_w.set(b.size.width.0);
                    }
                    if b.size.height.0 > 1.0 {
                        alpha_h.set(b.size.height.0);
                    }
                })
                .claim_touches(TouchClaim::on_start().ask(move |req: &ClaimRequest| {
                    if !disabled.get_untracked() {
                        req.claim();
                    }
                }))
                .keep_touches(true)
                .on_responder_grant(move |ev: &ResponderEvent| update_alpha_at(ev.location.x.0))
                .on_responder_move(move |ev: &ResponderEvent| update_alpha_at(ev.location.x.0))
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .bg(move || t.color(CHECKERBOARD_LIGHT))
                        .text_color(move || t.color(CHECKERBOARD_DARK))
                        .pointer_events(PointerEvents::None)
                        .child(svg(checkerboard_src).w_full().h_full()),
                )
                .child(
                    // Exact `ColorPicker.kt:1615-1621`: gradient spans `[R, W - R]` (`13px` inset)
                    // with solid end-caps so `0%` and `100%` align with thumb centers.
                    view()
                        .absolute()
                        .inset_0()
                        .flex_row()
                        .pointer_events(PointerEvents::None)
                        .child(view().w(px(13.0)).h_full().bg(AdaptiveColor::TRANSPARENT))
                        .child(
                            view()
                                .flex_1()
                                .h_full()
                                .bg_linear(deg(90.0))
                                .gradient_from(move || {
                                    let (r, g, b) = sel_rgb.get();
                                    AdaptiveColor::from(rgba_from_bytes(r, g, b, 0))
                                })
                                .gradient_to(move || {
                                    let (r, g, b) = sel_rgb.get();
                                    AdaptiveColor::from(rgba_from_bytes(r, g, b, 255))
                                }),
                        )
                        .child(view().w(px(13.0)).h_full().bg(move || {
                            let (r, g, b) = sel_rgb.get();
                            AdaptiveColor::from(rgba_from_bytes(r, g, b, 255))
                        })),
                )
                .child(
                    // Hairline border overlay so child coordinates match full `[0..W, 0..H]` box.
                    view()
                        .absolute()
                        .inset_0()
                        .rounded(move || t.length(RADIUS_FULL))
                        .border(px(0.5))
                        .border_color(move || t.color(COLOR_PALETTE_SLIDER_BORDER).opacity(0.25))
                        .pointer_events(PointerEvents::None),
                )
                .child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .left(
                            move || px(((alpha_h.get() - COLOR_SLIDER_THUMB_SIZE) * 0.5).max(0.0)),
                        )
                        .right(move || {
                            px(((alpha_h.get() - COLOR_SLIDER_THUMB_SIZE) * 0.5).max(0.0)
                                + COLOR_SLIDER_THUMB_SIZE)
                        })
                        .pointer_events(PointerEvents::None)
                        .child(
                            view()
                                .test_id("color-palette-alpha-thumb")
                                .absolute()
                                .top(move || {
                                    px(((alpha_h.get() - COLOR_SLIDER_THUMB_SIZE) * 0.5).max(0.0))
                                })
                                .left(move || relative(sel_alpha.get().clamp(0.0, 1.0)))
                                .w(px(COLOR_SLIDER_THUMB_SIZE))
                                .h(px(COLOR_SLIDER_THUMB_SIZE))
                                .rounded(move || t.length(RADIUS_FULL))
                                .border(px(6.0))
                                .border_color(move || t.color(COLOR_PALETTE_RING))
                                .shadow(ring_shadow.clone())
                                .pointer_events(PointerEvents::None),
                        ),
                )
        },
    );

    // Exact `ColorPickerSection.kt:143-155`: full-width `HEX: #` field in 400 Regular (`ON_SURFACE_CONTAINER`).
    let hex_row = when(
        move || props.show_hex.get(),
        move || {
            let font_size = move || t.length(TEXT_BODY1);
            motion::transition_colors(
                view()
                    .w_full()
                    .min_w(px(0.0))
                    .h(px(44.0))
                    .px(px(16.0))
                    .rounded(move || t.length(COLOR_PALETTE_RADIUS))
                    .bg(move || t.color(SECONDARY_CONTAINER))
                    .border(px(2.0))
                    .border_color(move || {
                        if hex_focused.get() && !disabled.get() {
                            t.color(PRIMARY)
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        text("HEX: #")
                            .font_family(miuix_input_font_family())
                            .text_size(font_size)
                            .line_height(move || line_height(font_size()))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(move || t.color(ON_SURFACE_CONTAINER)),
                    )
                    .child(
                        host_input()
                            .flex_1()
                            .min_w(px(0.0))
                            .h_full()
                            .bg(AdaptiveColor::TRANSPARENT)
                            .font_family(miuix_input_font_family())
                            .font_weight(FontWeight::NORMAL)
                            .text_color(move || t.color(ON_SURFACE_CONTAINER))
                            .text_size(font_size)
                            .line_height(move || line_height(font_size()))
                            .disabled(disabled)
                            .auto_correct(false)
                            .label("HEX color")
                            .value(move || hex_draft.get())
                            .on_focus(move || hex_focused.set(true))
                            .on_blur(move || {
                                hex_focused.set(false);
                                // Commit a 6-char RGB code on blur if typed; otherwise sync back.
                                let draft = hex_draft.get_untracked();
                                if draft.len() == 6
                                    && let Some((r, g, b, a)) = parse_hex_rgba(&draft, true)
                                {
                                    sel_cell.set(nearest_cell(
                                        r,
                                        g,
                                        b,
                                        rows,
                                        hue_cols,
                                        include_gray,
                                        gray_start,
                                    ));
                                    sel_rgb.set((r, g, b));
                                    sel_alpha.set(f32::from(a) / 255.0);
                                    cx.emit(ColorPaletteEvent::Change(format_css_hex(r, g, b, a)));
                                }
                                let (r, g, b) = sel_rgb.get_untracked();
                                let a = (sel_alpha.get_untracked() * 255.0).round() as u8;
                                hex_draft.set(format_argb_upper(r, g, b, a));
                            })
                            .on_change(move |raw: &str| {
                                let cleaned: String = raw
                                    .chars()
                                    .filter(|c| c.is_ascii_hexdigit())
                                    .take(8)
                                    .map(|c| c.to_ascii_uppercase())
                                    .collect();
                                hex_draft.set(cleaned.clone());
                                // Exact `ColorPickerSection.kt:136`: live-commit only on complete 8-char ARGB.
                                if cleaned.len() == 8
                                    && let Some((r, g, b, a)) = parse_hex_rgba(&cleaned, true)
                                {
                                    sel_cell.set(nearest_cell(
                                        r,
                                        g,
                                        b,
                                        rows,
                                        hue_cols,
                                        include_gray,
                                        gray_start,
                                    ));
                                    sel_rgb.set((r, g, b));
                                    sel_alpha.set(f32::from(a) / 255.0);
                                    cx.emit(ColorPaletteEvent::Change(format_css_hex(r, g, b, a)));
                                }
                            }),
                    ),
                t,
            )
        },
    );

    view()
        .w_full()
        .flex_col()
        .gap(px(12.0))
        .child(when(
            move || props.show_rgba.get(),
            move || {
                text(move || {
                    let (r, g, b) = sel_rgb.get();
                    let a = (sel_alpha.get() * 255.0).round() as u8;
                    format_rgba_readout(r, g, b, a)
                })
                .text_size(move || t.length(TEXT_BODY1))
                .line_height(move || line_height(t.length(TEXT_BODY1)))
                .text_color(move || t.color(ON_SURFACE))
            },
        ))
        .child(when(
            move || props.show_preview.get(),
            move || {
                view()
                    .w_full()
                    .h(move || t.length(COLOR_PALETTE_SLIDER_HEIGHT))
                    .rounded(move || t.length(RADIUS_FULL))
                    .border(px(0.5))
                    .border_color(move || t.color(COLOR_PALETTE_SLIDER_BORDER))
                    .bg(move || {
                        let (r, g, b) = sel_rgb.get();
                        let a = (sel_alpha.get() * 255.0).round() as u8;
                        AdaptiveColor::from(rgba_from_bytes(r, g, b, a))
                    })
            },
        ))
        .child(grid)
        .child(alpha_slider)
        .child(hex_row)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_roundtrip_and_grid_extremes() {
        let (h, s, v) = palette_cell_hsv(0, 12, 7, 12, true, false);
        assert_eq!((h, s, v), (0.0, 0.0, 1.0));
        let (h2, s2, v2) = palette_cell_hsv(6, 12, 7, 12, true, false);
        assert_eq!((h2, s2, v2), (0.0, 0.0, 0.0));
        let rgb = hsv_to_rgb(210.0, 0.8, 1.0);
        let (rh, rs, rv) = rgb_to_hsv(rgb.0, rgb.1, rgb.2);
        assert!((rh - 210.0).abs() < 2.0);
        assert!((rs - 0.8).abs() < 0.02);
        assert!((rv - 1.0).abs() < 0.02);
    }
}
