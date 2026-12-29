//! `ColorPicker`: 1:1 port of `compose-miuix-ui/miuix` `ColorPicker.kt` and
//! `Transforms.kt` supporting all 4 upstream color spaces (`HSV`, `OKHSV`,
//! `OKLAB`, `OKLCH`), `26px` capsule tracks with `13px`-inset clamped gradients,
//! `20px` white-ring (`6px` stroke) thumbs bounded strictly inside `[R, W - R]`,
//! and optional `RGBA:` readout + `HEX: #` ARGB input (`ColorPickerSection.kt`).
//!
//! No invented preset color balls or extra preview swatches.

use std::f32::consts::{PI, TAU};

use nsh_core::{Color, TouchEvent, element::input as host_input, prelude::*};

use crate::{
    components::{
        color_palette::{
            COLOR_SLIDER_THUMB_SIZE, checkerboard_src, color_slider_value_at, format_argb_upper,
            format_css_hex, format_rgba_readout, hsv_to_rgb, parse_hex_rgba, rgb_to_hsv,
            rgba_from_bytes,
        },
        nav_transition::HorizontalLockGuard,
    },
    foundation::{
        motion,
        typography::{line_height, miuix_input_font_family},
    },
    theme::{
        semantic::{
            CHECKERBOARD_DARK, CHECKERBOARD_LIGHT, ON_PRIMARY, ON_SURFACE, ON_SURFACE_CONTAINER,
            OUTLINE, PRIMARY, RADIUS_FULL, RADIUS_LG, SECONDARY_CONTAINER, SURFACE_CONTAINER_HIGH,
            TEXT_BODY1,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// ColorPicker preview bar height (`26px`, exact `ColorPicker.kt:233`).
    COLOR_PICKER_PREVIEW_HEIGHT: Length = "color-picker-preview-height" => |t| t.px(26.0),
    /// ColorPicker channel slider track height (`26px`, exact `ColorPicker.kt:1598`).
    COLOR_PICKER_SLIDER_HEIGHT: Length = "color-picker-slider-height" => |t| t.px(26.0),
    /// ColorPicker slider thumb white ring color (`on-primary`).
    COLOR_PICKER_THUMB_BORDER: Color = "color-picker-thumb-border" => |t| t.color(ON_PRIMARY),
    /// ColorPicker hairline border (`outline`).
    COLOR_PICKER_SWATCH_BORDER: Color = "color-picker-swatch-border" => |t| t.color(OUTLINE),
    /// ColorPicker checkerboard tint (`surface-container-high`).
    COLOR_PICKER_CHECKER: Color = "color-picker-checker" => |t| t.color(SURFACE_CONTAINER_HIGH),
    /// ColorPicker thumb glow shadow (`rgba(0, 0, 0, 0.25)`, exact `ColorPicker.kt:1690`).
    COLOR_PICKER_THUMB_SHADOW: Color = "color-picker-thumb-shadow" => |t| t.css("rgba(0, 0, 0, 0.25)"),
}

/// Color space used by [`ColorPicker`] (`ColorPicker.kt:1740-1745`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ColorSpace {
    /// Classic HSV (`Hue`, `Saturation`, `Value`, `Alpha`).
    #[default]
    Hsv,
    /// Perceptual Björn Ottosson OkHSV (`Hue`, `Saturation`, `Value`, `Alpha`).
    Okhsv,
    /// Perceptual OkLab (`L`, `a`, `b`, `Alpha`).
    Oklab,
    /// Cylindrical perceptual OkLCH (`Hue`, `L`, `C`, `Alpha`).
    Oklch,
}

nsh_core::static_reactive!(ColorSpace: ColorSpace);

// ── Exact `Transforms.kt` Color Space Conversions ────────────────────────────

#[inline]
fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[inline]
fn srgb_to_linear(a: f32) -> f32 {
    if a > 0.04045 {
        ((a + 0.055) / 1.055).powf(2.4)
    } else {
        a / 12.92
    }
}

#[inline]
fn linear_to_srgb(a: f32) -> f32 {
    let a = a.clamp(0.0, 1.0);
    if a <= 0.0031308 {
        12.92 * a
    } else {
        1.055 * a.powf(0.416_666_66) - 0.055
    }
}

fn rgb_to_oklab(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = f32::from(r) / 255.0;
    let gf = f32::from(g) / 255.0;
    let bf = f32::from(b) / 255.0;
    let l = (0.41222147 * rf + 0.53633255 * gf + 0.05144599 * bf).cbrt();
    let m = (0.2119035 * rf + 0.6806995 * gf + 0.10739696 * bf).cbrt();
    let s = (0.08830246 * rf + 0.28171885 * gf + 0.6299787 * bf).cbrt();
    (
        (0.21045426 * l + 0.7936178 * m - 0.004072047 * s).clamp(0.0, 1.0),
        (1.9779985 * l - 2.4285922 * m + 0.4505937 * s).clamp(-0.4, 0.4),
        (0.025904037 * l + 0.78277177 * m - 0.80867577 * s).clamp(-0.4, 0.4),
    )
}

fn oklab_to_rgb(l: f32, a: f32, b: f32) -> (u8, u8, u8) {
    let l1 = l + 0.39633778 * a + 0.21580376 * b;
    let m1 = l - 0.10556135 * a - 0.06385417 * b;
    let s1 = l - 0.08948418 * a - 1.2914855 * b;
    let l3 = l1 * l1 * l1;
    let m3 = m1 * m1 * m1;
    let s3 = s1 * s1 * s1;
    (
        to_u8(4.0767417 * l3 - 3.3077116 * m3 + 0.23096993 * s3),
        to_u8(-1.268438 * l3 + 2.6097574 * m3 - 0.3413194 * s3),
        to_u8(-0.0041960863 * l3 - 0.7034186 * m3 + 1.7076147 * s3),
    )
}

fn rgb_to_oklch(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (l, a, bv) = rgb_to_oklab(r, g, b);
    let c = (a * a + bv * bv).sqrt().clamp(0.0, 0.4);
    let mut h = bv.atan2(a).to_degrees();
    if h < 0.0 {
        h += 360.0;
    }
    (l, c, h.rem_euclid(360.0))
}

fn oklch_to_rgb(l: f32, c: f32, h_deg: f32) -> (u8, u8, u8) {
    let rad = h_deg.rem_euclid(360.0).to_radians();
    oklab_to_rgb(l.clamp(0.0, 1.0), c * rad.cos(), c * rad.sin())
}

fn linear_srgb_to_oklab(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let l = (0.41222147 * r + 0.53633255 * g + 0.05144599 * b).cbrt();
    let m = (0.2119035 * r + 0.6806995 * g + 0.10739696 * b).cbrt();
    let s = (0.08830246 * r + 0.28171885 * g + 0.6299787 * b).cbrt();
    (
        0.21045426 * l + 0.7936178 * m - 0.004072047 * s,
        1.9779985 * l - 2.4285922 * m + 0.4505937 * s,
        0.025904037 * l + 0.78277177 * m - 0.80867577 * s,
    )
}

fn oklab_to_linear_srgb(l: f32, a: f32, b: f32) -> (f32, f32, f32) {
    let l1 = l + 0.39633778 * a + 0.21580376 * b;
    let m1 = l - 0.10556135 * a - 0.06385417 * b;
    let s1 = l - 0.08948418 * a - 1.2914855 * b;
    let l3 = l1 * l1 * l1;
    let m3 = m1 * m1 * m1;
    let s3 = s1 * s1 * s1;
    (
        4.0767417 * l3 - 3.3077116 * m3 + 0.23096993 * s3,
        -1.268438 * l3 + 2.6097574 * m3 - 0.3413194 * s3,
        -0.0041960863 * l3 - 0.7034186 * m3 + 1.7076147 * s3,
    )
}

fn toe(x: f32) -> f32 {
    let k1 = 0.206_f32;
    let k2 = 0.03_f32;
    let k3 = (1.0 + k1) / (1.0 + k2);
    0.5 * (k3 * x - k1 + ((k3 * x - k1).powi(2) + 4.0 * k2 * k3 * x).max(0.0).sqrt())
}

fn toe_inv(x: f32) -> f32 {
    let k1 = 0.206_f32;
    let k2 = 0.03_f32;
    let k3 = (1.0 + k1) / (1.0 + k2);
    (x * x + k1 * x) / (k3 * (x + k2)).max(1e-6)
}

fn compute_max_saturation(a: f32, b: f32) -> f32 {
    let (k0, k1, k2, k3, k4, wl, wm, ws) = if -1.8817033 * a - 0.8093649 * b > 1.0 {
        (
            1.1908628, 1.7657673, 0.5966264, 0.755152, 0.5677124, 4.0767417, -3.3077116, 0.23096993,
        )
    } else if 1.814441 * a - 1.1944528 * b > 1.0 {
        (
            0.73956515,
            -0.45954404,
            0.08285427,
            0.1254107,
            0.14503204,
            -1.268438,
            2.6097574,
            -0.3413194,
        )
    } else {
        (
            1.3573365,
            -0.00915799,
            -1.1513021,
            -0.50559606,
            0.00692167,
            -0.0041960863,
            -0.7034186,
            1.7076147,
        )
    };
    let mut s = k0 + k1 * a + k2 * b + k3 * a * a + k4 * a * b;
    let kl = 0.39633778 * a + 0.21580376 * b;
    let km = -0.10556135 * a - 0.06385417 * b;
    let ks = -0.08948418 * a - 1.2914855 * b;
    let lc = 1.0 + s * kl;
    let mc = 1.0 + s * km;
    let sc = 1.0 + s * ks;
    let f = wl * lc * lc * lc + wm * mc * mc * mc + ws * sc * sc * sc;
    let f1 = 3.0 * (wl * kl * lc * lc + wm * km * mc * mc + ws * ks * sc * sc);
    let f2 = 6.0 * (wl * kl * kl * lc + wm * km * km * mc + ws * ks * ks * sc);
    let denom = f1 * f1 - 0.5 * f * f2;
    if denom.abs() > 1e-6 {
        s -= (f * f1) / denom;
    }
    s
}

fn get_st_max(a: f32, b: f32) -> (f32, f32) {
    let s_cusp = compute_max_saturation(a, b);
    let (r, g, bv) = oklab_to_linear_srgb(1.0, s_cusp * a, s_cusp * b);
    let l_cusp = (1.0 / r.max(g).max(bv).max(1e-6)).cbrt();
    let c_cusp = l_cusp * s_cusp;
    (c_cusp / l_cusp.max(1e-6), c_cusp / (1.0 - l_cusp).max(1e-6))
}

fn rgb_to_okhsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (l, a_lab, b_lab) = linear_srgb_to_oklab(
        srgb_to_linear(f32::from(r) / 255.0),
        srgb_to_linear(f32::from(g) / 255.0),
        srgb_to_linear(f32::from(b) / 255.0),
    );
    let c = (a_lab * a_lab + b_lab * b_lab).sqrt();
    if l <= 1e-5 {
        return (0.0, 0.0, 0.0);
    }
    if c <= 1e-5 {
        return (0.0, 0.0, toe(l).clamp(0.0, 1.0));
    }
    let a = a_lab / c;
    let bv = b_lab / c;
    let h = (0.5 + (0.5 * (-b_lab).atan2(-a_lab)) / PI).rem_euclid(1.0);
    let (s_max, t_max) = get_st_max(a, bv);
    let s0 = 0.5_f32;
    let k = 1.0 - s0 / s_max.max(1e-6);
    let t = t_max / (c + l * t_max).max(1e-6);
    let lv = (t * l).max(1e-6);
    let cv = t * c;
    let lvt = toe_inv(lv);
    let cvt = (cv * lvt) / lv;
    let (rs, gs, bs) = oklab_to_linear_srgb(lvt, a * cvt, bv * cvt);
    let scale_l = (1.0 / rs.max(gs).max(bs).max(1e-6)).cbrt();
    let l2 = toe(l / scale_l.max(1e-6));
    let v = (l2 / lv).clamp(0.0, 1.0);
    let s = (((s0 + t_max) * cv) / (t_max * s0 + t_max * k * cv).max(1e-6)).clamp(0.0, 1.0);
    (h, s, v)
}

