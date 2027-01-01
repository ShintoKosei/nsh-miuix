//! Variable-weight TrueType outline decoder and SVG renderer ported 1:1 from
//! `compose-miuix-ui/miuix` `miuix-icons-symbol/.../internal/SymbolOutline.kt`.

use std::{
    fmt::Write as _,
    sync::{Arc, OnceLock},
};

use nsh_core::{
    Color,
    canvas::{CanvasOp, Drawing, FillRule, Num, Paint, PathOp, ViewBoxFit, ViewPaint},
    prelude::*,
};

use super::symbol_data::{SYMBOLS, SymbolSpec};

/// Official `miuix-icons-symbol` weight constants (`SymbolWeights`).
pub const WEIGHT_MIN: f32 = 150.0;
/// Light preset weight (`250`).
pub const WEIGHT_LIGHT: f32 = 250.0;
/// Normal preset weight (`305`).
pub const WEIGHT_NORMAL: f32 = 305.0;
/// Regular default preset weight (`330`).
pub const WEIGHT_REGULAR: f32 = 330.0;
/// Medium preset weight (`430`).
pub const WEIGHT_MEDIUM: f32 = 430.0;
/// Demibold / Semibold preset weight (`500`).
pub const WEIGHT_DEMIBOLD: f32 = 500.0;
/// Maximum bold weight (`700`).
pub const WEIGHT_MAX: f32 = 700.0;

const BASE91_ALPHABET: &[u8] =
    b"!#%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]^_`abcdefghijklmnopqrstuvwxyz{|}~";

const fn build_decode_table() -> [i8; 128] {
    let mut table = [-1i8; 128];
    let mut i = 0;
    while i < BASE91_ALPHABET.len() {
        table[BASE91_ALPHABET[i] as usize] = i as i8;
        i += 1;
    }
    table
}

static BASE91_DECODE: [i8; 128] = build_decode_table();

/// Decoded TrueType glyph outline with pre-resolved `wght` extreme deltas.
struct SymbolOutline {
    contour_ends: Vec<usize>,
    on_curve_bits: Vec<u8>,
    coords: Vec<i16>,
    point_count: usize,
}

impl SymbolOutline {
    #[inline]
    fn is_on_curve(&self, idx: usize) -> bool {
        ((self.on_curve_bits[idx >> 3] >> (idx & 7)) & 1) != 0
    }
}

fn decode_base91(encoded: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity((encoded.len() * 14) / 16 + 4);
    let mut v: i32 = -1;
    let mut b: u32 = 0;
    let mut n: u32 = 0;

    for &byte in encoded.as_bytes() {
        if byte >= 128 {
            continue;
        }
        let d = BASE91_DECODE[byte as usize];
        if d < 0 {
            continue;
        }
        let d = i32::from(d);
        if v < 0 {
            v = d;
        } else {
            v += d * 91;
            b |= (v as u32) << n;
            n += if (v & 8191) > 88 { 13 } else { 14 };
            while n > 7 {
                out.push((b & 0xFF) as u8);
                b >>= 8;
                n -= 8;
            }
            v = -1;
        }
    }
    if v != -1 {
        out.push(((b | ((v as u32) << n)) & 0xFF) as u8);
    }
    out
}

