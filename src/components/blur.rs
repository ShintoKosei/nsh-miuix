//! `BlurSurface` & `BgEffectSurface`: Miuix OS4 backdrop-blur (`textureBlur`),
//! foreground-blur (`foregroundBlur`), multi-slice progressive blur
//! (`progressiveTextureBlur`), and OS2/OS3 atmospheric mesh backdrop (`BgEffectBackground`),
//! aligned with `miuix-blur` (`BlurDefaults.kt`, `ProgressiveBlur.kt`, `BlurEffect.kt`),
//! `miuix-material` (`EdgeStroke.kt`, `GlassMaterials.kt`), and `ColorBlendToken.kt`.

use std::{
    f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2},
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

use nsh_core::{
    BackdropMaterial, Color, ResizeMode,
    canvas::{Drawing, LineCap, LineJoin},
    element::{ImageSrc, Painter, os},
    platform::Os,
    prelude::*,
};

use crate::{
    foundation::{
        icon::provide_text_color,
        motion::{FrameDriver, PageActiveContext, SpringChannel, SpringSpec},
    },
    theme::{
        semantic::{GLASS_FLOAT_SHADOW, GLASS_SURFACE_BACKGROUND, ON_SURFACE, SURFACE},
        theme,
    },
};

/// Returns a visually transparent light/dark guide tint (`a ≈ 0.016`) so
/// `nsh-platform-ios` `visual.rs:460` (`dark = a > 0 && lum < 0.5`) selects
/// `System*MaterialDark` in dark mode and `System*MaterialLight` in light mode.
#[inline]
pub(crate) fn ios_transparent_guide_fill() -> AdaptiveColor {
    AdaptiveColor::new(Hsla::from(rgba(0xffffff04)), Hsla::from(rgba(0x10101404)))
}

/// Lightens manual glass fill opacity on iOS where UIKit `SystemThinMaterial*` /
/// `SystemMaterial*` already draws a native frosted surface, while keeping
/// `alpha >= 0.02` with accurate light/dark RGB for `visual.rs:460` material polarity.
#[inline]
pub(crate) fn ios_glass_tint(base: AdaptiveColor, scale: f32) -> AdaptiveColor {
    if os() != Os::Ios {
        return base;
    }
    let scale_side = |c: Hsla, fallback: u32| -> Hsla {
        if c.a <= 0.001 {
            Hsla::from(rgba(fallback))
        } else {
            Hsla {
                a: (c.a * scale).clamp(0.02, 1.0),
                ..c
            }
        }
    };
    AdaptiveColor::new(
        scale_side(base.light, 0xffffff06),
        scale_side(base.dark, 0x18181c06),
    )
}

static BG_EFFECT_FRAME_COUNT: AtomicU64 = AtomicU64::new(0);

/// Returns the total number of animation frames ticked by active [`BgEffectSurface`]
/// instances. Stops incrementing immediately when a `BgEffectSurface` is on an
/// inactive tab or covered route (`PageActiveContext`), allowing regression tests
/// to assert zero background GPU/CPU work.
pub fn bg_effect_frame_count() -> u64 {
    BG_EFFECT_FRAME_COUNT.load(Ordering::Relaxed)
}

/// Single ordered color-blend entry matching `miuix-blur` `BlendColorEntry` (`ColorBlendToken.kt`).
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct BlurBlendLayer {
    /// CSS color string (e.g. `"rgba(255, 255, 255, 0.56)"`).
    pub color: SharedString,
    /// Blend mode name: `"normal"`, `"screen"`, `"overlay"`, `"soft-light"`, `"hard-light"`,
    /// `"color-dodge"`, `"color-burn"`, `"luminosity"`, `"plus-darker"`, `"plus-lighter"`.
    #[prop(default = SharedString::from("normal"))]
    pub mode: SharedString,
}

/// Atmospheric background effect variant (`BgEffectConfig.kt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BgEffectVariant {
    /// HyperOS 2 pastel sky/peach/pink/lavender mesh.
    Os2,
    /// HyperOS 3 peach-pink / white / lavender-blue mesh (`default`).
    #[default]
    Os3,
}

nsh_core::static_reactive!(BgEffectVariant: BgEffectVariant);

/// Blur rendering mode of [`BlurSurface`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BlurMode {
    /// Uniform frosted backdrop blur (`textureBlur`).
    #[default]
    Texture,
    /// Foreground content blur + luminance pass (`foregroundBlur`).
    Foreground,
    /// Multi-band graduated progressive blur (`progressiveTextureBlur`).
    Progressive,
}

nsh_core::static_reactive!(BlurMode: BlurMode);

/// Direction of progressive blur attenuation for [`BlurMode::Progressive`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BlurDirection {
    /// Strongest blur at top, clearing toward bottom (e.g. `GlassTopAppBar`).
    #[default]
    Top,
    /// Strongest blur at bottom, clearing toward top.
    Bottom,
    /// Strongest blur at left, clearing toward right.
    Left,
    /// Strongest blur at right, clearing toward left.
    Right,
}

nsh_core::static_reactive!(BlurDirection: BlurDirection);

/// Specular edge stroke size preset (`EdgeStrokeConfig.kt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EdgeStrokeSize {
    /// Disabled (`0px`).
    None,
    /// Large container stroke (`EdgeStrokes.BigLight/BigDark`).
    Large,
    /// Medium container stroke (`EdgeStrokes.MiddleLight/MiddleDark`).
    Medium,
    /// Small container stroke (`EdgeStrokes.SmallLight/SmallDark`, upstream default).
    #[default]
    Small,
}

nsh_core::static_reactive!(EdgeStrokeSize: EdgeStrokeSize);

fn grain_svg_src() -> ImageSrc {
    use std::fmt::Write as _;
    static SRC: OnceLock<ImageSrc> = OnceLock::new();
    SRC.get_or_init(|| {
        let mut rects = String::with_capacity(8192);
        let mut seed: u32 = 0x9e37_79b9;
        for y in (0..256).step_by(4) {
            for x in (0..256).step_by(4) {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let bucket = (seed >> 27) & 0x1F;
                if bucket == 0 {
                    let _ = write!(rects, r##"<rect x="{x}" y="{y}" width="1" height="1" fill="#ffffff" fill-opacity="0.5"/>"##);
                } else if bucket == 31 {
                    let _ = write!(rects, r##"<rect x="{x}" y="{y}" width="1" height="1" fill="#000000" fill-opacity="0.4"/>"##);
                }
            }
        }
        let markup = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256" preserveAspectRatio="xMidYMid slice">{rects}</svg>"#
        );
        ImageSrc::svg_markup(&markup)
    })
    .clone()
}

fn parse_optional_tint(raw: Option<SharedString>) -> Option<AdaptiveColor> {
    let s = raw?;
    let trimmed = s.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
        return None;
    }
    let c = Color::parse(trimmed)?;
    Some(AdaptiveColor::from(Rgba::from(c)))
}