fn okhsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let v = v.clamp(0.0, 1.0);
    let s = s.clamp(0.0, 1.0);
    if v <= 1e-5 {
        return (0, 0, 0);
    }
    let angle = TAU * h.rem_euclid(1.0);
    let a = angle.cos();
    let b = angle.sin();
    let (s_max, t_max) = get_st_max(a, b);
    let s0 = 0.5_f32;
    let k = 1.0 - s0 / s_max.max(1e-6);
    let denom = (s0 + t_max - t_max * k * s).max(1e-6);
    let lv = (1.0 - (s * s0) / denom).max(1e-6);
    let cv = (s * t_max * s0) / denom;
    let l_raw = (v * lv).max(1e-6);
    let c_raw = v * cv;
    let lvt = toe_inv(lv);
    let cvt = (cv * lvt) / lv;
    let l_new = toe_inv(l_raw);
    let mut c = (c_raw * l_new) / l_raw;
    let mut l = l_new;
    let (rs, gs, bs) = oklab_to_linear_srgb(lvt, a * cvt, b * cvt);
    let scale_l = (1.0 / rs.max(gs).max(bs).max(1e-6)).cbrt();
    l *= scale_l;
    c *= scale_l;
    let (lr, lg, lb) = oklab_to_linear_srgb(l, c * a, c * b);
    (
        to_u8(linear_to_srgb(lr)),
        to_u8(linear_to_srgb(lg)),
        to_u8(linear_to_srgb(lb)),
    )
}