fn decode_outline(encoded: &str) -> SymbolOutline {
    let bytes = decode_base91(encoded);
    let mut pos = 0usize;

    let read_uvarint = |pos: &mut usize| -> u32 {
        let mut result = 0u32;
        let mut shift = 0u32;
        while *pos < bytes.len() {
            let byte = bytes[*pos];
            *pos += 1;
            result |= u32::from(byte & 0x7F) << shift;
            if (byte & 0x80) == 0 {
                break;
            }
            shift += 7;
        }
        result
    };

    let read_svarint = |pos: &mut usize| -> i32 {
        let u = read_uvarint(pos);
        ((u >> 1) as i32) ^ -((u & 1) as i32)
    };

    let contour_count = read_uvarint(&mut pos) as usize;
    let point_count = read_uvarint(&mut pos) as usize;

    let mut contour_ends = Vec::with_capacity(contour_count);
    let mut running = -1i32;
    for _ in 0..contour_count {
        running += read_uvarint(&mut pos) as i32;
        contour_ends.push(running.max(0) as usize);
    }

    let on_curve_len = (point_count + 7) >> 3;
    let end_bits = (pos + on_curve_len).min(bytes.len());
    let on_curve_bits = bytes[pos..end_bits].to_vec();
    pos = end_bits;

    let mut coords = vec![0i16; point_count * 6];
    let mut cur_x = 0i32;
    let mut cur_y = 0i32;
    for i in 0..point_count {
        cur_x += read_svarint(&mut pos);
        cur_y += read_svarint(&mut pos);
        let base = i * 6;
        coords[base] = cur_x as i16;
        coords[base + 1] = cur_y as i16;
    }
    for i in 0..point_count {
        let base = i * 6;
        coords[base + 2] = read_svarint(&mut pos) as i16;
        coords[base + 3] = read_svarint(&mut pos) as i16;
    }
    for i in 0..point_count {
        let base = i * 6;
        coords[base + 4] = read_svarint(&mut pos) as i16;
        coords[base + 5] = read_svarint(&mut pos) as i16;
    }

    SymbolOutline {
        contour_ends,
        on_curve_bits,
        coords,
        point_count,
    }
}

static OUTLINE_CACHE: OnceLock<Box<[OnceLock<SymbolOutline>]>> = OnceLock::new();

fn outline_for(index: usize) -> &'static SymbolOutline {
    let slots = OUTLINE_CACHE.get_or_init(|| {
        (0..SYMBOLS.len())
            .map(|_| OnceLock::new())
            .collect::<Vec<_>>()
            .into_boxed_slice()
    });
    slots[index].get_or_init(|| decode_outline(SYMBOLS[index].encoded))
}

fn advance_width_at(spec: &SymbolSpec, clamped: f32) -> f32 {
    let base = f32::from(spec.advance_width);
    if clamped < WEIGHT_REGULAR {
        let f = (WEIGHT_REGULAR - clamped) / (WEIGHT_REGULAR - WEIGHT_MIN);
        base + f32::from(spec.advance_delta_min) * f
    } else if clamped > WEIGHT_REGULAR {
        let f = (clamped - WEIGHT_REGULAR) / (WEIGHT_MAX - WEIGHT_REGULAR);
        base + f32::from(spec.advance_delta_max) * f
    } else {
        base
    }
}