fn parse_blend_mode(raw: &str) -> BlendMode {
    match raw.trim().to_ascii_lowercase().as_str() {
        "overlay" => BlendMode::Overlay,
        "soft-light" | "softlight" => BlendMode::SoftLight,
        "hard-light" | "hardlight" => BlendMode::HardLight,
        "color-dodge" | "colordodge" => BlendMode::ColorDodge,
        "color-burn" | "colorburn" => BlendMode::ColorBurn,
        "luminosity" => BlendMode::Luminosity,
        "plus-darker" | "plusdarker" => BlendMode::PlusDarker,
        "plus-lighter" | "pluslighter" => BlendMode::PlusLighter,
        "multiply" => BlendMode::Multiply,
        "screen" => BlendMode::Screen,
        "darken" => BlendMode::Darken,
        "lighten" => BlendMode::Lighten,
        _ => BlendMode::Normal,
    }
}

fn parse_blend_layers(layers: &[BlurBlendLayer]) -> Vec<(AdaptiveColor, BlendMode)> {
    layers
        .iter()
        .filter_map(|l| {
            let c = Color::parse(l.color.trim())?;
            Some((
                AdaptiveColor::from(Rgba::from(c)),
                parse_blend_mode(&l.mode),
            ))
        })
        .collect()
}

/// Evaluates `ProgressiveBlur.kt` + `BlurEffect.kt:190` blur strength (`0.0..=1.0`)
/// along normalized coordinate `pos in 0.0..=1.0`.
#[inline]
fn progressive_strength(pos: f32, reversed: bool, start_f: f32, end_f: f32, curve: f32) -> f32 {
    let u = if reversed { 1.0 - pos } else { pos };
    let span = end_f - start_f;
    if span.abs() < 1e-4 {
        if u < start_f { 1.0 } else { 0.0 }
    } else {
        let norm = ((u - start_f) / span).clamp(0.0, 1.0);
        (1.0 - norm.powf(curve.clamp(0.05, 20.0))).clamp(0.0, 1.0)
    }
}

/// Draws exact `EdgeStroke.kt:77-142` directional diagonal specular inner bevel around
/// a rounded rectangle (subtle base glass rim + top-left primary & bottom-right secondary
/// Lambertian specular arcs; ZERO harsh uniform solid white border!).
fn build_edge_stroke_drawing(w: f32, h: f32, corner_r: f32, sz: EdgeStrokeSize) -> Drawing {
    if sz == EdgeStrokeSize::None || w < 8.0 || h < 8.0 {
        return Drawing::default();
    }
    // Calibrated from `EdgeStroke.kt:77-138` (`BigLight`, `MiddleLight`, `SmallLight`).
    let (stroke_w, base_a, primary_i, secondary_i) = match sz {
        EdgeStrokeSize::Large => (0.95_f32, 0.06_f32, 0.28_f32, 0.16_f32),
        EdgeStrokeSize::Medium => (1.10_f32, 0.08_f32, 0.42_f32, 0.24_f32),
        EdgeStrokeSize::Small => (1.25_f32, 0.10_f32, 0.58_f32, 0.34_f32),
        EdgeStrokeSize::None => unreachable!(),
    };

    let inset = stroke_w * 0.5 + 0.25;
    let x0 = inset;
    let y0 = inset;
    let x1 = (w - inset).max(x0 + 1.0);
    let y1 = (h - inset).max(y0 + 1.0);
    let r = corner_r.clamp(0.0, ((x1 - x0).min(y1 - y0) * 0.5).max(0.0));

    // Build perimeter sample points clockwise starting at top-left arc end `(x0 + r, y0)`.
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(72);
    let push_line =
        |pts: &mut Vec<(f32, f32)>, ax: f32, ay: f32, bx: f32, by: f32, steps: usize| {
            if (bx - ax).hypot(by - ay) < 0.5 {
                return;
            }
            for i in 0..steps {
                let t = (i as f32) / (steps as f32);
                pts.push((ax + (bx - ax) * t, ay + (by - ay) * t));
            }
        };
    let push_arc = |pts: &mut Vec<(f32, f32)>, cx: f32, cy: f32, a0: f32, steps: usize| {
        if r < 0.5 {
            pts.push((cx, cy));
            return;
        }
        for i in 0..steps {
            let a = a0 + FRAC_PI_2 * ((i as f32) / (steps as f32));
            pts.push((cx + r * a.cos(), cy + r * a.sin()));
        }
    };

    // Top edge -> Top-Right arc -> Right edge -> Bottom-Right arc -> Bottom edge -> Bottom-Left arc -> Left edge -> Top-Left arc
    push_line(&mut pts, x0 + r, y0, x1 - r, y0, 10);
    push_arc(&mut pts, x1 - r, y0 + r, -FRAC_PI_2, 8);
    push_line(&mut pts, x1, y0 + r, x1, y1 - r, 6);
    push_arc(&mut pts, x1 - r, y1 - r, 0.0, 8);
    push_line(&mut pts, x1 - r, y1, x0 + r, y1, 10);
    push_arc(&mut pts, x0 + r, y1 - r, FRAC_PI_2, 8);
    push_line(&mut pts, x0, y1 - r, x0, y0 + r, 6);
    push_arc(&mut pts, x0 + r, y0 + r, std::f32::consts::PI, 8);

    if pts.len() < 4 {
        return Drawing::default();
    }

    // Two opposing diagonal specular light vectors matching `EdgeStroke.kt` (`L1` top-left, `L2` bottom-right).
    let (l1x, l1y) = (-FRAC_1_SQRT_2, -FRAC_1_SQRT_2);
    let (l2x, l2y) = (0.6402_f32, 0.7682_f32);

    let mut p = Painter::new()
        .stroke_style(rgba(0xffffffff))
        .line_width(px(stroke_w))
        .line_cap(LineCap::Round)
        .line_join(LineJoin::Round);

    let n = pts.len();
    for i in 0..n {
        let (ax, ay) = pts[i];
        let (bx, by) = pts[(i + 1) % n];
        let dx = bx - ax;
        let dy = by - ay;
        let len = dx.hypot(dy);
        if len < 0.05 {
            continue;
        }
        // Outward unit normal for clockwise perimeter in screen coords (+X right, +Y down): `(dy, -dx) / len`.
        let nx = dy / len;
        let ny = -dx / len;
        // Modulate along container corners so specular arcs peak cleanly near top-left & bottom-right corners.
        let mx = 0.5 * (ax + bx);
        let my = 0.5 * (ay + by);
        let u = ((mx - x0) / (x1 - x0).max(1.0)).clamp(0.0, 1.0);
        let v = ((my - y0) / (y1 - y0).max(1.0)).clamp(0.0, 1.0);
        let tl_prox = (1.0 - 0.55 * (u + v)).clamp(0.0, 1.0);
        let br_prox = (0.55 * (u + v) - 0.10).clamp(0.0, 1.0);

        let d1 = (nx * l1x + ny * l1y).max(0.0);
        let d2 = (nx * l2x + ny * l2y).max(0.0);
        let alpha = (base_a
            + primary_i * d1 * d1 * (0.45 + 0.55 * tl_prox)
            + secondary_i * d2 * d2 * (0.45 + 0.55 * br_prox))
            .clamp(0.0, 0.72);

        p = p
            .global_alpha(alpha)
            .begin_path()
            .move_to(px(ax), px(ay))
            .line_to(px(bx), px(by))
            .stroke();
    }

    p.finish()
}