fn parse_css_rgba(input: &str) -> Option<(u8, u8, u8, u8)> {
    if let Some(bytes) = parse_hex_rgba(input, false) {
        return Some(bytes);
    }
    let c = Color::parse(input)?;
    let r = Rgba::from(c);
    Some((to_u8(r.r), to_u8(r.g), to_u8(r.b), to_u8(r.a)))
}

/// Converts `(r, g, b)` to normalized `[0..1, 0..1, 0..1]` channel coordinates for `space`.
fn rgb_to_channels(space: ColorSpace, r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    match space {
        ColorSpace::Hsv => {
            let (h, s, v) = rgb_to_hsv(r, g, b);
            ((h / 360.0).clamp(0.0, 1.0), s, v)
        }
        ColorSpace::Okhsv => rgb_to_okhsv(r, g, b),
        ColorSpace::Oklab => {
            let (l, a, bv) = rgb_to_oklab(r, g, b);
            (
                l.clamp(0.0, 1.0),
                ((a + 0.3) / 0.6).clamp(0.0, 1.0),
                ((bv + 0.3) / 0.6).clamp(0.0, 1.0),
            )
        }
        ColorSpace::Oklch => {
            let (l, c, h) = rgb_to_oklch(r, g, b);
            (
                (h / 360.0).clamp(0.0, 1.0),
                l.clamp(0.0, 1.0),
                (c / 0.4).clamp(0.0, 1.0),
            )
        }
    }
}