/// Renders official symbol `SYMBOLS[index]` at continuous weight `weight` (`150..=700`)
/// into a self-contained SVG string using `fill="currentColor"`.
pub fn render_symbol_svg(index: usize, weight: f32) -> String {
    let spec = &SYMBOLS[index];
    let outline = outline_for(index);

    let clamped = weight.clamp(WEIGHT_MIN, WEIGHT_MAX);
    let (delta_offset, factor) = if clamped < WEIGHT_REGULAR {
        (
            2usize,
            (WEIGHT_REGULAR - clamped) / (WEIGHT_REGULAR - WEIGHT_MIN),
        )
    } else if clamped > WEIGHT_REGULAR {
        (
            4usize,
            (clamped - WEIGHT_REGULAR) / (WEIGHT_MAX - WEIGHT_REGULAR),
        )
    } else {
        (2usize, 0.0f32)
    };

    let adv_w = advance_width_at(spec, clamped).max(1.0);
    let em_h = f32::from(spec.ascent - spec.descent).max(1.0);
    let box_side = adv_w.max(em_h);
    let offset_x = (box_side - adv_w) * 0.5;
    let offset_y = (box_side - em_h) * 0.5;
    let ascent_f = f32::from(spec.ascent);

    let px = |i: usize| -> f32 {
        let base = i * 6;
        let raw_x = f32::from(outline.coords[base])
            + f32::from(outline.coords[base + delta_offset]) * factor;
        offset_x + raw_x
    };
    let py = |i: usize| -> f32 {
        let base = i * 6;
        let raw_y = f32::from(outline.coords[base + 1])
            + f32::from(outline.coords[base + delta_offset + 1]) * factor;
        offset_y + (ascent_f - raw_y)
    };

    let mut path = String::with_capacity(outline.point_count * 12 + 32);
    let mut contour_start = 0usize;
    for &contour_end in &outline.contour_ends {
        if contour_end >= outline.point_count || contour_end < contour_start {
            contour_start = contour_end.saturating_add(1);
            continue;
        }
        let len = contour_end - contour_start + 1;
        if len >= 2 {
            let start_on = outline.is_on_curve(contour_start);
            let end_on = outline.is_on_curve(contour_end);
            let (start_x, start_y, first_idx, last_idx) = if start_on {
                (
                    px(contour_start),
                    py(contour_start),
                    contour_start + 1,
                    contour_end,
                )
            } else if end_on {
                (
                    px(contour_end),
                    py(contour_end),
                    contour_start,
                    contour_end - 1,
                )
            } else {
                (
                    (px(contour_end) + px(contour_start)) * 0.5,
                    (py(contour_end) + py(contour_start)) * 0.5,
                    contour_start,
                    contour_end,
                )
            };

            let _ = write!(path, "M{start_x:.1} {start_y:.1}");
            let mut has_pending_off = false;
            let mut ctrl_x = 0.0f32;
            let mut ctrl_y = 0.0f32;

            for idx in first_idx..=last_idx {
                let cx = px(idx);
                let cy = py(idx);
                if outline.is_on_curve(idx) {
                    if has_pending_off {
                        let _ = write!(path, "Q{ctrl_x:.1} {ctrl_y:.1} {cx:.1} {cy:.1}");
                        has_pending_off = false;
                    } else {
                        let _ = write!(path, "L{cx:.1} {cy:.1}");
                    }
                } else {
                    if has_pending_off {
                        let mx = (ctrl_x + cx) * 0.5;
                        let my = (ctrl_y + cy) * 0.5;
                        let _ = write!(path, "Q{ctrl_x:.1} {ctrl_y:.1} {mx:.1} {my:.1}");
                    }
                    ctrl_x = cx;
                    ctrl_y = cy;
                    has_pending_off = true;
                }
            }

            if has_pending_off {
                let _ = write!(path, "Q{ctrl_x:.1} {ctrl_y:.1} {start_x:.1} {start_y:.1}");
            }
            path.push('Z');
        }
        contour_start = contour_end + 1;
    }

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {box_side:.1} {box_side:.1}" fill="none"><path fill="currentColor" fill-rule="nonzero" d="{path}"/></svg>"#
    )
}