/// The props of [`BlurSurface`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BlurSurfaceProps {
    /// Blur mode (`"texture"`, `"foreground"`, or `"progressive"`).
    #[prop(default)]
    pub mode: Prop<BlurMode>,
    /// Progressive blur attenuation edge (`"top"`, `"bottom"`, `"left"`, `"right"`).
    #[prop(default)]
    pub direction: Prop<BlurDirection>,
    /// Blur radius in points (`20.0` default, matching `BlurDefaults.kt`).
    #[prop(default = 20.0)]
    pub blur_radius: Prop<f32>,
    /// Backdrop brightness offset (`-1.0..=1.0`, `0.0` neutral, exact `BlurSection.kt`).
    #[prop(default = 0.0)]
    pub brightness: Prop<f32>,
    /// Backdrop contrast multiplier (`0.0..=3.0`, `1.0` neutral, exact `BlurSection.kt`).
    #[prop(default = 1.0)]
    pub contrast: Prop<f32>,
    /// Backdrop saturation multiplier (`0.0..=3.0`, `1.0` neutral, exact `BlurSection.kt`).
    #[prop(default = 1.0)]
    pub saturation: Prop<f32>,
    /// Grain noise coefficient (`0.0..=0.1`, `0.0` default; drives subtle grain overlay).
    #[prop(default = 0.0)]
    pub noise_coefficient: Prop<f32>,
    /// Ordered `ColorBlendToken` blend layers rendered with native `mix_blend_mode`.
    #[prop(default)]
    pub blend_layers: Prop<Vec<BlurBlendLayer>>,
    /// Optional fallback CSS tint color when `blendLayers` is empty.
    pub blend_tint: Prop<Option<SharedString>>,
    /// Optional direct backdrop image for zero-bleed, zero-feedback `Progressive` blur
    /// using Direct2D `D2D1_BORDER_MODE_HARD` bitmap blur (`Image::blur_radius`).
    pub backdrop_image: Prop<Option<ImageSrc>>,
    /// Progressive blur start fraction (`0.0..=1.0`, `0.0` default, exact `BlurSection.kt`).
    #[prop(default = 0.0)]
    pub start_fraction: Prop<f32>,
    /// Progressive blur end fraction (`0.0..=1.0`, `1.0` default, exact `BlurSection.kt`).
    #[prop(default = 1.0)]
    pub end_fraction: Prop<f32>,
    /// Progressive blur attenuation curve exponent (`0.25..=3.0`, `1.0` default, exact `BlurSection.kt`).
    #[prop(default = 1.0)]
    pub curve: Prop<f32>,
    /// Optional legacy surface tint opacity (`0.0..=1.0`; used only when `blendLayers` and `blendTint` are empty).
    pub alpha: Prop<Option<f32>>,
    /// Corner radius in points (`20.0` default).
    #[prop(default = 20.0)]
    pub corner_radius: Prop<f32>,
    /// Draws OS4 specular highlight rim stroke (`true` default).
    #[prop(default = true)]
    pub edge_stroke: Prop<bool>,
    /// Specular edge stroke size (`"none"`, `"large"`, `"medium"`, `"small"`).
    pub edge_stroke_size: Prop<Option<EdgeStrokeSize>>,
    /// Draws OS4 soft floating shadow (`true` default).
    #[prop(default = true)]
    pub shadow: Prop<bool>,
    /// Content rendered inside the glass/blur surface.
    pub children: Prop<Children>,
}