/// Converts normalized `[0..1, 0..1, 0..1]` channel coordinates for `space` to `(r, g, b)`.
fn channels_to_rgb(space: ColorSpace, c0: f32, c1: f32, c2: f32) -> (u8, u8, u8) {
    let c0 = c0.clamp(0.0, 1.0);
    let c1 = c1.clamp(0.0, 1.0);
    let c2 = c2.clamp(0.0, 1.0);
    match space {
        ColorSpace::Hsv => hsv_to_rgb(c0 * 360.0, c1, c2),
        ColorSpace::Okhsv => okhsv_to_rgb(c0, c1, c2),
        ColorSpace::Oklab => oklab_to_rgb(c0, c1 * 0.6 - 0.3, c2 * 0.6 - 0.3),
        ColorSpace::Oklch => oklch_to_rgb(c1, c2 * 0.4, c0 * 360.0),
    }
}

/// The props of [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorPickerProps {
    /// Controlled CSS color string (`"#3482ff"` or `"#3482ff80"`). Omit for uncontrolled mode.
    pub value: Prop<Option<SharedString>>,
    /// Initial CSS color string when uncontrolled (`"#3482ff"` by default).
    #[prop(default = SharedString::from("#3482ff"))]
    pub default_value: Prop<SharedString>,
    /// Color space (`"hsv"`, `"okhsv"`, `"oklab"`, or `"oklch"`; `"hsv"` default).
    #[prop(default)]
    pub color_space: Prop<ColorSpace>,
    /// Shows the `RGBA: R, G, B, A` line above the sliders (`false` by default).
    #[prop(default)]
    pub show_rgba: Prop<bool>,
    /// Shows the plain `26px` preview capsule (`false` by default, exact `ColorPickerSection.kt`).
    #[prop(default)]
    pub show_preview: Prop<bool>,
    /// Shows the Alpha opacity slider (`true` by default).
    #[prop(default = true)]
    pub show_alpha: Prop<bool>,
    /// Shows the full-width `HEX: #` ARGB input below the sliders (`false` by default).
    #[prop(default)]
    pub show_hex: Prop<bool>,
    /// Disables all slider and text interactions.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorPickerEvent {
    /// Emitted continuously while dragging a slider or editing HEX (`#rrggbb` or `#rrggbbaa`).
    #[args(value)]
    Change(SharedString),
    /// Emitted once when dragging finishes (`#rrggbb` or `#rrggbbaa`).
    #[args(value)]
    ChangeEnd(SharedString),
}

/// Renders a multi-stop horizontal gradient inset by `13px` (`R = H / 2`) with clamped
/// semicircular caps (`ColorPicker.kt:1615-1621`).
fn multi_stop_track(stops: Vec<Rgba>) -> AnyElement {
    let first = *stops.first().unwrap_or(&rgba(0x000000ff));
    let last = *stops.last().unwrap_or(&rgba(0xffffffff));
    let mut mid = view()
        .flex_1()
        .h_full()
        .flex_row()
        .gap(px(0.0))
        .pointer_events(PointerEvents::None);
    for pair in stops.windows(2) {
        mid = mid.child(
            view()
                .flex_1()
                .h_full()
                .bg_linear(deg(90.0))
                .gradient_from(AdaptiveColor::from(pair[0]))
                .gradient_to(AdaptiveColor::from(pair[1])),
        );
    }
    view()
        .absolute()
        .inset_0()
        .flex_row()
        .gap(px(0.0))
        .pointer_events(PointerEvents::None)
        .child(view().w(px(13.0)).h_full().bg(AdaptiveColor::from(first)))
        .child(mid)
        .child(view().w(px(13.0)).h_full().bg(AdaptiveColor::from(last)))
        .into_element()
}