/// Renders official symbol `SYMBOLS[index]` at continuous weight `weight` (`150..=700`)
/// directly into a native `nsh_core::canvas::Drawing` (`PathOp`s + `ViewPaint::Fit` +
/// `ViewPaint::FillCurrentColor`), bypassing XML formatting and `usvg` parsing completely.
pub fn render_symbol_drawing(index: usize, weight: f32) -> Drawing {
    let spec = &SYMBOLS[index];
    let outline = outline_for(index);

    let clamped = weight.clamp(WEIGHT_MIN, WEIGHT_MAX);
    let (delta_offset, factor) = if clamped < WEIGHT_REGULAR {
        (
            2usize,
            (WEIGHT_REGULAR - clamped) / (WEIGHT_REGULAR - WEIGHT_MIN),
        )
    } else if clamped > WEIGHT_REGULAR {
        (
            4usize,
            (clamped - WEIGHT_REGULAR) / (WEIGHT_MAX - WEIGHT_REGULAR),
        )
    } else {
        (2usize, 0.0f32)
    };

    let adv_w = advance_width_at(spec, clamped).max(1.0);
    let em_h = f32::from(spec.ascent - spec.descent).max(1.0);
    let box_side = adv_w.max(em_h);
    let offset_x = (box_side - adv_w) * 0.5;
    let offset_y = (box_side - em_h) * 0.5;
    let ascent_f = f32::from(spec.ascent);

    let px_at = |i: usize| -> f32 {
        let base = i * 6;
        let raw_x = f32::from(outline.coords[base])
            + f32::from(outline.coords[base + delta_offset]) * factor;
        offset_x + raw_x
    };
    let py_at = |i: usize| -> f32 {
        let base = i * 6;
        let raw_y = f32::from(outline.coords[base + 1])
            + f32::from(outline.coords[base + delta_offset + 1]) * factor;
        offset_y + (ascent_f - raw_y)
    };

    let mut path_ops = Vec::with_capacity(outline.point_count + outline.contour_ends.len() * 2);
    let mut contour_start = 0usize;
    for &contour_end in &outline.contour_ends {
        if contour_end >= outline.point_count || contour_end < contour_start {
            contour_start = contour_end.saturating_add(1);
            continue;
        }
        let len = contour_end - contour_start + 1;
        if len >= 2 {
            let start_on = outline.is_on_curve(contour_start);
            let end_on = outline.is_on_curve(contour_end);
            let (start_x, start_y, first_idx, last_idx) = if start_on {
                (
                    px_at(contour_start),
                    py_at(contour_start),
                    contour_start + 1,
                    contour_end,
                )
            } else if end_on {
                (
                    px_at(contour_end),
                    py_at(contour_end),
                    contour_start,
                    contour_end - 1,
                )
            } else {
                (
                    (px_at(contour_end) + px_at(contour_start)) * 0.5,
                    (py_at(contour_end) + py_at(contour_start)) * 0.5,
                    contour_start,
                    contour_end,
                )
            };

            path_ops.push(PathOp::MoveTo(Num::Const(start_x), Num::Const(start_y)));
            let mut has_pending_off = false;
            let mut ctrl_x = 0.0f32;
            let mut ctrl_y = 0.0f32;

            for idx in first_idx..=last_idx {
                let cx = px_at(idx);
                let cy = py_at(idx);
                if outline.is_on_curve(idx) {
                    if has_pending_off {
                        path_ops.push(PathOp::QuadTo([
                            Num::Const(ctrl_x),
                            Num::Const(ctrl_y),
                            Num::Const(cx),
                            Num::Const(cy),
                        ]));
                        has_pending_off = false;
                    } else {
                        path_ops.push(PathOp::LineTo(Num::Const(cx), Num::Const(cy)));
                    }
                } else {
                    if has_pending_off {
                        let mx = (ctrl_x + cx) * 0.5;
                        let my = (ctrl_y + cy) * 0.5;
                        path_ops.push(PathOp::QuadTo([
                            Num::Const(ctrl_x),
                            Num::Const(ctrl_y),
                            Num::Const(mx),
                            Num::Const(my),
                        ]));
                    }
                    ctrl_x = cx;
                    ctrl_y = cy;
                    has_pending_off = true;
                }
            }

            if has_pending_off {
                path_ops.push(PathOp::QuadTo([
                    Num::Const(ctrl_x),
                    Num::Const(ctrl_y),
                    Num::Const(start_x),
                    Num::Const(start_y),
                ]));
            }
            path_ops.push(PathOp::Close);
        }
        contour_start = contour_end + 1;
    }

    let path: Arc<[PathOp]> = Arc::from(path_ops);
    Drawing {
        ops: vec![
            CanvasOp::Transform([
                Num::Const(1.0),
                Num::Const(0.0),
                Num::Const(0.0),
                Num::Const(1.0),
                Num::Const(0.0),
                Num::Const(0.0),
            ]),
            CanvasOp::FillStyle(Paint::Color(Color::from(rgba(0x000000ff)))),
            CanvasOp::Fill(Some(path), FillRule::NonZero),
        ],
        slots: Vec::new(),
        nodes: Vec::new(),
        view_paints: vec![
            (
                0,
                ViewPaint::Fit(ViewBoxFit {
                    view_box: Bounds::new(
                        Point::new(px(0.0), px(0.0)),
                        nsh_core::Size::new(px(box_side), px(box_side)),
                    ),
                    align: Some((percentage(0.5), percentage(0.5))),
                    slice: false,
                    size: nsh_core::Size::new(px(24.0), px(24.0)),
                }),
            ),
            (1, ViewPaint::FillCurrentColor),
        ],
    }
}