/// Miuix OS4 frosted glass, foreground blur, and progressive blur surface.
#[component]
pub fn BlurSurface(props: BlurSurfaceProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let mode = props.mode;
    let direction = props.direction;
    let blur_radius = props.blur_radius;
    let brightness = props.brightness;
    let contrast = props.contrast;
    let saturation = props.saturation;
    let noise_coeff = props.noise_coefficient;
    let blend_layers = props.blend_layers;
    let blend_tint = props.blend_tint;
    let backdrop_image = props.backdrop_image;
    let start_fraction = props.start_fraction;
    let end_fraction = props.end_fraction;
    let curve = props.curve;
    let alpha = props.alpha;
    let corner_radius = props.corner_radius;
    let edge_stroke = props.edge_stroke;
    let edge_stroke_size = props.edge_stroke_size;
    let show_shadow = props.shadow;

    let box_size = signal((320.0_f32, 280.0_f32));

    let resolved_stroke = move || match edge_stroke_size.get() {
        Some(sz) => sz,
        None => {
            if edge_stroke.get() {
                EdgeStrokeSize::Small
            } else {
                EdgeStrokeSize::None
            }
        }
    };

    // Subtle directional Lambertian specular edge stroke (`EdgeStroke.kt:77-142`), zero harsh white border.
    let edge_bevel_overlay = canvas(move || {
        let (w, h) = box_size.get();
        build_edge_stroke_drawing(w, h, corner_radius.get().max(0.0), resolved_stroke())
    })
    .absolute()
    .inset_0()
    .w_full()
    .h_full()
    .pointer_events(PointerEvents::None)
    .accessibility_elements_hidden(true);

    let mode_layer = dynamic(move || {
        let m = mode.get();
        let r_val = blur_radius.get().clamp(0.0, 100.0);
        // Upstream `brightness` is `-1.0..=1.0` (0.0 neutral) -> Direct2D factor `(1.0 + b).max(0.0)`.
        let b_factor = (1.0 + brightness.get().clamp(-1.0, 1.0)).clamp(0.0, 2.0);
        let c_val = contrast.get().clamp(0.0, 3.0);
        let s_val = saturation.get().clamp(0.0, 3.0);
        let noise = noise_coeff.get().clamp(0.0, 0.1);
        let parsed_layers = parse_blend_layers(&blend_layers.get());
        let tint_opt = parse_optional_tint(blend_tint.get());

        let noise_layer = when(
            move || noise > 0.0002,
            move || {
                view()
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .opacity((noise * 3.2).clamp(0.0, 0.32))
                    .child(svg(grain_svg_src).w_full().h_full())
            },
        );

        match m {
            BlurMode::Texture => {
                let is_ios = os() == Os::Ios;
                let mut base_fill = if !parsed_layers.is_empty() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    match (tint_opt, alpha.get()) {
                        (Some(c), _) => c,
                        (None, Some(a)) => {
                            t.color(GLASS_SURFACE_BACKGROUND).opacity(a.clamp(0.0, 1.0))
                        }
                        (None, None) => AdaptiveColor::TRANSPARENT,
                    }
                };
                if is_ios && base_fill.light.a <= 0.001 && base_fill.dark.a <= 0.001 {
                    base_fill = ios_transparent_guide_fill();
                }
                // On iOS `UIViewPropertyAnimator` maps `radius / 30.0` (`visual.rs:337`), so
                // `r_val >= 22.2` hits full 30pt `fractionComplete = 1.0` while `0..22` stays
                // continuously tunable via the `TextureBlur` slider.
                let blur_r = if is_ios {
                    if r_val > 0.5 {
                        (r_val * 1.35).max(12.0)
                    } else {
                        0.0
                    }
                } else if r_val > 0.05 {
                    r_val * 1.25
                } else {
                    0.0
                };
                let mut stack = view()
                    .test_id("blur-surface-texture")
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .bg(base_fill)
                    .backdrop_blur(px(blur_r))
                    .backdrop_brightness(b_factor)
                    .backdrop_contrast(c_val)
                    .backdrop_saturate(s_val);
                if is_ios {
                    stack = stack.backdrop_material(BackdropMaterial::Thin);
                }
                for (layer_color, layer_mode) in parsed_layers {
                    let mut layer = view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::None)
                        .bg(layer_color);
                    if layer_mode != BlendMode::Normal {
                        layer = layer.mix_blend_mode(layer_mode);
                    }
                    stack = stack.child(layer);
                }
                stack.child(noise_layer).into_element()
            }
            BlurMode::Foreground => view()
                .absolute()
                .inset_0()
                .pointer_events(PointerEvents::None)
                .child(noise_layer)
                .into_element(),
            BlurMode::Progressive => {
                let is_ios = os() == Os::Ios;
                let dir = direction.get();
                let is_horizontal = matches!(dir, BlurDirection::Left | BlurDirection::Right);
                let reversed = matches!(dir, BlurDirection::Bottom | BlurDirection::Right);
                let s_frac = start_fraction.get().clamp(0.0, 1.0);
                let e_frac = end_fraction.get().clamp(0.0, 1.0);
                let exp = curve.get().clamp(0.25, 3.0);
                let src_opt = backdrop_image.get();

                if let Some(src) = src_opt {
                    // Direct bitmap progressive blur: on iOS `<Image blur_radius>` runs CPU
                    // stack-blur (`nsh-platform-ios/src/blur.rs`), so converge to 10 slices with
                    // absolute positioning + `1.5px` overlap to avoid sub-pixel seams and halve CPU cost.
                    let slices: usize = if is_ios { 10 } else { 20 };
                    let (bw, bh) = box_size.get();
                    let mut root = view()
                        .absolute()
                        .inset_0()
                        .w_full()
                        .h_full()
                        .overflow_hidden()
                        .pointer_events(PointerEvents::None)
                        .child(
                            image(src.clone())
                                .object_fit(ResizeMode::Cover)
                                .absolute()
                                .inset_0()
                                .w_full()
                                .h_full(),
                        );

                    let mut strip_container = view()
                        .test_id(if is_ios {
                            "blur-surface-ios-image-progressive"
                        } else {
                            "blur-surface-image-progressive"
                        })
                        .absolute()
                        .inset_0()
                        .w_full()
                        .h_full()
                        .gap(px(0.0))
                        .pointer_events(PointerEvents::None);
                    if !is_ios {
                        strip_container = if is_horizontal {
                            strip_container.flex_row()
                        } else {
                            strip_container.flex_col()
                        };
                    }

                    for i in 0..slices {
                        let pos = (i as f32 + 0.5) / (slices as f32);
                        let strength = progressive_strength(pos, reversed, s_frac, e_frac, exp);
                        // Upstream `BlurEffect.kt:195` smoothstep ramp for blend tint (`w²(3-2w)`).
                        let blend_w = strength * strength * (3.0 - 2.0 * strength);
                        // `Image::blur_radius` uses `sigma = r/2`; `r_val * 1.15` matches upstream `0.45`–`0.58`.
                        let slice_r = r_val * 1.15 * strength;
                        let slice_x = if is_horizontal {
                            (i as f32 / slices as f32) * bw
                        } else {
                            0.0
                        };
                        let slice_y = if is_horizontal {
                            0.0
                        } else {
                            (i as f32 / slices as f32) * bh
                        };

                        let mut slice = if is_ios {
                            let s = view()
                                .absolute()
                                .overflow_hidden()
                                .bg(AdaptiveColor::TRANSPARENT)
                                .pointer_events(PointerEvents::None);
                            if is_horizontal {
                                let sw = bw / (slices as f32);
                                s.top(px(0.0))
                                    .bottom(px(0.0))
                                    .left(px(slice_x))
                                    .w(px(sw + 1.5))
                            } else {
                                let sh = bh / (slices as f32);
                                s.left(px(0.0))
                                    .right(px(0.0))
                                    .top(px(slice_y))
                                    .h(px(sh + 1.5))
                            }
                        } else {
                            view()
                                .relative()
                                .flex_1()
                                .overflow_hidden()
                                .bg(AdaptiveColor::TRANSPARENT)
                                .pointer_events(PointerEvents::None)
                        };

                        if slice_r > 0.35 {
                            slice = slice.child(
                                image(src.clone())
                                    .object_fit(ResizeMode::Cover)
                                    .blur_radius(px(slice_r))
                                    .absolute()
                                    .left(px(-slice_x))
                                    .top(px(-slice_y))
                                    .w(px(bw))
                                    .h(px(bh)),
                            );
                        }

                        // ZERO white/gray tint when `blend_layers` is empty and `blend_tint` is None!
                        if !parsed_layers.is_empty() && blend_w > 0.004 {
                            for (lc, lm) in &parsed_layers {
                                let scaled = AdaptiveColor::new(
                                    Hsla {
                                        a: lc.light.a * blend_w,
                                        ..lc.light
                                    },
                                    Hsla {
                                        a: lc.dark.a * blend_w,
                                        ..lc.dark
                                    },
                                );
                                let mut ov = view()
                                    .absolute()
                                    .inset_0()
                                    .bg(scaled)
                                    .pointer_events(PointerEvents::None);
                                if *lm != BlendMode::Normal {
                                    ov = ov.mix_blend_mode(*lm);
                                }
                                slice = slice.child(ov);
                            }
                        } else if let Some(c) = tint_opt
                            && blend_w > 0.004
                        {
                            slice = slice.child(
                                view()
                                    .absolute()
                                    .inset_0()
                                    .bg(AdaptiveColor::new(
                                        Hsla {
                                            a: c.light.a * blend_w,
                                            ..c.light
                                        },
                                        Hsla {
                                            a: c.dark.a * blend_w,
                                            ..c.dark
                                        },
                                    ))
                                    .pointer_events(PointerEvents::None),
                            );
                        }

                        strip_container = strip_container.child(slice);
                    }

                    root = root.child(strip_container).child(noise_layer);
                    return root.into_element();
                }

                // iOS/iPadOS (`visual.rs:772, 863`): NEVER attach `mask_linear` (`layer.setMask`)
                // on a `backdrop_blur` view — UIKit discards `UIVisualEffectView` backdrop sampling!
                // Use full-strength `BackdropMaterial::Thin` + 30pt blur paired with a directional
                // `SURFACE` / blend linear gradient overlay.
                if is_ios {
                    let mut ios_root = view()
                        .test_id("blur-surface-ios-progressive")
                        .absolute()
                        .inset_0()
                        .w_full()
                        .h_full()
                        .pointer_events(PointerEvents::None);
                    if r_val > 0.5 {
                        ios_root = ios_root
                            .bg(ios_transparent_guide_fill())
                            .backdrop_material(BackdropMaterial::Thin)
                            .backdrop_blur(px(30.0));
                    }
                    let (lo_f, hi_f) = if e_frac >= s_frac {
                        (s_frac, e_frac)
                    } else {
                        (1.0 - s_frac, 1.0 - e_frac)
                    };
                    let mid_f = (lo_f + (hi_f - lo_f) * 0.5).clamp(0.0, 1.0);
                    let grad_color = if let Some((lc, _)) = parsed_layers.first() {
                        *lc
                    } else if let Some(c) = tint_opt {
                        c
                    } else {
                        t.color(SURFACE).opacity(0.62)
                    };
                    let effective_dir = if e_frac >= s_frac {
                        dir
                    } else {
                        match dir {
                            BlurDirection::Top => BlurDirection::Bottom,
                            BlurDirection::Bottom => BlurDirection::Top,
                            BlurDirection::Left => BlurDirection::Right,
                            BlurDirection::Right => BlurDirection::Left,
                        }
                    };
                    let mut veil = view()
                        .absolute()
                        .inset_0()
                        .w_full()
                        .h_full()
                        .pointer_events(PointerEvents::None);
                    veil = match effective_dir {
                        BlurDirection::Top => veil.bg_linear_to_b(),
                        BlurDirection::Bottom => veil.bg_linear_to_t(),
                        BlurDirection::Left => veil.bg_linear_to_r(),
                        BlurDirection::Right => veil.bg_linear_to_l(),
                    };
                    veil = veil
                        .gradient_from(grad_color)
                        .gradient_via(grad_color.opacity(0.45))
                        .gradient_via_position(percentage(mid_f))
                        .gradient_to(AdaptiveColor::TRANSPARENT)
                        .gradient_to_position(percentage(hi_f.max(0.05)));
                    return ios_root.child(veil).child(noise_layer).into_element();
                }

                // All non-iOS platforms (Web, Android, Windows, Linux, macOS) natively support
                // `mask_linear`: stack 5 full-size masked `backdrop_blur` bands (0 narrow slices,
                // 0 horizontal streaks) with `BAND_OVERHANG = 10px` on the blur fade edge.
                const BAND_OVERHANG: f32 = 10.0;
                let base_deg = match dir {
                    BlurDirection::Top => 180.0_f32,
                    BlurDirection::Bottom => 0.0_f32,
                    BlurDirection::Left => 90.0_f32,
                    BlurDirection::Right => 270.0_f32,
                };
                let (angle_deg, lo_f, hi_f) = if e_frac >= s_frac {
                    (base_deg, s_frac, e_frac)
                } else {
                    ((base_deg + 180.0) % 360.0, 1.0 - s_frac, 1.0 - e_frac)
                };
                let span = (hi_f - lo_f).max(0.0);
                let inv_exp = 1.0 / exp.clamp(0.25, 3.0);
                let stop_at = |lvl: f32| -> f32 {
                    let norm = (1.0 - lvl).clamp(0.0, 1.0).powf(inv_exp);
                    (lo_f + span * norm).clamp(0.0, 1.0)
                };
                let black = Hsla::from(rgba(0x000000ff));
                let transparent = Hsla::from(rgba(0x00000000));
                // 3 variance-stacked Gaussian bands on Android (40% fewer FBOs); 5 bands on Web/Desktop.
                const ANDROID_MASK_BANDS: [(f32, f32, f32); 3] =
                    [(0.22, 0.36, 0.00), (0.50, 0.64, 0.24), (0.82, 0.90, 0.52)];
                const MASK_BANDS: [(f32, f32, f32); 5] = [
                    (0.12, 0.25, 0.00),
                    (0.24, 0.42, 0.12),
                    (0.38, 0.58, 0.26),
                    (0.56, 0.74, 0.42),
                    (0.76, 0.90, 0.58),
                ];
                let bands: &[(f32, f32, f32)] = if os() == Os::Android {
                    &ANDROID_MASK_BANDS
                } else {
                    &MASK_BANDS
                };
                let mut blur_stack = view()
                    .test_id("blur-surface-progressive-mask")
                    .absolute()
                    .inset_0()
                    .w_full()
                    .h_full()
                    .pointer_events(PointerEvents::None);
                if r_val > 0.6 {
                    let (bw, bh) = box_size.get();
                    let axis_len = if is_horizontal { bw } else { bh }.max(40.0);
                    let content_scale = axis_len / (axis_len + BAND_OVERHANG);
                    for &(r_frac, hold_lvl, end_lvl) in bands {
                        let r = (r_val * r_frac).max(0.8);
                        let hold_u = (stop_at(hold_lvl) * content_scale).clamp(0.0, 1.0);
                        let end_u = (stop_at(end_lvl) * content_scale)
                            .max(hold_u)
                            .clamp(0.0, 1.0);
                        let mut band = view()
                            .absolute()
                            .bg(AdaptiveColor::TRANSPARENT)
                            .pointer_events(PointerEvents::None)
                            .backdrop_blur(px(r))
                            .mask_linear(
                                deg(angle_deg),
                                [
                                    (black, percentage(0.0)),
                                    (black, percentage(hold_u)),
                                    (transparent, percentage(end_u)),
                                ],
                            );
                        band = match angle_deg as i32 {
                            180 => band
                                .top(px(0.0))
                                .left(px(0.0))
                                .right(px(0.0))
                                .bottom(px(-BAND_OVERHANG)),
                            0 => band
                                .top(px(-BAND_OVERHANG))
                                .left(px(0.0))
                                .right(px(0.0))
                                .bottom(px(0.0)),
                            90 => band
                                .top(px(0.0))
                                .bottom(px(0.0))
                                .left(px(0.0))
                                .right(px(-BAND_OVERHANG)),
                            _ => band
                                .top(px(0.0))
                                .bottom(px(0.0))
                                .left(px(-BAND_OVERHANG))
                                .right(px(0.0)),
                        };
                        blur_stack = blur_stack.child(band);
                    }
                }
                let tint_stops = [
                    (black, percentage(0.0)),
                    (black, percentage(lo_f)),
                    (
                        Hsla::from(rgba(0x00000080)),
                        percentage((lo_f + span * 0.5_f32.powf(inv_exp)).clamp(lo_f, hi_f)),
                    ),
                    (transparent, percentage(hi_f)),
                ];
                if !parsed_layers.is_empty() {
                    for (lc, lm) in &parsed_layers {
                        let mut ov = view()
                            .absolute()
                            .inset_0()
                            .w_full()
                            .h_full()
                            .bg(*lc)
                            .mask_linear(deg(angle_deg), tint_stops)
                            .pointer_events(PointerEvents::None);
                        if *lm != BlendMode::Normal {
                            ov = ov.mix_blend_mode(*lm);
                        }
                        blur_stack = blur_stack.child(ov);
                    }
                } else if let Some(c) = tint_opt {
                    blur_stack = blur_stack.child(
                        view()
                            .absolute()
                            .inset_0()
                            .w_full()
                            .h_full()
                            .bg(c)
                            .mask_linear(deg(angle_deg), tint_stops)
                            .pointer_events(PointerEvents::None),
                    );
                }
                view()
                    .absolute()
                    .inset_0()
                    .w_full()
                    .h_full()
                    .pointer_events(PointerEvents::None)
                    .child(blur_stack)
                    .child(noise_layer)
                    .into_element()
            }
        }
    });

    // On iOS `UIView` has no `Filter::Blur`, so overlay a transparent `UltraThin` backdrop blur
    // above `props.children` in `BlurMode::Foreground` when `blurRadius > 0.5`.
    let ios_foreground_blur_overlay = dynamic(move || {
        if os() != Os::Ios || mode.get() != BlurMode::Foreground {
            return None;
        }
        let r_val = blur_radius.get().clamp(0.0, 100.0);
        if r_val <= 0.5 {
            return None;
        }
        Some(
            view()
                .test_id("blur-surface-ios-foreground-blur")
                .absolute()
                .inset_0()
                .w_full()
                .h_full()
                .pointer_events(PointerEvents::None)
                .bg(ios_transparent_guide_fill())
                .backdrop_material(BackdropMaterial::UltraThin)
                .backdrop_blur(px((r_val * 0.6).clamp(1.5, 30.0))),
        )
    });

    // Exact `ForegroundBlur.kt`: primary foreground glyphs stay razor-sharp even at `Blur Radius = 100`.
    view()
        .relative()
        .overflow_hidden()
        .rounded(move || px(corner_radius.get().max(0.0)))
        .on_layout(move |b: &Bounds<Points>| {
            let w = b.size.width.0.max(1.0);
            let h = b.size.height.0.max(1.0);
            let (pw, ph) = box_size.get_untracked();
            if (pw - w).abs() > 0.5 || (ph - h).abs() > 0.5 {
                box_size.set((w, h));
            }
        })
        .style_when(
            move || show_shadow.get(),
            move |s| {
                let sh = t.color(GLASS_FLOAT_SHADOW);
                let col = if t.is_dark() { sh.dark } else { sh.light };
                s.shadow(vec![BoxShadow {
                    offset_x: px(0.0),
                    offset_y: px(2.0),
                    blur: px(16.0),
                    spread: px(0.0),
                    color: col.into(),
                    inset: false,
                }])
            },
        )
        .style_when(
            move || mode.get() == BlurMode::Foreground,
            move |s| {
                let b = (1.0 + brightness.get().clamp(-1.0, 1.0)).clamp(0.0, 2.0);
                let c = contrast.get().clamp(0.0, 3.0);
                let sat = saturation.get().clamp(0.0, 3.0);
                s.brightness(b).contrast(c).saturate(sat)
            },
        )
        .text_color(move || t.color(ON_SURFACE))
        .child(mode_layer)
        .child(props.children)
        .child(ios_foreground_blur_overlay)
        .child(edge_bevel_overlay)
}