#[allow(clippy::too_many_arguments)]
fn capsule_channel_slider(
    t: crate::theme::Theme,
    label: &'static str,
    track_id: &'static str,
    thumb_id: &'static str,
    disabled: Prop<bool>,
    value_fn: impl Fn() -> f32 + Copy + 'static,
    on_input: impl Fn(f32) + Copy + 'static,
    on_commit: impl Fn(f32) + Copy + 'static,
    track_fill: impl IntoElement,
) -> impl IntoElement {
    let track_w = signal(0.0_f32);
    let track_h = signal(26.0_f32);
    let init_pos = untracked(value_fn).clamp(0.0, 1.0);
    let thumb_pos = signal(init_pos);
    let thumb_spring = stored(motion::SpringChannel::settled(init_pos).with_threshold(0.001));
    let thumb_driver = motion::FrameDriver::new();
    let is_dragging = stored(false);
    let val_memo = computed(move || value_fn().clamp(0.0, 1.0));
    let first_sync = stored(true);
    effect(move || {
        let next = val_memo.get();
        if first_sync.get() {
            first_sync.replace(false);
            return;
        }
        untracked(|| {
            if is_dragging.get() || reduce_motion() {
                thumb_driver.stop();
                thumb_spring.with(|s| s.snap(next));
                thumb_pos.set(next);
            } else {
                thumb_spring.with(|s| s.set_target(next, motion::SpringSpec::folme(0.85, 0.22)));
                thumb_driver.start(move |dt| {
                    let (v, moving) = thumb_spring.with(|s| {
                        let m = s.step(dt);
                        (s.value.clamp(0.0, 1.0), m)
                    });
                    thumb_pos.set(v);
                    moving
                });
            }
        });
    });

    // Exact `ColorPicker.kt:1687-1690`: 6dp white ring + centered 2dp spread glow (`offset_y = 0`).
    let ring_shadow = {
        let sh = t.color(COLOR_PICKER_THUMB_SHADOW);
        vec![BoxShadow {
            offset_x: px(0.0),
            offset_y: px(0.0),
            blur: px(4.0),
            spread: px(2.0),
            color: sh.light.into(),
            inset: false,
        }]
    };

    let map_x = move |x: f32| {
        let h_px = track_h.get_untracked().max(COLOR_SLIDER_THUMB_SIZE);
        let w = track_w.get_untracked().max(h_px);
        color_slider_value_at(x, w, h_px)
    };

    view()
        .test_id(track_id)
        .relative()
        .w_full()
        .h(move || t.length(COLOR_PICKER_SLIDER_HEIGHT))
        .rounded(move || t.length(RADIUS_FULL))
        .overflow_hidden()
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .label(label)
        .on_touch({
            let hlock = HorizontalLockGuard::new();
            move |ev: &TouchEvent| hlock.on_touch(ev.phase, !disabled.get_untracked())
        })
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 1.0 {
                track_w.set(b.size.width.0);
            }
            if b.size.height.0 > 1.0 {
                track_h.set(b.size.height.0);
            }
        })
        .claim_touches(TouchClaim::on_start().ask(move |req: &ClaimRequest| {
            if !disabled.get_untracked() {
                req.claim();
            }
        }))
        .keep_touches(true)
        .on_responder_grant(move |ev: &ResponderEvent| {
            if !disabled.get_untracked() {
                is_dragging.replace(false);
                on_input(map_x(ev.location.x.0));
            }
        })
        .on_responder_move(move |ev: &ResponderEvent| {
            if !disabled.get_untracked() {
                is_dragging.replace(true);
                let frac = map_x(ev.location.x.0);
                thumb_driver.stop();
                thumb_spring.with(|s| s.snap(frac));
                thumb_pos.set(frac);
                on_input(frac);
            }
        })
        .on_responder_release(move |ev: &ResponderEvent| {
            if !disabled.get_untracked() {
                is_dragging.replace(false);
                on_commit(map_x(ev.location.x.0));
            }
        })
        .on_responder_terminate(move |_ev: &ResponderEvent| {
            if !disabled.get_untracked() {
                is_dragging.replace(false);
                on_commit(untracked(value_fn));
            }
        })
        .child(track_fill)
        .child(
            view()
                .absolute()
                .inset_0()
                .rounded(move || t.length(RADIUS_FULL))
                .border(px(0.5))
                .border_color(move || t.color(COLOR_PICKER_SWATCH_BORDER).opacity(0.25))
                .pointer_events(PointerEvents::None),
        )
        .child(
            // Inset `[margin .. W - margin - THUMB]` rail so `left(relative(t))` places the 20px thumb
            // strictly inside `[margin .. W - margin]` (center in `[R .. W - R]`) on frame 0 with zero transform offset.
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(move || px(((track_h.get() - COLOR_SLIDER_THUMB_SIZE) * 0.5).max(0.0)))
                .right(move || {
                    px(((track_h.get() - COLOR_SLIDER_THUMB_SIZE) * 0.5).max(0.0)
                        + COLOR_SLIDER_THUMB_SIZE)
                })
                .pointer_events(PointerEvents::None)
                .child(
                    view()
                        .test_id(thumb_id)
                        .absolute()
                        .top(move || px(((track_h.get() - COLOR_SLIDER_THUMB_SIZE) * 0.5).max(0.0)))
                        .left(move || relative(thumb_pos.get().clamp(0.0, 1.0)))
                        .w(px(COLOR_SLIDER_THUMB_SIZE))
                        .h(px(COLOR_SLIDER_THUMB_SIZE))
                        .rounded(move || t.length(RADIUS_FULL))
                        .border(px(6.0))
                        .border_color(move || t.color(COLOR_PICKER_THUMB_BORDER))
                        .shadow(ring_shadow)
                        .pointer_events(PointerEvents::None),
                ),
        )
}

