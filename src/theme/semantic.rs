//! Semantic tokens: Miuix light/dark color palette (1:1 from `compose-miuix-ui/miuix`
//! `Colors.kt`, with all translucent values formatted as `rgba(r, g, b, a)`),
//! NSH/Tailwind semantic aliases, and derived geometry/typography scales.

use crate::{
    theme::seeds::{CONTROL_HEIGHT, CONTROL_HEIGHT_TOUCH, DURATION, FONT_SIZE, RADIUS},
    tokens,
};

tokens! {
    // ---- Miuix Primary family ----
    /// Primary brand accent (Switch, primary Button, Slider active track).
    PRIMARY: Color = "primary" => |t| t.light_dark_css("#3482ff", "#277af7"),
    /// Text and icons on `primary`.
    ON_PRIMARY: Color = "on-primary" => |t| t.css("#ffffff"),
    /// Primary variant surface (accented Card).
    PRIMARY_VARIANT: Color = "primary-variant" => |t| t.light_dark_css("#3482ff", "#0073dd"),
    /// Text and icons on `primary-variant`.
    ON_PRIMARY_VARIANT: Color = "on-primary-variant" => |t| t.light_dark_css("#aecdff", "#99c7f1"),
    /// Primary container fill.
    PRIMARY_CONTAINER: Color = "primary-container" => |t| t.light_dark_css("#5d9bff", "#338fe4"),
    /// Text and icons on `primary-container`.
    ON_PRIMARY_CONTAINER: Color = "on-primary-container" => |t| t.css("#ffffff"),
    /// Disabled primary fill (e.g. disabled Switch).
    DISABLED_PRIMARY: Color = "disabled-primary" => |t| t.light_dark_css("#c2d9ff", "#253e64"),
    /// Foreground on `disabled-primary`.
    DISABLED_ON_PRIMARY: Color = "disabled-on-primary" => |t| t.light_dark_css("#f3f8ff", "#677993"),
    /// Disabled primary Button fill.
    DISABLED_PRIMARY_BUTTON: Color = "disabled-primary-button" => |t| t.light_dark_css("#c2d9ff", "#253e64"),
    /// Foreground on `disabled-primary-button`.
    DISABLED_ON_PRIMARY_BUTTON: Color = "disabled-on-primary-button" => |t| t.light_dark_css("#ffffff", "#677893"),
    /// Disabled primary Slider active track.
    DISABLED_PRIMARY_SLIDER: Color = "disabled-primary-slider" => |t| t.light_dark_css("#b8cff5", "#44587c"),

    // ---- Miuix Error & Success family ----
    /// Destructive and error accent.
    ERROR: Color = "error" => |t| t.light_dark_css("#e94634", "#f12522"),
    /// Text and icons on `error`.
    ON_ERROR: Color = "on-error" => |t| t.css("#ffffff"),
    /// Soft error container background.
    ERROR_CONTAINER: Color = "error-container" => |t| t.light_dark_css("#fdf6f4", "#2e0603"),
    /// Text on `error-container`.
    ON_ERROR_CONTAINER: Color = "on-error-container" => |t| t.light_dark_css("#410002", "#ffdad6"),
    /// Positive / success semantic accent (used by Snackbar success variant).
    SUCCESS: Color = "success" => |t| t.light_dark_css("#18a058", "#27c26c"),
    /// Text and icons on `success`.
    ON_SUCCESS: Color = "on-success" => |t| t.css("#ffffff"),

    // ---- Miuix Secondary & Tertiary family ----
    /// Secondary control fill.
    SECONDARY: Color = "secondary" => |t| t.light_dark_css("#e6e6e6", "#505050"),
    /// Text on `secondary`.
    ON_SECONDARY: Color = "on-secondary" => |t| t.css("#ffffff"),
    /// Secondary variant fill (default Button background).
    SECONDARY_VARIANT: Color = "secondary-variant" => |t| t.light_dark_css("#f0f0f0", "#434343"),
    /// Text on `secondary-variant`.
    ON_SECONDARY_VARIANT: Color = "on-secondary-variant" => |t| t.light_dark_css("#303030", "#d9d9d9"),
    /// Disabled secondary fill.
    DISABLED_SECONDARY: Color = "disabled-secondary" => |t| t.light_dark_css("#f0f0f0", "#3f3f3f"),
    /// Foreground on `disabled-secondary`.
    DISABLED_ON_SECONDARY: Color = "disabled-on-secondary" => |t| t.light_dark_css("#fcfcfc", "#797979"),
    /// Disabled secondary variant fill.
    DISABLED_SECONDARY_VARIANT: Color = "disabled-secondary-variant" => |t| t.light_dark_css("#f2f2f2", "#404040"),
    /// Foreground on `disabled-secondary-variant`.
    DISABLED_ON_SECONDARY_VARIANT: Color = "disabled-on-secondary-variant" => |t| t.light_dark_css("#b2b2b2", "#707170"),
    /// Secondary container fill.
    SECONDARY_CONTAINER: Color = "secondary-container" => |t| t.light_dark_css("#f0f0f0", "#434343"),
    /// Text on `secondary-container`.
    ON_SECONDARY_CONTAINER: Color = "on-secondary-container" => |t| t.light_dark_css("#a9a9a9", "#7c7c7c"),
    /// Secondary container variant fill.
    SECONDARY_CONTAINER_VARIANT: Color = "secondary-container-variant" => |t| t.light_dark_css("#f0f0f0", "#4f4f4f"),
    /// Text on `secondary-container-variant`.
    ON_SECONDARY_CONTAINER_VARIANT: Color = "on-secondary-container-variant" => |t| t.light_dark_css("#a8a8a8", "#959595"),
    /// Tertiary container fill (selected option / subtle primary tint).
    TERTIARY_CONTAINER: Color = "tertiary-container" => |t| t.light_dark_css("#eaf2ff", "#2b3b54"),
    /// Text and icons on `tertiary-container`.
    ON_TERTIARY_CONTAINER: Color = "on-tertiary-container" => |t| t.light_dark_css("#3482ff", "#4788ff"),
    /// Tertiary container variant fill.
    TERTIARY_CONTAINER_VARIANT: Color = "tertiary-container-variant" => |t| t.light_dark_css("#eaf2ff", "#505050"),

    // ---- Miuix Surface & Background family ----
    /// Page canvas surface (Miuix light `#f7f7f7`, dark `#000000`).
    SURFACE: Color = "surface" => |t| t.light_dark_css("#f7f7f7", "#000000"),
    /// Primary text on `surface`.
    ON_SURFACE: Color = "on-surface" => |t| t.light_dark_css("#000000", "#f2f2f2"),
    /// Elevated surface variant (dialogs, popups).
    SURFACE_VARIANT: Color = "surface-variant" => |t| t.light_dark_css("#ffffff", "#242424"),
    /// Secondary body text on `surface` (`0xCC000000` / `0xCCFFFFFF`).
    ON_SURFACE_SECONDARY: Color = "on-surface-secondary" => |t| t.light_dark_css("rgba(0, 0, 0, 0.8)", "rgba(255, 255, 255, 0.8)"),
    /// Preference summary and helper text (`0x99000000` / `0x80FFFFFF`).
    ON_SURFACE_VARIANT_SUMMARY: Color = "on-surface-variant-summary" => |t| t.light_dark_css("rgba(0, 0, 0, 0.6)", "rgba(255, 255, 255, 0.5)"),
    /// Trailing action arrows and muted controls (`0x66000000` / `0x66FFFFFF`).
    ON_SURFACE_VARIANT_ACTIONS: Color = "on-surface-variant-actions" => |t| t.light_dark_css("rgba(0, 0, 0, 0.4)", "rgba(255, 255, 255, 0.4)"),
    /// Disabled text on `surface`.
    DISABLED_ON_SURFACE: Color = "disabled-on-surface" => |t| t.light_dark_css("#b2b2b2", "#666666"),
    /// Grouped card container fill (Miuix light `#ffffff`, dark `#242424`).
    SURFACE_CONTAINER: Color = "surface-container" => |t| t.light_dark_css("#ffffff", "#242424"),
    /// Primary text inside `surface-container` (`#000000` / `0xE6FFFFFF`).
    ON_SURFACE_CONTAINER: Color = "on-surface-container" => |t| t.light_dark_css("#000000", "rgba(255, 255, 255, 0.9)"),
    /// Muted label inside `surface-container`.
    ON_SURFACE_CONTAINER_VARIANT: Color = "on-surface-container-variant" => |t| t.light_dark_css("#959595", "#737373"),
    /// High-contrast surface container (inputs, filled tracks).
    SURFACE_CONTAINER_HIGH: Color = "surface-container-high" => |t| t.light_dark_css("#f0f0f0", "#292929"),
    /// Muted foreground on `surface-container-high`.
    ON_SURFACE_CONTAINER_HIGH: Color = "on-surface-container-high" => |t| t.light_dark_css("#a2a2a2", "#666666"),
    /// Highest-contrast surface container (pressed / elevated pills).
    SURFACE_CONTAINER_HIGHEST: Color = "surface-container-highest" => |t| t.light_dark_css("#e8e8e8", "#2d2d2d"),
    /// Foreground on `surface-container-highest`.
    ON_SURFACE_CONTAINER_HIGHEST: Color = "on-surface-container-highest" => |t| t.light_dark_css("#000000", "#e9e9e9"),
    /// Miuix `background` token (distinct from NSH `background` which maps to page `surface`).
    MIUIX_BACKGROUND: Color = "miuix-background" => |t| t.light_dark_css("#ffffff", "#242424"),
    /// Text on `miuix-background` (`#000000` / `0xE6FFFFFF`).
    ON_BACKGROUND: Color = "on-background" => |t| t.light_dark_css("#000000", "rgba(255, 255, 255, 0.9)"),
    /// Section header / SmallTitle text color.
    ON_BACKGROUND_VARIANT: Color = "on-background-variant" => |t| t.light_dark_css("#8c93b0", "#787e96"),

    // ---- Miuix Outline, Divider, Dimming & Slider ----
    /// Component outline stroke.
    OUTLINE: Color = "outline" => |t| t.light_dark_css("#d9d9d9", "#404040"),
    /// Hairline divider color.
    DIVIDER_LINE: Color = "divider-line" => |t| t.light_dark_css("#e0e0e0", "#393939"),
    /// Modal backdrop dimming (`0.3` light / `0.6` dark).
    WINDOW_DIMMING: Color = "window-dimming" => |t| t.light_dark_css("rgba(0, 0, 0, 0.3)", "rgba(0, 0, 0, 0.6)"),
    /// OS4 Glass popup translucent frosted fill (`rgba(255,255,255,0.68)` / `rgba(38,38,42,0.72)`).
    GLASS_POPUP_BACKGROUND: Color = "glass-popup-background" => |t| t.light_dark_css("rgba(255, 255, 255, 0.68)", "rgba(38, 38, 42, 0.72)"),
    /// OS4 Glass popup subtle crisp rim stroke (visible over both `#FFFFFF` cards and `#F7F7F7` surface).
    GLASS_POPUP_BORDER: Color = "glass-popup-border" => |t| t.light_dark_css("rgba(0, 0, 0, 0.08)", "rgba(255, 255, 255, 0.16)"),
    /// OS4 Glass popup corner radius (`20px`, `radius-xl`).
    GLASS_POPUP_RADIUS: Length = "glass-popup-radius" => |t| t.length(RADIUS_XL),
    /// OS4 Glass popup ambient shadow color.
    GLASS_POPUP_SHADOW: Color = "glass-popup-shadow" => |t| t.light_dark_css("rgba(0, 0, 0, 0.14)", "rgba(0, 0, 0, 0.45)"),
    /// OS4 Glass TopAppBar high-opacity frosted fill.
    GLASS_TOP_BAR_BACKGROUND: Color = "glass-top-bar-background" => |t| t.light_dark_css("rgba(247, 247, 247, 0.88)", "rgba(12, 12, 14, 0.86)"),
    /// OS4 frosted glass Dialog / BottomSheet surface fill (high-luminance frosted white light so
    /// `#f0f0f0` Cancel buttons and `TextField` inputs have crisp boundaries, aligned with `Colors.kt:372`).
    DIALOG_GLASS_BACKGROUND: Color = "dialog-glass-background" => |t| t.light_dark_css("rgba(255, 255, 255, 0.94)", "rgba(44, 44, 48, 0.90)"),
    /// OS4 Glass floating navigation bar frosted capsule fill (`PuredThinGlass`, `GlassMaterials.kt:15-29`).
    GLASS_NAV_BAR_BACKGROUND: Color = "glass-nav-bar-background" => |t| t.light_dark_css("rgba(255, 255, 255, 0.46)", "rgba(36, 36, 40, 0.50)"),
    /// OS4 Glass floating navigation bar inset concentric active capsule fill (`GlassNavigationBar.kt:185-187`).
    GLASS_NAV_INDICATOR_BACKGROUND: Color = "glass-nav-indicator-background" => |t| t.light_dark_css("rgba(0, 0, 0, 0.06)", "rgba(255, 255, 255, 0.12)"),
    /// OS4 Glass floating navigation bar pressed active capsule fill (`GlassNavigationBar.kt:192-194`).
    GLASS_NAV_INDICATOR_PRESSED: Color = "glass-nav-indicator-pressed" => |t| t.light_dark_css("rgba(0, 0, 0, 0.16)", "rgba(255, 255, 255, 0.26)"),
    /// OS4 Glass translucent card / surface fill.
    GLASS_SURFACE_BACKGROUND: Color = "glass-surface-background" => |t| t.light_dark_css("rgba(255, 255, 255, 0.56)", "rgba(38, 38, 42, 0.56)"),
    /// OS4 Glass specular rim highlight edge stroke (`GlassEdgeStrokes.MiddleLight`, `EdgeStroke.kt:157`).
    GLASS_EDGE_STROKE: Color = "glass-edge-stroke" => |t| t.light_dark_css("rgba(255, 255, 255, 0.62)", "rgba(255, 255, 255, 0.14)"),
    /// OS4 Glass floating ambient shadow (`GlassShadows.Float`, `GlassShadow.kt:32, 52`).
    GLASS_FLOAT_SHADOW: Color = "glass-float-shadow" => |t| t.light_dark_css("rgba(0, 0, 0, 0.05)", "rgba(0, 0, 0, 0.22)"),
    /// Alpha slider checkerboard light tile (`#cccccc`, exact `ColorPicker.kt`).
    CHECKERBOARD_LIGHT: Color = "checkerboard-light" => |t| t.css("#cccccc"),
    /// Alpha slider checkerboard dark tile (`#aaaaaa`, exact `ColorPicker.kt`).
    CHECKERBOARD_DARK: Color = "checkerboard-dark" => |t| t.css("#aaaaaa"),
    /// Translucent white pill fill for action buttons inside dark/colored Snackbars.
    SNACKBAR_ACTION_BACKGROUND: Color = "snackbar-action-background" => |t| t.css("rgba(255, 255, 255, 0.18)"),
    /// Hovered translucent white pill fill for action buttons inside Snackbars.
    SNACKBAR_ACTION_HOVER: Color = "snackbar-action-hover" => |t| t.css("rgba(255, 255, 255, 0.26)"),
    /// Slider key-point tick mark (`0x4DA3B3CD` / `0x4D7A8AA6`).
    SLIDER_KEY_POINT: Color = "slider-key-point" => |t| t.light_dark_css("rgba(163, 179, 205, 0.3)", "rgba(122, 138, 166, 0.3)"),
    /// Slider key-point active tick mark.
    SLIDER_KEY_POINT_FOREGROUND: Color = "slider-key-point-foreground" => |t| t.light_dark_css("#6eb5ff", "#5daaff"),
    /// Slider capsule track background (`0x0F000000` / `0x26FFFFFF`).
    SLIDER_BACKGROUND: Color = "slider-background" => |t| t.light_dark_css("rgba(0, 0, 0, 0.06)", "rgba(255, 255, 255, 0.15)"),

    // ---- NSH / Tailwind semantic aliases ----
    /// App page background (maps to Miuix `surface`).
    BACKGROUND: Color = "background" => |t| t.color(SURFACE),
    /// Default text and icon color (maps to Miuix `on-surface`).
    FOREGROUND: Color = "foreground" => |t| t.color(ON_SURFACE),
    /// Card surface (maps to Miuix `surface-container`).
    CARD: Color = "card" => |t| t.color(SURFACE_CONTAINER),
    /// Card text (maps to Miuix `on-surface-container`).
    CARD_FOREGROUND: Color = "card-foreground" => |t| t.color(ON_SURFACE_CONTAINER),
    /// Popover / menu surface (maps to Miuix `surface-variant`).
    POPOVER: Color = "popover" => |t| t.color(SURFACE_VARIANT),
    /// Popover text (maps to Miuix `on-surface`).
    POPOVER_FOREGROUND: Color = "popover-foreground" => |t| t.color(ON_SURFACE),
    /// Foreground on `primary`.
    PRIMARY_FOREGROUND: Color = "primary-foreground" => |t| t.color(ON_PRIMARY),
    /// Foreground on secondary button surfaces.
    SECONDARY_FOREGROUND: Color = "secondary-foreground" => |t| t.color(ON_SECONDARY_VARIANT),
    /// Muted surface fill.
    MUTED: Color = "muted" => |t| t.color(SURFACE_CONTAINER_HIGH),
    /// Muted helper text.
    MUTED_FOREGROUND: Color = "muted-foreground" => |t| t.color(ON_SURFACE_VARIANT_SUMMARY),
    /// Subtle accent fill.
    ACCENT: Color = "accent" => |t| t.color(TERTIARY_CONTAINER),
    /// Text on `accent`.
    ACCENT_FOREGROUND: Color = "accent-foreground" => |t| t.color(ON_TERTIARY_CONTAINER),
    /// Destructive color alias (maps to Miuix `error`).
    DESTRUCTIVE: Color = "destructive" => |t| t.color(ERROR),
    /// Text on `destructive`.
    DESTRUCTIVE_FOREGROUND: Color = "destructive-foreground" => |t| t.color(ON_ERROR),
    /// Default border color (maps to Miuix `outline`).
    BORDER: Color = "border" => |t| t.color(OUTLINE),
    /// Input background/border reference.
    INPUT: Color = "input" => |t| t.color(SURFACE_CONTAINER_HIGH),
    /// Focus ring color.
    RING: Color = "ring" => |t| t.color(PRIMARY),
    /// Modal overlay veil (maps to Miuix `window-dimming`).
    OVERLAY: Color = "overlay" => |t| t.color(WINDOW_DIMMING),

    // ---- Radii ----
    /// Extra-small radius (`max(radius - 10, 0)`, default `6px`).
    RADIUS_XS: Length = "radius-xs" => |t| t.max(t.length(RADIUS) - 10.0, t.px(0.0)),
    /// Small radius (`max(radius - 6, 0)`, default `10px`).
    RADIUS_SM: Length = "radius-sm" => |t| t.max(t.length(RADIUS) - 6.0, t.px(0.0)),
    /// Medium radius (`max(radius - 4, 0)`, default `12px`).
    RADIUS_MD: Length = "radius-md" => |t| t.max(t.length(RADIUS) - 4.0, t.px(0.0)),
    /// Standard Miuix surface/control radius (`radius`, default `16px`).
    RADIUS_LG: Length = "radius-lg" => |t| t.length(RADIUS),
    /// Large dialog / bottom-sheet radius (`radius + 4`, default `20px`).
    RADIUS_XL: Length = "radius-xl" => |t| t.length(RADIUS) + 4.0,
    /// Pill / circular radius (`9999px`).
    RADIUS_FULL: Length = "radius-full" => |t| t.px(9999.0),

    // ---- Control heights ----
    /// Extra-small pointer control height (`control-height - 12`, default `30px`).
    CONTROL_HEIGHT_XS: Length = "control-height-xs" => |t| t.length(CONTROL_HEIGHT) - 12.0,
    /// Small pointer control height (`control-height - 6`, default `36px`).
    CONTROL_HEIGHT_SM: Length = "control-height-sm" => |t| t.length(CONTROL_HEIGHT) - 6.0,
    /// Medium pointer control height (`control-height`, default `42px`).
    CONTROL_HEIGHT_MD: Length = "control-height-md" => |t| t.length(CONTROL_HEIGHT),
    /// Large pointer control height (`control-height + 6`, default `48px`).
    CONTROL_HEIGHT_LG: Length = "control-height-lg" => |t| t.length(CONTROL_HEIGHT) + 6.0,
    /// Extra-small touch control height (`control-height-touch - 12`, default `36px`).
    CONTROL_HEIGHT_TOUCH_XS: Length = "control-height-touch-xs" => |t| t.length(CONTROL_HEIGHT_TOUCH) - 12.0,
    /// Small touch control height (`control-height-touch - 8`, default `40px`).
    CONTROL_HEIGHT_TOUCH_SM: Length = "control-height-touch-sm" => |t| t.length(CONTROL_HEIGHT_TOUCH) - 8.0,
    /// Medium touch control height (`control-height-touch`, default `48px`).
    CONTROL_HEIGHT_TOUCH_MD: Length = "control-height-touch-md" => |t| t.length(CONTROL_HEIGHT_TOUCH),
    /// Large touch control height (`control-height-touch + 8`, default `56px`).
    CONTROL_HEIGHT_TOUCH_LG: Length = "control-height-touch-lg" => |t| t.length(CONTROL_HEIGHT_TOUCH) + 8.0,
    /// Minimum touch hit target (`44px`).
    TOUCH_TARGET: Length = "touch-target" => |t| t.px(44.0),

    // ---- Typography & Icon sizes ----
    /// Extra-small control text (`font-size - 4`, default `12px`).
    FONT_SIZE_XS: Length = "font-size-xs" => |t| t.length(FONT_SIZE) - 4.0,
    /// Small control text (`font-size - 2`, default `14px`).
    FONT_SIZE_SM: Length = "font-size-sm" => |t| t.length(FONT_SIZE) - 2.0,
    /// Medium control text (`font-size`, default `16px`).
    FONT_SIZE_MD: Length = "font-size-md" => |t| t.length(FONT_SIZE),
    /// Large control text (`font-size + 1`, default `17px`, Miuix `main`/`button`).
    FONT_SIZE_LG: Length = "font-size-lg" => |t| t.length(FONT_SIZE) + 1.0,
    /// Extra-small icon size (`14px`).
    ICON_SIZE_XS: Length = "icon-size-xs" => |t| t.length(FONT_SIZE) - 2.0,
    /// Small icon size (`16px`).
    ICON_SIZE_SM: Length = "icon-size-sm" => |t| t.length(FONT_SIZE),
    /// Medium icon size (`20px`).
    ICON_SIZE_MD: Length = "icon-size-md" => |t| t.length(FONT_SIZE) + 4.0,
    /// Large icon size (`24px`).
    ICON_SIZE_LG: Length = "icon-size-lg" => |t| t.length(FONT_SIZE) + 8.0,

    /// Miuix `footnote2` (`11px`).
    TEXT_FOOTNOTE2: Length = "text-footnote2" => |t| t.px(11.0),
    /// Miuix `footnote1` (`13px`).
    TEXT_FOOTNOTE1: Length = "text-footnote1" => |t| t.px(13.0),
    /// Miuix `body2` / `subtitle` (`14px`).
    TEXT_BODY2: Length = "text-body2" => |t| t.px(14.0),
    /// Miuix `body1` / `headline2` (`16px`).
    TEXT_BODY1: Length = "text-body1" => |t| t.px(16.0),
    /// Miuix `main` / `button` / `headline1` (`17px`).
    TEXT_MAIN: Length = "text-main" => |t| t.px(17.0),
    /// Miuix `title4` (`18px`).
    TEXT_TITLE4: Length = "text-title4" => |t| t.px(18.0),
    /// Miuix `title3` (`20px`).
    TEXT_TITLE3: Length = "text-title3" => |t| t.px(20.0),
    /// Miuix `title2` (`24px`).
    TEXT_TITLE2: Length = "text-title2" => |t| t.px(24.0),
    /// Miuix `title1` (`32px`).
    TEXT_TITLE1: Length = "text-title1" => |t| t.px(32.0),

    /// Medium font weight (`500`).
    FONT_WEIGHT_MEDIUM: Number = "font-weight-medium" => |t| t.value(500.0),
    /// Semibold font weight (`600`).
    FONT_WEIGHT_SEMIBOLD: Number = "font-weight-semibold" => |t| t.value(600.0),
    /// Bold font weight (`700`, Miuix `subtitle`).
    FONT_WEIGHT_BOLD: Number = "font-weight-bold" => |t| t.value(700.0),

    // ---- Borders, Focus, States & Motion ----
    /// Default hairline border width (`1px`).
    BORDER_WIDTH: Length = "border-width" => |t| t.px(1.0),
    /// Focus ring width (`3px`).
    RING_WIDTH: Length = "ring-width" => |t| t.px(3.0),
    /// Focus ring opacity (`0.35`).
    RING_OPACITY: Number = "ring-opacity" => |t| t.value(0.35),
    /// Disabled opacity fallback (`0.5`).
    OPACITY_DISABLED: Number = "opacity-disabled" => |t| t.value(0.5),
    /// Press sink scale for buttons and cards (`0.97`).
    SCALE_ACTIVE: Number = "scale-active" => |t| t.value(0.97),
    /// Press sink scale for compact controls (`0.92`).
    SCALE_ACTIVE_SM: Number = "scale-active-sm" => |t| t.value(0.92),
    /// Fast transition duration (`duration * 2 / 3`, default `100ms`).
    DURATION_FAST: Number = "duration-fast" => |t| t.number(DURATION) * 2.0 / 3.0,
    /// Slow transition duration (`duration * 5 / 3`, default `250ms`).
    DURATION_SLOW: Number = "duration-slow" => |t| t.number(DURATION) * 5.0 / 3.0,
}