/// Resolves an official PascalCase symbol name, case-insensitive name, or
/// common kebab-case alias to an index in [`SYMBOLS`].
pub fn find_symbol_index(raw: &str) -> usize {
    if let Ok(idx) = SYMBOLS.binary_search_by_key(&raw, |s| s.name) {
        return idx;
    }

    let mapped = match raw {
        "plus" | "Plus" => "Add",
        "x" | "X" | "close" | "Close" => "Close1",
        "check" | "Check" => "Ok",
        "chevron-right" | "ChevronRight" => "Next",
        "chevron-left" | "ChevronLeft" => "ChevronBackward",
        "chevron-up" | "ChevronUp" => "PageUp",
        "chevron-down" | "ChevronDown" => "PageDown",
        "chevrons-up-down" | "ChevronsUpDown" => "CallOutMenu",
        "minus" | "Minus" => "Remove1",
        "trash" | "trash-2" | "Trash2" => "Delete",
        "layout-dashboard" | "LayoutDashboard" | "layout-grid" | "LayoutGrid" => "Widget",
        "activity" | "Activity" => "TimeLapse",
        "user" | "User" | "users" | "Users" => "ContactsCircle",
        "sun" | "Sun" => "DisplayBrightness",
        "moon" | "Moon" | "sun-moon" | "SunMoon" => "Theme",
        "home" | "Home" => "HomeScreen",
        "palette" | "Palette" => "DecorationMaintenance",
        "sliders" | "sliders-horizontal" | "SlidersHorizontal" => "Tune",
        "ellipsis" | "ellipsis-vertical" | "Ellipsis" | "EllipsisVertical" => "More",
        "refresh-cw" | "RefreshCw" => "Refresh",
        "arrow-left" | "ArrowLeft" => "Back",
        "mail" | "Mail" => "Email",
        "message-circle" | "MessageCircle" => "Messages",
        "star" | "Star" | "heart" | "Heart" => "Favorites",
        "pencil" | "pen-line" | "Pencil" | "PenLine" => "Edit",
        "bell" | "Bell" => "NotificationsStatusBar",
        "sparkles" | "Sparkles" => "SystemPersonalization",
        "panel-left" | "PanelLeft" => "Sidebar",
        // Legacy v0.9.5-rc04 symbol names renamed/replaced in v0.9.5-rc07.
        "BankCards" => "BankCardFill",
        "BookmarkSelected" => "BookmarkFill",
        "SelfieLine1" => "Selfie",
        "WeatherForecastPlay" => "StartFill",
        "FingerprintFacePassword" => "Fingerprint",
        // Legacy v0.9.5-rc07 symbol names renamed/replaced in v0.9.5-rc08.
        "AccountsSync" => "ContactsFill",
        "AddSetCircleBottom" => "AddSmall",
        "Album1" => "SmartAlbum",
        "Album2" => "Album",
        "AppSettings" => "SettingsFill",
        "BatteryLine" => "Battery",
        "BatteryNew100Charging" => "Battery100Charging",
        "BatteryNew100Normal" => "Battery100",
        "BatteryNew10Charging" => "Battery10Charging",
        "BatteryNew10Normal" => "Battery10",
        "BatteryNew20Charging" => "Battery20Charging",
        "BatteryNew20Normal" => "Battery20",
        "BatteryNew30Charging" => "Battery30Charging",
        "BatteryNew30Normal" => "Battery30",
        "BatteryNew40Charging" => "Battery40Charging",
        "BatteryNew40Normal" => "Battery40",
        "BatteryNew50Charging" => "Battery40Charging",
        "BatteryNew50Normal" => "Battery50",
        "BatteryNew60Charging" => "Battery60Charging",
        "BatteryNew60Normal" => "Battery60",
        "BatteryNew70Charging" => "Battery70Charging",
        "BatteryNew70Normal" => "Battery70",
        "BatteryNew80Charging" => "Battery80Charging",
        "BatteryNew80Normal" => "Battery80",
        "BatteryNew90Charging" => "Battery90Charging",
        "BatteryNew90Normal" => "Battery90",
        "BlacklistFill" => "BlocklistFill",
        "BottomSplitScreen1" => "BottomSplitScreenFill",
        "BottomSplitScreen2" => "BottomSplitScreen",
        "Camera1" => "CameraLens",
        "Camera2" => "CameraFill",
        "Card12" => "SimCard1",
        "Card1SelectedPlus" => "SimCard1Plus",
        "Card22" => "SimCard2",
        "Card2SelectedPlus" => "SimCard2Plus",
        "Carrier" => "StoreFill",
        "CheckmarkWithCircleBottom" => "CheckCircle",
        "ClippingBoard" => "Clipboard",
        "Close1" => "Close",
        "Close2" => "Power",
        "Close3" => "CloseSquare",
        "CloseSetCircleBottom" => "CloseSmall",
        "CloudCloudDrive" => "Cloud",
        "ContactsBook" => "ContactsCircle",
        "CreditSelection" => "CheckCircleFill",
        "DeletedApps" => "DeleteFill",
        "Desktop" => "Home",
        "Discount" => "TagsFill",
        "DislikeSelected" => "DislikeFill",
        "DisplayBrightness" => "SunFill",
        "DoNotDisturbModeMoon" => "DoNotDisturb",
        "DualWiFiAcceleration" => "DualWifiAcceleration",
        "Error1" => "ErrorBold",
        "Error2" => "Error",
        "EvenNumberLicensePlateRestriction" => "EvenPlateRestriction",
        "ExpandMore1" => "ExpandMore",
        "ExpandMore2" => "UnfoldMore",
        "ExpandSetCircleBottom" => "ExpandSmall",
        "FaceId" => "SmileFill",
        "Feedback1" => "FeedbackFill",
        "Feedback2" => "Feedback",
        "FifthGenerationFill" => "Network5GFill",
        "FifthGenerationLine" => "Network5G",
        "FrequentlyUsed" => "PinFill",
        "HarassmentBlocking" => "ShieldFill",
        "HeavyPrecipitationOccurring" => "PrecipitationExtreme",
        "HomeScreen" => "HomeFill",
        "IcMultiSplitScreen" => "MultiSplitScreen",
        "IcReference" => "ReferenceArrow",
        "IcSmallWindow" => "SmallWindowPortrait",
        "IcSmallWindowLandscape" => "SmallWindowLandscape",
        "IcSplitScreenHorizontal" => "SplitScreenHorizontal",
        "IcSplitScreenVertical" => "SplitScreenVertical",
        "IcVerticalDomainNavigation" => "Walk",
        "InsufficientCloudStorageSpace" => "CloudStorageFull",
        "JumpToRecording" => "VoiceMessage",
        "LeftSplitScreen1" => "LeftSplitScreenFill",
        "LeftSplitScreen2" => "LeftSplitScreen",
        "LikeSelected" => "LikeFill",
        "LockScreen" => "LockFill",
        "Log1" => "Log",
        "Log2" => "LogProfile",
        "MainPrecipitationOccurring" => "PrecipitationModerate",
        "Microphone" => "MicFill",
        "MiddlePrecipitationOccurring" => "PrecipitationHeavy",
        "MoreContent" => "TextT",
        "MoreSettings" => "MoreCircleFill",
        "Music1" => "Music",
        "Music2" => "MusicNote",
        "MusicAudio" => "LocationCheck",
        "MyFeedback" => "AnnotationFill",
        "NaturalGasSensorCategory" => "NaturalGasSensor",
        "NewPhoneNewDevice" => "NewDevice",
        "NextFill" => "SkipNextFill",
        "NextLine" => "SkipNext",
        "NextSetCircleBottom" => "NextSmall",
        "NoCardSelected" => "SimCardUnknown",
        "NoNetwork1" => "WifiOff",
        "NoNetwork2" => "BluetoothSignal",
        "NotificationReminders" => "NotificationsFill",
        "OddNumberLicensePlateRestriction" => "OddPlateRestriction",
        "PauseWithCircle" => "PauseCircle",
        "PauseWithCircleBottom" => "StopCircle",
        "PhoneIcon" => "PhoneApps",
        "PresentPersonalMedicalIdCard" => "ShowMedicalIdCard",
        "PreviousFill" => "SkipPreviousFill",
        "PreviousLine" => "SkipPrevious",
        "Printer" => "PrintFill",
        "Privacy" => "ShowFill",
        "PrivacyProtectionWatermark" => "Shield",
        "Recent" => "Clock",
        "RecordingFill" => "RecordingTapeFill",
        "Remove1" => "Export",
        "Remove2" => "RemoveCircle",
        "Repair1" => "RepairFill",
        "Repair2" => "Repair",
        "Reply" => "Messages",
        "RightSplitScreen1" => "RightSplitScreenFill",
        "RightSplitScreen2" => "RightSplitScreen",
        "RiskComplaint" => "ReportFill",
        "ScreenCaptureRecording" => "Viewfinder",
        "ScreenshotScreenRecording" => "ScreenRecording",
        "Security1" => "SecurityBolt",
        "Security2" => "SecurityCheck",
        "SecurityStatus" => "SecurityCheckFill",
        "SendActivation" => "UpdateFill",
        "SmallPrecipitationOccurring" => "PrecipitationLight",
        "SmartLockCategory" => "SmartLock",
        "SmokeSensorCategory" => "SmokeSensor",
        "SnowSnowing" => "Snow",
        "Sort1" => "Sort",
        "Sort2" => "SwapVertical",
        "Starred" => "Star",
        "SubtractSetCircleBottom" => "SubtractSmall",
        "SunProtectionAdvised" => "Sun",
        "SuperXiaoai" => "SuperXiaoAi",
        "SuperXiaoaiMuted" => "SuperXiaoAiMuted",
        "SystemUpdate" => "ArrowUp",
        "TakePhoto" => "Camera",
        "Talkback" => "VoiceMessageFill",
        "Th1" => "Calendar1",
        "Th10" => "Calendar10",
        "Th11" => "Calendar11",
        "Th12" => "Calendar12",
        "Th13" => "Calendar13",
        "Th14" => "Calendar14",
        "Th15" => "Calendar15",
        "Th16" => "Calendar16",
        "Th17" => "Calendar17",
        "Th18" => "Calendar18",
        "Th19" => "Calendar19",
        "Th2" => "Calendar2",
        "Th20" => "Calendar20",
        "Th21" => "Calendar21",
        "Th22" => "Calendar22",
        "Th23" => "Calendar23",
        "Th24" => "Calendar24",
        "Th25" => "Calendar25",
        "Th26" => "Calendar26",
        "Th27" => "Calendar27",
        "Th28" => "Calendar28",
        "Th29" => "Calendar29",
        "Th3" => "Calendar3",
        "Th30" => "Calendar30",
        "Th31" => "Calendar31",
        "Th4" => "Calendar4",
        "Th5" => "Calendar5",
        "Th6" => "Calendar6",
        "Th7" => "Calendar7",
        "Th8" => "Calendar8",
        "Th9" => "Calendar9",
        "ToDo" => "Tasks",
        "Toolbox" => "VoiceToolbox",
        "TopSplitScreen1" => "TopSplitScreenFill",
        "TopSplitScreen2" => "TopSplitScreen",
        "Universal" => "QuillEdit",
        "Unstar" => "StarFill",
        "UsageHelp" => "HelpFill",
        "UsbDriveBackupRestore" => "UsbDrive",
        "Volte" => "VoLte",
        "VolteNoService" => "VoLteNoService",
        "Waiting" => "Clock",
        "WaterLeakSensorCategory" => "WaterLeakSensor",
        "Whatsapp" => "WhatsApp",
        "WiFiAnomaly" => "WifiAnomaly",
        "WorldClock" => "ClockFill",
        "Xiaoai" => "XiaoAi",
        "XiaoaiMemory" => "XiaoAiMemory",
        _ => raw,
    };
    if let Ok(idx) = SYMBOLS.binary_search_by_key(&mapped, |s| s.name) {
        return idx;
    }

    // Fallback: case-insensitive match ignoring `-` and `_`.
    let norm: String = mapped
        .chars()
        .filter(|c| *c != '-' && *c != '_')
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if let Some(idx) = SYMBOLS
        .iter()
        .position(|s| s.name.eq_ignore_ascii_case(&norm))
    {
        return idx;
    }

    // Safe fallback: `Info` (guaranteed present in official symbol table).
    SYMBOLS
        .binary_search_by_key(&"Info", |s| s.name)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_all_official_symbols() {
        assert_eq!(SYMBOLS.len(), 920);
        assert!(SYMBOLS.binary_search_by_key(&"Font", |s| s.name).is_ok());
        for (alias, target) in [
            ("BankCards", "BankCardFill"),
            ("BookmarkSelected", "BookmarkFill"),
            ("SelfieLine1", "Selfie"),
            ("WeatherForecastPlay", "StartFill"),
            ("FingerprintFacePassword", "Fingerprint"),
            ("AppSettings", "SettingsFill"),
            ("MusicAudio", "LocationCheck"),
            ("CloudCloudDrive", "Cloud"),
            ("Starred", "Star"),
            ("Recent", "Clock"),
        ] {
            let alias_idx = find_symbol_index(alias);
            let target_idx = find_symbol_index(target);
            assert_eq!(
                alias_idx, target_idx,
                "legacy alias '{alias}' should resolve to '{target}'"
            );
            assert_eq!(SYMBOLS[alias_idx].name, target);
        }
        for (idx, spec) in SYMBOLS.iter().enumerate() {
            let outline = outline_for(idx);
            assert!(
                outline.point_count >= 2 && !outline.contour_ends.is_empty(),
                "symbol #{} '{}' has empty outline (points={}, contours={})",
                idx,
                spec.name,
                outline.point_count,
                outline.contour_ends.len()
            );
            for w in [WEIGHT_MIN, WEIGHT_REGULAR, WEIGHT_MAX] {
                let svg = render_symbol_svg(idx, w);
                assert!(
                    !svg.is_empty() && svg.contains("d=\"M"),
                    "symbol #{} '{}' at wght={} produced empty SVG path",
                    idx,
                    spec.name,
                    w
                );
                assert!(svg.contains("fill=\"currentColor\""));

                let (delta_offset, factor) = if w < WEIGHT_REGULAR {
                    (2usize, (WEIGHT_REGULAR - w) / (WEIGHT_REGULAR - WEIGHT_MIN))
                } else if w > WEIGHT_REGULAR {
                    (4usize, (w - WEIGHT_REGULAR) / (WEIGHT_MAX - WEIGHT_REGULAR))
                } else {
                    (2usize, 0.0f32)
                };
                let mut min_x = f32::INFINITY;
                let mut max_x = f32::NEG_INFINITY;
                let mut min_y = f32::INFINITY;
                let mut max_y = f32::NEG_INFINITY;
                for i in 0..outline.point_count {
                    let base = i * 6;
                    let x = f32::from(outline.coords[base])
                        + f32::from(outline.coords[base + delta_offset]) * factor;
                    let y = f32::from(outline.coords[base + 1])
                        + f32::from(outline.coords[base + delta_offset + 1]) * factor;
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
                let bbox_area = (max_x - min_x).max(0.0) * (max_y - min_y).max(0.0);
                assert!(
                    bbox_area > 0.0,
                    "symbol #{} '{}' at wght={} has degenerate zero bbox area ({min_x}..{max_x}, {min_y}..{max_y})",
                    idx,
                    spec.name,
                    w
                );

                // Also verify direct native `Drawing` path builds without panic.
                let _drawing = render_symbol_drawing(idx, w);
            }
        }
    }
}