/// The props of [`BgEffectSurface`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BgEffectSurfaceProps {
    /// Effect palette variant (`"os3"` default or `"os2"`, exact `BgEffectConfig.kt`).
    #[prop(default)]
    pub variant: Prop<BgEffectVariant>,
    /// Gently animates the atmospheric mesh gradient (`true` default).
    #[prop(default = true)]
    pub dynamic: Prop<bool>,
    /// Child content rendered over the atmospheric backdrop.
    pub children: Prop<Children>,
}

/// Exact `BgEffectConfig.kt` aurora preset data (`OS2_PHONE/PAD_*` & `OS3_PHONE/PAD_*`) with
/// upstream `colorInterpPeriod * 500ms` OS3 palette cycle.
#[derive(Clone, Copy)]
struct AuroraPreset {
    points: [(f32, f32); 4],
    point_offset: f32,
    period_s: f32,
    c1: [[f32; 4]; 4],
    c2: [[f32; 4]; 4],
    c3: [[f32; 4]; 4],
    base_rgb: [f32; 3],
}

const OS3_PHONE_LIGHT: AuroraPreset = AuroraPreset {
    points: [(0.80, 0.20), (0.80, 0.90), (0.20, 0.90), (0.20, 0.20)],
    point_offset: 0.20,
    period_s: 2.5,
    c1: [
        [1.00, 0.90, 0.94, 0.95],
        [1.00, 0.84, 0.89, 0.95],
        [0.97, 0.73, 0.82, 0.95],
        [0.64, 0.65, 0.98, 0.95],
    ],
    c2: [
        [0.58, 0.74, 1.00, 0.95],
        [1.00, 0.90, 0.93, 0.95],
        [0.74, 0.76, 1.00, 0.95],
        [0.97, 0.77, 0.84, 0.95],
    ],
    c3: [
        [0.98, 0.86, 0.90, 0.95],
        [0.60, 0.73, 0.98, 0.95],
        [0.92, 0.93, 1.00, 0.95],
        [0.56, 0.69, 1.00, 0.95],
    ],
    base_rgb: [0.95, 0.95, 0.98],
};