/// Miuix multi-colorspace (`HSV` / `OKHSV` / `OKLAB` / `OKLCH`) color picker aligned 1:1
/// with `ColorPicker.kt` and `ColorPickerSection.kt`.
#[component]
pub fn ColorPicker(props: ColorPickerProps, cx: Scope<ColorPickerEvent>) -> impl IntoElement {
    let t = theme();
    let disabled = props.disabled;
    let space = props.color_space.get_untracked();

    let initial_str = props
        .value
        .get_untracked()
        .unwrap_or_else(|| props.default_value.get_untracked());
    let (ir, ig, ib, ia) = parse_css_rgba(&initial_str).unwrap_or((52, 130, 255, 255));
    let (i0, i1, i2) = rgb_to_channels(space, ir, ig, ib);

    let ch0 = signal(i0);
    let ch1 = signal(i1);
    let ch2 = signal(i2);
    let alpha = signal(f32::from(ia) / 255.0_f32);
    let hex_draft = signal(format_argb_upper(ir, ig, ib, ia));
    let hex_focused = signal(false);

    // Sync external controlled `value` into channels without clobbering hue at black/white.
    let controlled = props.value;
    effect(move || {
        let ext = controlled.get();
        untracked(|| {
            if let Some(ext) = ext
                && let Some((r, g, b, a)) = parse_css_rgba(&ext)
            {
                let cur_rgb = channels_to_rgb(
                    space,
                    ch0.get_untracked(),
                    ch1.get_untracked(),
                    ch2.get_untracked(),
                );
                let cur_a = (alpha.get_untracked() * 255.0).round() as u8;
                if cur_rgb != (r, g, b) || cur_a != a {
                    let (n0, n1, n2) = rgb_to_channels(space, r, g, b);
                    match space {
                        ColorSpace::Hsv | ColorSpace::Okhsv => {
                            if n1 > 1e-3 && n2 > 1e-3 {
                                ch0.set(n0);
                            }
                            ch1.set(n1);
                            ch2.set(n2);
                        }
                        ColorSpace::Oklch => {
                            if n2 > 1e-3 {
                                ch0.set(n0);
                            }
                            ch1.set(n1);
                            ch2.set(n2);
                        }
                        ColorSpace::Oklab => {
                            ch0.set(n0);
                            ch1.set(n1);
                            ch2.set(n2);
                        }
                    }
                    alpha.set(f32::from(a) / 255.0);
                    if !hex_focused.get_untracked() {
                        hex_draft.set(format_argb_upper(r, g, b, a));
                    }
                }
            }
        });
    });

    let current_bytes = move || {
        let (r, g, b) = channels_to_rgb(space, ch0.get(), ch1.get(), ch2.get());
        let a = (alpha.get().clamp(0.0, 1.0) * 255.0).round() as u8;
        (r, g, b, a)
    };

    let emit_current = move |end: bool| {
        let (r, g, b) = channels_to_rgb(
            space,
            ch0.get_untracked(),
            ch1.get_untracked(),
            ch2.get_untracked(),
        );
        let a = (alpha.get_untracked().clamp(0.0, 1.0) * 255.0).round() as u8;
        if !hex_focused.get_untracked() {
            hex_draft.set(format_argb_upper(r, g, b, a));
        }
        let hex = format_css_hex(r, g, b, a);
        cx.emit(ColorPickerEvent::Change(hex.clone()));
        if end {
            cx.emit(ColorPickerEvent::ChangeEnd(hex));
        }
    };

    let (lbl0, lbl1, lbl2) = match space {
        ColorSpace::Hsv | ColorSpace::Okhsv => ("Hue", "Saturation", "Brightness"),
        ColorSpace::Oklab => ("Lightness", "Axis A", "Axis B"),
        ColorSpace::Oklch => ("Hue", "Lightness", "Chroma"),
    };

    let fill0 = dynamic(move || match space {
        ColorSpace::Hsv => {
            let stops = (0..=6)
                .map(|i| {
                    let (r, g, b) = hsv_to_rgb((i as f32) * 60.0, 1.0, 1.0);
                    rgba_from_bytes(r, g, b, 255)
                })
                .collect();
            multi_stop_track(stops)
        }
        ColorSpace::Okhsv => {
            let stops = (0..=12)
                .map(|i| {
                    let (r, g, b) = okhsv_to_rgb(i as f32 / 12.0, 1.0, 1.0);
                    rgba_from_bytes(r, g, b, 255)
                })
                .collect();
            multi_stop_track(stops)
        }
        ColorSpace::Oklab => {
            let a = ch1.get() * 0.6 - 0.3;
            let bv = ch2.get() * 0.6 - 0.3;
            let stops = (0..=6)
                .map(|i| {
                    let (r, g, b) = oklab_to_rgb(i as f32 / 6.0, a, bv);
                    rgba_from_bytes(r, g, b, 255)
                })
                .collect();
            multi_stop_track(stops)
        }
        ColorSpace::Oklch => {
            let l = ch1.get();
            let c = ch2.get() * 0.4;
            let stops = (0..=12)
                .map(|i| {
                    let (r, g, b) = oklch_to_rgb(l, c, (i as f32 / 12.0) * 360.0);
                    rgba_from_bytes(r, g, b, 255)
                })
                .collect();
            multi_stop_track(stops)
        }
    });

    let fill1 = dynamic(move || match space {
        ColorSpace::Hsv => {
            let (r1, g1, b1) = hsv_to_rgb(ch0.get() * 360.0, 1.0, 1.0);
            multi_stop_track(vec![
                rgba_from_bytes(255, 255, 255, 255),
                rgba_from_bytes(r1, g1, b1, 255),
            ])
        }
        ColorSpace::Okhsv => {
            let h = ch0.get();
            let stops = (0..=6)
                .map(|i| {
                    let (r, g, b) = okhsv_to_rgb(h, i as f32 / 6.0, 1.0);
                    rgba_from_bytes(r, g, b, 255)
                })
                .collect();
            multi_stop_track(stops)
        }
        ColorSpace::Oklab => {
            let l = ch0.get();
            let bv = ch2.get() * 0.6 - 0.3;
            let stops = (0..=6)
                .map(|i| {
                    let a = (i as f32 / 6.0) * 0.6 - 0.3;
                    let (r, g, b) = oklab_to_rgb(l, a, bv);
                    rgba_from_bytes(r, g, b, 255)
                })
                .collect();
            multi_stop_track(stops)
        }
        ColorSpace::Oklch => {
            let h = ch0.get() * 360.0;
            let c = ch2.get() * 0.4;
            let stops = (0..=6)
                .map(|i| {
                    let (r, g, b) = oklch_to_rgb(i as f32 / 6.0, c, h);
                    rgba_from_bytes(r, g, b, 255)
                })
                .collect();
            multi_stop_track(stops)
        }
    });

    let fill2 = dynamic(move || match space {
        ColorSpace::Hsv => {
            let (r1, g1, b1) = hsv_to_rgb(ch0.get() * 360.0, ch1.get(), 1.0);
            multi_stop_track(vec![
                rgba_from_bytes(0, 0, 0, 255),
                rgba_from_bytes(r1, g1, b1, 255),
            ])
        }
        ColorSpace::Okhsv => {
            let h = ch0.get();
            let s = ch1.get();
            let stops = (0..=6)
                .map(|i| {
                    let (r, g, b) = okhsv_to_rgb(h, s, i as f32 / 6.0);
                    rgba_from_bytes(r, g, b, 255)
                })
                .collect();
            multi_stop_track(stops)
        }
        ColorSpace::Oklab => {
            let l = ch0.get();
            let a = ch1.get() * 0.6 - 0.3;
            let stops = (0..=6)
                .map(|i| {
                    let bv = (i as f32 / 6.0) * 0.6 - 0.3;
                    let (r, g, b) = oklab_to_rgb(l, a, bv);
                    rgba_from_bytes(r, g, b, 255)
                })
                .collect();
            multi_stop_track(stops)
        }
        ColorSpace::Oklch => {
            let h = ch0.get() * 360.0;
            let l = ch1.get();
            let stops = (0..=6)
                .map(|i| {
                    let c = (i as f32 / 6.0) * 0.4;
                    let (r, g, b) = oklch_to_rgb(l, c, h);
                    rgba_from_bytes(r, g, b, 255)
                })
                .collect();
            multi_stop_track(stops)
        }
    });

    let slider0 = capsule_channel_slider(
        t,
        lbl0,
        "color-picker-hue-track",
        "color-picker-hue-thumb",
        disabled,
        move || ch0.get().clamp(0.0, 1.0),
        move |frac| {
            ch0.set(frac);
            emit_current(false);
        },
        move |frac| {
            ch0.set(frac);
            emit_current(true);
        },
        fill0,
    );

    let slider1 = capsule_channel_slider(
        t,
        lbl1,
        "color-picker-saturation-track",
        "color-picker-saturation-thumb",
        disabled,
        move || ch1.get().clamp(0.0, 1.0),
        move |frac| {
            ch1.set(frac);
            emit_current(false);
        },
        move |frac| {
            ch1.set(frac);
            emit_current(true);
        },
        fill1,
    );

    let slider2 = capsule_channel_slider(
        t,
        lbl2,
        "color-picker-brightness-track",
        "color-picker-brightness-thumb",
        disabled,
        move || ch2.get().clamp(0.0, 1.0),
        move |frac| {
            ch2.set(frac);
            emit_current(false);
        },
        move |frac| {
            ch2.set(frac);
            emit_current(true);
        },
        fill2,
    );

    let alpha_slider = when(
        move || props.show_alpha.get(),
        move || {
            let alpha_fill = view()
                .absolute()
                .inset_0()
                .pointer_events(PointerEvents::None)
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .bg(move || t.color(CHECKERBOARD_LIGHT))
                        .text_color(move || t.color(CHECKERBOARD_DARK))
                        .child(svg(checkerboard_src).w_full().h_full()),
                )
                .child(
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
                                    let (r, g, b) =
                                        channels_to_rgb(space, ch0.get(), ch1.get(), ch2.get());
                                    AdaptiveColor::from(rgba_from_bytes(r, g, b, 0))
                                })
                                .gradient_to(move || {
                                    let (r, g, b) =
                                        channels_to_rgb(space, ch0.get(), ch1.get(), ch2.get());
                                    AdaptiveColor::from(rgba_from_bytes(r, g, b, 255))
                                }),
                        )
                        .child(view().w(px(13.0)).h_full().bg(move || {
                            let (r, g, b) = channels_to_rgb(space, ch0.get(), ch1.get(), ch2.get());
                            AdaptiveColor::from(rgba_from_bytes(r, g, b, 255))
                        })),
                );

            capsule_channel_slider(
                t,
                "Alpha",
                "color-picker-alpha-track",
                "color-picker-alpha-thumb",
                disabled,
                move || alpha.get().clamp(0.0, 1.0),
                move |frac| {
                    alpha.set(frac);
                    emit_current(false);
                },
                move |frac| {
                    alpha.set(frac);
                    emit_current(true);
                },
                alpha_fill,
            )
        },
    );

    let rgba_row = when(
        move || props.show_rgba.get(),
        move || {
            text(move || {
                let (r, g, b, a) = current_bytes();
                format_rgba_readout(r, g, b, a)
            })
            .text_size(move || t.length(TEXT_BODY1))
            .line_height(move || line_height(t.length(TEXT_BODY1)))
            .text_color(move || t.color(ON_SURFACE))
        },
    );

    // Exact `ColorPicker.kt:230-236`: plain 26dp capsule fill when `show_preview = true`.
    let preview_row = when(
        move || props.show_preview.get(),
        move || {
            view()
                .w_full()
                .h(move || t.length(COLOR_PICKER_PREVIEW_HEIGHT))
                .rounded(move || t.length(RADIUS_FULL))
                .bg(move || {
                    let (r, g, b, a) = current_bytes();
                    AdaptiveColor::from(rgba_from_bytes(r, g, b, a))
                })
        },
    );

    // Exact `ColorPickerSection.kt:114-156`: full-width `HEX: #` ARGB input in 400 Regular (`ON_SURFACE_CONTAINER`).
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
                    .rounded(move || t.length(RADIUS_LG))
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
                                let draft = hex_draft.get_untracked();
                                if draft.len() == 6
                                    && let Some((r, g, b, a)) = parse_hex_rgba(&draft, true)
                                {
                                    let (n0, n1, n2) = rgb_to_channels(space, r, g, b);
                                    ch0.set(n0);
                                    ch1.set(n1);
                                    ch2.set(n2);
                                    alpha.set(f32::from(a) / 255.0);
                                    let hex = format_css_hex(r, g, b, a);
                                    cx.emit(ColorPickerEvent::Change(hex.clone()));
                                    cx.emit(ColorPickerEvent::ChangeEnd(hex));
                                }
                                let (r, g, b, a) = current_bytes();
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
                                    let (n0, n1, n2) = rgb_to_channels(space, r, g, b);
                                    ch0.set(n0);
                                    ch1.set(n1);
                                    ch2.set(n2);
                                    alpha.set(f32::from(a) / 255.0);
                                    let hex = format_css_hex(r, g, b, a);
                                    cx.emit(ColorPickerEvent::Change(hex.clone()));
                                    cx.emit(ColorPickerEvent::ChangeEnd(hex));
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
        .child(rgba_row)
        .child(preview_row)
        .child(slider0)
        .child(slider1)
        .child(slider2)
        .child(alpha_slider)
        .child(hex_row)
}