const OS3_PAD_LIGHT: AuroraPreset = AuroraPreset {
    points: [(0.80, 0.20), (0.80, 0.90), (0.20, 0.90), (0.20, 0.20)],
    point_offset: 0.20,
    period_s: 3.5,
    c1: [
        [0.99, 0.77, 0.86, 0.95],
        [0.74, 0.76, 1.00, 0.95],
        [0.72, 0.74, 1.00, 0.95],
        [0.98, 0.76, 0.80, 0.95],
    ],
    c2: [
        [0.66, 0.75, 1.00, 0.95],
        [1.00, 0.86, 0.91, 0.95],
        [0.74, 0.76, 1.00, 0.95],
        [0.97, 0.77, 0.84, 0.95],
    ],
    c3: [
        [0.97, 0.79, 0.85, 0.95],
        [0.65, 0.68, 0.98, 0.95],
        [0.66, 0.77, 1.00, 0.95],
        [0.72, 0.73, 0.98, 0.95],
    ],
    base_rgb: [0.95, 0.95, 0.98],
};

const OS3_PHONE_DARK: AuroraPreset = AuroraPreset {
    points: [(0.80, 0.20), (0.80, 0.90), (0.20, 0.90), (0.20, 0.20)],
    point_offset: 0.40,
    period_s: 4.0,
    c1: [
        [0.20, 0.06, 0.88, 0.48],
        [0.30, 0.14, 0.55, 0.58],
        [0.00, 0.64, 0.96, 0.55],
        [0.11, 0.16, 0.83, 0.48],
    ],
    c2: [
        [0.07, 0.15, 0.79, 0.56],
        [0.62, 0.21, 0.67, 0.56],
        [0.06, 0.25, 0.84, 0.56],
        [0.00, 0.20, 0.78, 0.56],
    ],
    c3: [
        [0.58, 0.30, 0.74, 0.48],
        [0.27, 0.18, 0.60, 0.56],
        [0.66, 0.26, 0.62, 0.56],
        [0.12, 0.16, 0.70, 0.64],
    ],
    base_rgb: [0.02, 0.03, 0.08],
};

const OS3_PAD_DARK: AuroraPreset = AuroraPreset {
    points: [(0.80, 0.20), (0.80, 0.90), (0.20, 0.90), (0.20, 0.20)],
    point_offset: 0.20,
    period_s: 3.5,
    c1: [
        [0.66, 0.26, 0.62, 0.48],
        [0.06, 0.25, 0.84, 0.56],
        [0.00, 0.64, 0.96, 0.55],
        [0.14, 0.18, 0.55, 0.56],
    ],
    c2: [
        [0.07, 0.15, 0.79, 0.56],
        [0.11, 0.16, 0.83, 0.56],
        [0.06, 0.25, 0.84, 0.56],
        [0.66, 0.26, 0.62, 0.56],
    ],
    c3: [
        [0.58, 0.30, 0.74, 0.56],
        [0.11, 0.16, 0.83, 0.56],
        [0.66, 0.26, 0.62, 0.56],
        [0.27, 0.18, 0.60, 0.64],
    ],
    base_rgb: [0.02, 0.03, 0.08],
};

const OS2_LIGHT_C: [[f32; 4]; 4] = [
    [0.57, 0.76, 0.98, 0.95],
    [0.98, 0.85, 0.68, 0.95],
    [0.98, 0.75, 0.93, 0.92],
    [0.73, 0.70, 0.98, 0.88],
];

const OS2_PHONE_LIGHT: AuroraPreset = AuroraPreset {
    points: [(0.67, 0.42), (0.69, 0.75), (0.14, 0.71), (0.14, 0.27)],
    point_offset: 0.10,
    period_s: 100.0,
    c1: OS2_LIGHT_C,
    c2: OS2_LIGHT_C,
    c3: OS2_LIGHT_C,
    base_rgb: [0.96, 0.95, 0.98],
};

const OS2_PAD_LIGHT: AuroraPreset = AuroraPreset {
    points: [(0.67, 0.37), (0.54, 0.66), (0.37, 0.71), (0.28, 0.26)],
    point_offset: 0.10,
    period_s: 100.0,
    c1: OS2_LIGHT_C,
    c2: OS2_LIGHT_C,
    c3: OS2_LIGHT_C,
    base_rgb: [0.96, 0.95, 0.98],
};

const OS2_DARK_C: [[f32; 4]; 4] = [
    [0.00, 0.31, 0.58, 0.78],
    [0.53, 0.29, 0.15, 0.78],
    [0.46, 0.06, 0.27, 0.78],
    [0.16, 0.12, 0.45, 0.78],
];

const OS2_PHONE_DARK: AuroraPreset = AuroraPreset {
    points: [(0.63, 0.50), (0.69, 0.75), (0.17, 0.66), (0.14, 0.24)],
    point_offset: 0.10,
    period_s: 100.0,
    c1: OS2_DARK_C,
    c2: OS2_DARK_C,
    c3: OS2_DARK_C,
    base_rgb: [0.02, 0.03, 0.07],
};

const OS2_PAD_DARK: AuroraPreset = AuroraPreset {
    points: [(0.55, 0.42), (0.56, 0.75), (0.40, 0.59), (0.43, 0.09)],
    point_offset: 0.10,
    period_s: 100.0,
    c1: OS2_DARK_C,
    c2: OS2_DARK_C,
    c3: OS2_DARK_C,
    base_rgb: [0.02, 0.03, 0.07],
};

#[inline]
fn select_aurora_preset(
    variant: BgEffectVariant,
    is_dark: bool,
    is_phone: bool,
) -> &'static AuroraPreset {
    match (variant, is_dark, is_phone) {
        (BgEffectVariant::Os3, false, true) => &OS3_PHONE_LIGHT,
        (BgEffectVariant::Os3, false, false) => &OS3_PAD_LIGHT,
        (BgEffectVariant::Os3, true, true) => &OS3_PHONE_DARK,
        (BgEffectVariant::Os3, true, false) => &OS3_PAD_DARK,
        (BgEffectVariant::Os2, false, true) => &OS2_PHONE_LIGHT,
        (BgEffectVariant::Os2, false, false) => &OS2_PAD_LIGHT,
        (BgEffectVariant::Os2, true, true) => &OS2_PHONE_DARK,
        (BgEffectVariant::Os2, true, false) => &OS2_PAD_DARK,
    }
}

#[inline]
fn rgba_f32(c: [f32; 4]) -> Rgba {
    let u = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    rgba((u(c[0]) << 24) | (u(c[1]) << 16) | (u(c[2]) << 8) | u(c[3]))
}

fn cycle_palette(preset: &AuroraPreset, idx: usize) -> &[[f32; 4]; 4] {
    match idx % 4 {
        1 => &preset.c1,
        3 => &preset.c3,
        _ => &preset.c2,
    }
}

fn sample_blob_color(preset: &AuroraPreset, stage: f32, blob_idx: usize) -> [f32; 4] {
    let s = stage.max(0.0);
    let base = s.floor() as usize;
    let frac = s - (base as f32);
    let a = cycle_palette(preset, base)[blob_idx];
    let b = cycle_palette(preset, base + 1)[blob_idx];
    [
        a[0] + (b[0] - a[0]) * frac,
        a[1] + (b[1] - a[1]) * frac,
        a[2] + (b[2] - a[2]) * frac,
        a[3] + (b[3] - a[3]) * frac,
    ]
}

#[derive(Clone, Copy)]
struct AuroraState {
    time_s: f32,
    period_accum_s: f32,
    stage_target: f32,
    stage: SpringChannel,
}

impl AuroraState {
    fn new(dynamic_on: bool) -> Self {
        let s = if dynamic_on { 1.0 } else { 0.0 };
        Self {
            time_s: 0.0,
            period_accum_s: 0.0,
            stage_target: s,
            stage: SpringChannel::settled(s).with_threshold(0.002),
        }
    }
}

/// Smooth HyperOS OS2/OS3 radial-blob atmospheric aurora backdrop aligned with
/// `BgEffectConfig.kt` + `BgEffectPainter.kt`:
/// - Auto-suspends its `FrameDriver` immediately whenever its enclosing page/tab is
///   inactive (`PageActiveContext`), eliminating background `blur(64px)` GPU burn.
/// - Lively `1.45×` orbital drift + `3.5s` OS3 color-stage cycle (`spring(0.9, 35.0)`).
#[component]
pub fn BgEffectSurface(props: BgEffectSurfaceProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let variant = props.variant;
    let is_dynamic = props.dynamic;
    let page_active_ctx = use_context::<PageActiveContext>();

    let init_w = untracked(|| window().width.0.max(360.0));
    let init_h = untracked(|| window().height.0.max(360.0));
    let init_dark = untracked(|| t.is_dark());
    let init_variant = variant.get_untracked();
    let init_preset = select_aurora_preset(init_variant, init_dark, init_w < 600.0);

    let size_sig = stored((init_w, init_h));
    let state = stored(AuroraState::new(is_dynamic.get_untracked()));
    let driver = FrameDriver::new();

    let blob_pos: [Signal<(f32, f32)>; 4] = std::array::from_fn(|i| signal(init_preset.points[i]));
    let blob_col: [Signal<AdaptiveColor>; 4] = std::array::from_fn(|i| {
        let init_stage = if is_dynamic.get_untracked() { 1.0 } else { 0.0 };
        signal(AdaptiveColor::from(rgba_f32(sample_blob_color(
            init_preset,
            init_stage,
            i,
        ))))
    });
    let blob_diam = signal(680.0_f32);

    let publish =
        move |v: BgEffectVariant, t_s: f32, stage_val: f32, dynamic_on: bool, dark_now: bool| {
            let (w, h) = size_sig.get();
            let active_p = select_aurora_preset(v, dark_now, w < 600.0);
            let diam = (w.max(h) * 1.42).clamp(380.0, 1760.0);
            if (blob_diam.get_untracked() - diam).abs() > 1.0 {
                blob_diam.set(diam);
            }
            let off = if dynamic_on {
                active_p.point_offset
            } else {
                0.0
            };
            for i in 0..4 {
                let (sx, sy) = active_p.points[i];
                let phase = (i as f32) * 0.95;
                let ax = sx + (t_s + sy * 1.6 + phase).sin() * off;
                let ay = sy + (t_s * 0.85 + ax * 1.6 + phase).cos() * off;
                blob_pos[i].set((ax, ay));
                let col = sample_blob_color(active_p, stage_val, i);
                blob_col[i].set(AdaptiveColor::from(rgba_f32(col)));
            }
        };

    // Initial synchronous snapshot
    publish(
        init_variant,
        0.0,
        if is_dynamic.get_untracked() { 1.0 } else { 0.0 },
        is_dynamic.get_untracked(),
        init_dark,
    );

    let cfg_memo = computed(move || {
        let active = page_active_ctx.is_none_or(|c| c.0.get());
        (variant.get(), is_dynamic.get(), active, t.is_dark())
    });
    effect(move || {
        let (v, dyn_on, active, dark_now) = cfg_memo.get();
        untracked(|| {
            if !active {
                driver.stop();
                return;
            }
            if !dyn_on || reduce_motion() {
                driver.stop();
                state.with(|st| {
                    st.time_s = 0.0;
                    st.period_accum_s = 0.0;
                    st.stage_target = 0.0;
                    st.stage.snap(0.0);
                });
                publish(v, 0.0, 0.0, false, dark_now);
                return;
            }
            let (cur_t, cur_stage) = state.with(|st| {
                if st.stage_target < 0.5 {
                    st.stage_target = 1.0;
                }
                st.stage
                    .set_target(st.stage_target, SpringSpec::compose(0.9, 35.0));
                (st.time_s, st.stage.value)
            });
            publish(v, cur_t, cur_stage, true, dark_now);
            driver.start(move |dt| {
                if !page_active_ctx.is_none_or(|c| c.0.get_untracked())
                    || !is_dynamic.get_untracked()
                    || reduce_motion()
                {
                    return false;
                }
                BG_EFFECT_FRAME_COUNT.fetch_add(1, Ordering::Relaxed);
                let cur_v = variant.get_untracked();
                let cur_dark = untracked(|| t.is_dark());
                let period =
                    select_aurora_preset(cur_v, cur_dark, size_sig.get().0 < 600.0).period_s;
                let (t_s, stage_v) = state.with(|st| {
                    // Calibrated lively flow speed matching upstream `BgEffectModifier.kt` (~1.5-2.5s drift).
                    st.time_s += dt * 1.45;
                    st.period_accum_s += dt;
                    if st.period_accum_s >= period {
                        st.period_accum_s -= period;
                        st.stage_target += 1.0;
                        st.stage
                            .set_target(st.stage_target, SpringSpec::compose(0.9, 35.0));
                    }
                    st.stage.step(dt);
                    (st.time_s, st.stage.value)
                });
                publish(cur_v, t_s, stage_v, true, cur_dark);
                true
            });
        });
    });

    let base_bg = move || {
        let is_phone = window().width.0 < 600.0;
        let active_p = select_aurora_preset(variant.get(), t.is_dark(), is_phone);
        let b = active_p.base_rgb;
        AdaptiveColor::from(rgba_f32([b[0], b[1], b[2], 1.0]))
    };

    const BLOB_IDS: [&str; 4] = [
        "bg-effect-blob-0",
        "bg-effect-blob-1",
        "bg-effect-blob-2",
        "bg-effect-blob-3",
    ];

    let mut aurora_stage = view()
        .test_id("bg-effect-stage")
        .absolute()
        .top(px(-96.0))
        .bottom(px(-96.0))
        .left(px(-96.0))
        .right(px(-96.0))
        .bg(base_bg)
        .pointer_events(PointerEvents::None);
    if os() != Os::Ios {
        aurora_stage = aurora_stage.blur(px(64.0));
    }

    for i in 0..4 {
        let pos_sig = blob_pos[i];
        let col_sig = blob_col[i];
        // No `.rounded_full()` clip: radial gradient stops reach 0.0 at 68% (< 1/sqrt(2) ≈ 70.7%),
        // guaranteeing zero circular or rectangular hard edge even without `Filter::Blur` on iOS.
        aurora_stage = aurora_stage.child(
            view()
                .test_id(BLOB_IDS[i])
                .absolute()
                .w(move || px(blob_diam.get()))
                .h(move || px(blob_diam.get()))
                .left(move || {
                    let (w, _) = size_sig.get();
                    let (ax, _) = pos_sig.get();
                    let d = blob_diam.get();
                    px(96.0 + ax * w - d * 0.5)
                })
                .top(move || {
                    let (_, h) = size_sig.get();
                    let (_, ay) = pos_sig.get();
                    let d = blob_diam.get();
                    px(96.0 + ay * h - d * 0.5)
                })
                .bg_radial()
                .gradient_from(move || col_sig.get())
                .gradient_via(move || col_sig.get().opacity(0.36))
                .gradient_via_position(percentage(0.34))
                .gradient_to(AdaptiveColor::TRANSPARENT)
                .gradient_to_position(percentage(0.68))
                .pointer_events(PointerEvents::None),
        );
    }

    view()
        .test_id("bg-effect-root")
        .relative()
        .overflow_hidden()
        .bg(base_bg)
        .on_layout(move |b: &Bounds<Points>| {
            let w = b.size.width.0.max(120.0);
            let h = b.size.height.0.max(120.0);
            let (pw, ph) = size_sig.get();
            if (pw - w).abs() > 1.0 || (ph - h).abs() > 1.0 {
                size_sig.replace((w, h));
                let (t_s, stage_v) = state.with(|st| (st.time_s, st.stage.value));
                publish(
                    variant.get_untracked(),
                    t_s,
                    stage_v,
                    is_dynamic.get_untracked(),
                    untracked(|| t.is_dark()),
                );
            }
        })
        .child(aurora_stage)
        .child(props.children)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum_rgb(rgb: [f32; 3]) -> f32 {
        0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
    }

    fn composited_lum(rgba: [f32; 4], base: [f32; 3]) -> f32 {
        let a = rgba[3].clamp(0.0, 1.0);
        let r = rgba[0] * a + base[0] * (1.0 - a);
        let g = rgba[1] * a + base[1] * (1.0 - a);
        let b = rgba[2] * a + base[2] * (1.0 - a);
        lum_rgb([r, g, b])
    }

    #[test]
    fn dark_aurora_presets_are_significantly_darker_than_light() {
        for variant in [BgEffectVariant::Os2, BgEffectVariant::Os3] {
            for is_phone in [true, false] {
                let light = select_aurora_preset(variant, false, is_phone);
                let dark = select_aurora_preset(variant, true, is_phone);
                assert!(
                    lum_rgb(dark.base_rgb) < 0.12 && lum_rgb(light.base_rgb) > 0.90,
                    "variant={variant:?} phone={is_phone}: dark base must be deep dark"
                );
                for stage in [0.0_f32, 1.0, 2.0, 3.0] {
                    for i in 0..4 {
                        let lc = sample_blob_color(light, stage, i);
                        let dc = sample_blob_color(dark, stage, i);
                        let l_lum = composited_lum(lc, light.base_rgb);
                        let d_lum = composited_lum(dc, dark.base_rgb);
                        assert!(
                            d_lum < l_lum - 0.35,
                            "variant={variant:?} phone={is_phone} stage={stage} blob={i}: dark lum {d_lum:.3} must be much darker than light lum {l_lum:.3}"
                        );
                    }
                }
            }
        }
    }
}
