import { computed, Text, View } from "nsh";
import {
  Card,
  ScrollArea,
  ScrollSync,
  SmallTitle,
  TopAppBar,
} from "nsh-miuix";
import { t } from "../i18n";
import { KEY_COLORS } from "../state/AppState";
import type { GalleryState } from "../state/AppState";

interface RawColorSlot {
  key: string;
  displayName: string;
  light: string;
  dark: string;
}

/**
 * Exact 52 semantic color slots from `ColorPage.kt:203-256` & `Colors.kt:341-559`
 * in exact upstream order.
 */
const COLOR_SLOTS: readonly RawColorSlot[] = [
  { key: "primary", displayName: "Primary", light: "#3482ff", dark: "#277af7" },
  { key: "onPrimary", displayName: "On Primary", light: "#ffffff", dark: "#ffffff" },
  { key: "primaryVariant", displayName: "Primary Variant", light: "#3482ff", dark: "#0073dd" },
  { key: "onPrimaryVariant", displayName: "On Primary Variant", light: "#aecdff", dark: "#99c7f1" },
  { key: "error", displayName: "Error", light: "#e94634", dark: "#f12522" },
  { key: "onError", displayName: "On Error", light: "#ffffff", dark: "#ffffff" },
  { key: "errorContainer", displayName: "Error Container", light: "#fdf6f4", dark: "#2e0603" },
  { key: "onErrorContainer", displayName: "On Error Container", light: "#410002", dark: "#ffdad6" },
  { key: "disabledPrimary", displayName: "Disabled Primary", light: "#c2d9ff", dark: "#253e64" },
  { key: "disabledOnPrimary", displayName: "Disabled On Primary", light: "#f3f8ff", dark: "#677993" },
  { key: "disabledPrimaryButton", displayName: "Disabled Primary Button", light: "#c2d9ff", dark: "#253e64" },
  { key: "disabledOnPrimaryButton", displayName: "Disabled On Primary Button", light: "#ffffff", dark: "#677893" },
  { key: "disabledPrimarySlider", displayName: "Disabled Primary Slider", light: "#b8cff5", dark: "#44587c" },
  { key: "primaryContainer", displayName: "Primary Container", light: "#5d9bff", dark: "#338fe4" },
  { key: "onPrimaryContainer", displayName: "On Primary Container", light: "#ffffff", dark: "#ffffff" },
  { key: "secondary", displayName: "Secondary", light: "#e6e6e6", dark: "#505050" },
  { key: "onSecondary", displayName: "On Secondary", light: "#ffffff", dark: "#ffffff" },
  { key: "secondaryVariant", displayName: "Secondary Variant", light: "#f0f0f0", dark: "#434343" },
  { key: "onSecondaryVariant", displayName: "On Secondary Variant", light: "#303030", dark: "#d9d9d9" },
  { key: "disabledSecondary", displayName: "Disabled Secondary", light: "#f0f0f0", dark: "#3f3f3f" },
  { key: "disabledOnSecondary", displayName: "Disabled On Secondary", light: "#fcfcfc", dark: "#797979" },
  { key: "disabledSecondaryVariant", displayName: "Disabled Secondary Variant", light: "#f2f2f2", dark: "#404040" },
  { key: "disabledOnSecondaryVariant", displayName: "Disabled On Secondary Variant", light: "#b2b2b2", dark: "#707170" },
  { key: "secondaryContainer", displayName: "Secondary Container", light: "#f0f0f0", dark: "#434343" },
  { key: "onSecondaryContainer", displayName: "On Secondary Container", light: "#a9a9a9", dark: "#7c7c7c" },
  { key: "secondaryContainerVariant", displayName: "Secondary Container Variant", light: "#f0f0f0", dark: "#4f4f4f" },
  { key: "onSecondaryContainerVariant", displayName: "On Secondary Container Variant", light: "#a8a8a8", dark: "#959595" },
  { key: "tertiaryContainer", displayName: "Tertiary Container", light: "#eaf2ff", dark: "#2b3b54" },
  { key: "onTertiaryContainer", displayName: "On Tertiary Container", light: "#3482ff", dark: "#4788ff" },
  { key: "tertiaryContainerVariant", displayName: "Tertiary Container Variant", light: "#eaf2ff", dark: "#505050" },
  { key: "background", displayName: "Background", light: "#ffffff", dark: "#242424" },
  { key: "onBackground", displayName: "On Background", light: "#000000", dark: "rgba(255, 255, 255, 0.90)" },
  { key: "onBackgroundVariant", displayName: "On Background Variant", light: "#8c93b0", dark: "#787e96" },
  { key: "surface", displayName: "Surface", light: "#f7f7f7", dark: "#000000" },
  { key: "onSurface", displayName: "On Surface", light: "#000000", dark: "#f2f2f2" },
  { key: "surfaceVariant", displayName: "Surface Variant", light: "#ffffff", dark: "#242424" },
  { key: "onSurfaceSecondary", displayName: "On Surface Secondary", light: "rgba(0, 0, 0, 0.80)", dark: "rgba(255, 255, 255, 0.80)" },
  { key: "onSurfaceVariantSummary", displayName: "On Surface Variant Summary", light: "rgba(0, 0, 0, 0.60)", dark: "rgba(255, 255, 255, 0.50)" },
  { key: "onSurfaceVariantActions", displayName: "On Surface Variant Actions", light: "rgba(0, 0, 0, 0.40)", dark: "rgba(255, 255, 255, 0.40)" },
  { key: "disabledOnSurface", displayName: "Disabled On Surface", light: "#b2b2b2", dark: "#666666" },
  { key: "surfaceContainer", displayName: "Surface Container", light: "#ffffff", dark: "#242424" },
  { key: "onSurfaceContainer", displayName: "On Surface Container", light: "#000000", dark: "rgba(255, 255, 255, 0.90)" },
  { key: "onSurfaceContainerVariant", displayName: "On Surface Container Variant", light: "#959595", dark: "#737373" },
  { key: "surfaceContainerHigh", displayName: "Surface Container High", light: "#f0f0f0", dark: "#292929" },
  { key: "onSurfaceContainerHigh", displayName: "On Surface Container High", light: "#a2a2a2", dark: "#666666" },
  { key: "surfaceContainerHighest", displayName: "Surface Container Highest", light: "#e8e8e8", dark: "#2d2d2d" },
  { key: "onSurfaceContainerHighest", displayName: "On Surface Container Highest", light: "#000000", dark: "#e9e9e9" },
  { key: "outline", displayName: "Outline", light: "#d9d9d9", dark: "#404040" },
  { key: "dividerLine", displayName: "Divider Line", light: "#e0e0e0", dark: "#393939" },
  { key: "windowDimming", displayName: "Window Dimming", light: "rgba(0, 0, 0, 0.30)", dark: "rgba(0, 0, 0, 0.60)" },
  { key: "sliderKeyPoint", displayName: "Slider Key Point", light: "rgba(163, 179, 205, 0.30)", dark: "rgba(122, 138, 166, 0.30)" },
  { key: "sliderKeyPointForeground", displayName: "Slider Key Point Foreground", light: "#6eb5ff", dark: "#5daaff" },
];

const KEY_TO_INDEX = new Map<string, number>(
  COLOR_SLOTS.map((slot, idx) => [slot.key, idx]),
);

const PARTNER_INDICES: readonly number[] = COLOR_SLOTS.map((slot) => {
  const partnerName = slot.key.startsWith("on")
    ? slot.key.slice(2, 3).toLowerCase() + slot.key.slice(3)
    : "on" + slot.key.slice(0, 1).toUpperCase() + slot.key.slice(1);
  return KEY_TO_INDEX.get(partnerName) ?? -1;
});

function parseRgb(css: string): [number, number, number] {
  const hex = css.trim();
  if (hex.startsWith("#") && hex.length === 7) {
    return [
      parseInt(hex.slice(1, 3), 16),
      parseInt(hex.slice(3, 5), 16),
      parseInt(hex.slice(5, 7), 16),
    ];
  }
  const m = hex.match(/rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)/);
  if (m) return [Number(m[1]), Number(m[2]), Number(m[3])];
  return [128, 128, 128];
}

function mixHex(a: string, b: string, t: number): string {
  const [ar, ag, ab] = parseRgb(a);
  const [br, bg, bb] = parseRgb(b);
  const r = Math.round(ar + (br - ar) * t);
  const g = Math.round(ag + (bg - ag) * t);
  const bl = Math.round(ab + (bb - ab) * t);
  return `#${r.toString(16).padStart(2, "0")}${g.toString(16).padStart(2, "0")}${bl.toString(16).padStart(2, "0")}`;
}

function relativeLuminance(css: string): number {
  const [r, g, b] = parseRgb(css).map((c) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

interface ColorBlockData {
  displayName: string;
  surfaceColor: string;
  textColor: string;
}

/**
 * Derives dynamic light/dark rows.
 * Engine boundary (`nsh-core 0.8.1`): MaterialKolor HCT tonal derivation (`platformDynamicColors`
 * with `paletteStyle`/`colorSpec`) is approximated via sRGB `mixHex` tinting against the active seed.
 */
function buildRows(
  dark: boolean,
  accentHex: string | null,
): Array<[ColorBlockData, ColorBlockData | null]> {
  const resolved = COLOR_SLOTS.map((slot) => {
    const base = dark ? slot.dark : slot.light;
    if (!accentHex) return base;
    switch (slot.key) {
      case "primary":
      case "primaryVariant":
      case "onTertiaryContainer":
        return accentHex;
      case "primaryContainer":
        return mixHex(accentHex, dark ? "#ffffff" : "#ffffff", dark ? 0.15 : 0.22);
      case "onPrimaryVariant":
        return mixHex(accentHex, "#ffffff", 0.58);
      case "disabledPrimary":
      case "disabledPrimaryButton":
        return mixHex(accentHex, dark ? "#181818" : "#ffffff", dark ? 0.58 : 0.68);
      case "disabledPrimarySlider":
        return mixHex(accentHex, dark ? "#242424" : "#ffffff", dark ? 0.45 : 0.6);
      case "tertiaryContainer":
      case "tertiaryContainerVariant":
        return mixHex(accentHex, dark ? "#161616" : "#ffffff", dark ? 0.78 : 0.88);
      case "sliderKeyPointForeground":
        return mixHex(accentHex, "#ffffff", 0.35);
      case "surface":
        return mixHex(base, accentHex, dark ? 0.04 : 0.03);
      case "surfaceContainer":
        return mixHex(base, accentHex, dark ? 0.06 : 0.02);
      case "surfaceContainerHigh":
        return mixHex(base, accentHex, dark ? 0.08 : 0.04);
      case "surfaceContainerHighest":
        return mixHex(base, accentHex, dark ? 0.1 : 0.06);
      default:
        return base;
    }
  });

  const rows: Array<[ColorBlockData, ColorBlockData | null]> = [];
  for (let i = 0; i < COLOR_SLOTS.length; i += 2) {
    const mk = (idx: number): ColorBlockData => {
      const surfaceColor = resolved[idx];
      const partnerIdx = PARTNER_INDICES[idx];
      const textColor =
        partnerIdx >= 0
          ? resolved[partnerIdx]
          : relativeLuminance(surfaceColor) > 0.5
            ? "#000000"
            : "#ffffff";
      return {
        displayName: COLOR_SLOTS[idx].displayName,
        surfaceColor,
        textColor,
      };
    };
    rows.push([mk(i), i + 1 < COLOR_SLOTS.length ? mk(i + 1) : null]);
  }
  return rows;
}

function ColorBlock(props: { block: ColorBlockData }) {
  return (
    <View
      class="flex-1 min-w-0 h-[100px] rounded-[12px] p-[12px] items-center justify-center"
      style={{
        backgroundColor: props.block.surfaceColor,
        borderWidth: 1,
        borderColor: props.block.textColor,
      }}
    >
      <Text
        class="text-[17px] text-center"
        style={{ color: props.block.textColor }}
      >
        {props.block.displayName}
      </Text>
    </View>
  );
}

function ColorSection(props: {
  title: string;
  containerColor: string;
  rows: Array<[ColorBlockData, ColorBlockData | null]>;
}) {
  return (
    <View class="w-full flex-col">
      <SmallTitle text={props.title} />
      <Card>
        <View
          class="w-full p-[16px] flex-col gap-[16px]"
          style={{ backgroundColor: props.containerColor }}
        >
          {props.rows.map(([a, b]) => (
            <View class="w-full flex-row gap-[16px]">
              <ColorBlock block={a} />
              {b ? <ColorBlock block={b} /> : <View class="flex-1 min-w-0" />}
            </View>
          ))}
        </View>
      </Card>
    </View>
  );
}

const LIGHT_ROWS = buildRows(false, null);
const DARK_ROWS = buildRows(true, null);

/** 1:1 port of `example/shared/src/commonMain/kotlin/ColorPage.kt` (all 5 sections × 52 tokens). */
export function ColorPage(props: { state: GalleryState }) {
  const { state } = props;

  const activeAccent = computed(() => {
    if (!state.monetEnabled()) return null;
    const key = KEY_COLORS[state.keyColorIndex()] ?? KEY_COLORS[0];
    return key.hex ?? "#6750a4";
  });
  const dynamicSeed = computed(() => activeAccent() ?? "#3482ff");

  const currentRows = computed(() =>
    buildRows(state.resolvedDark(), activeAccent()),
  );
  const currentContainer = computed(() => {
    const base = state.resolvedDark() ? "#242424" : "#ffffff";
    const acc = activeAccent();
    return acc ? mixHex(base, acc, state.resolvedDark() ? 0.06 : 0.02) : base;
  });
  const dynamicLightRows = computed(() => buildRows(false, dynamicSeed()));
  const dynamicDarkRows = computed(() => buildRows(true, dynamicSeed()));

  const padClass = computed(() =>
    state.isNarrow()
      ? "px-[12px] pb-[20px] w-full flex-col gap-[12px]"
      : "px-[12px] pb-[24px] w-full flex-col gap-[12px]",
  );

  const topInset = computed(() => {
    if (!state.showTopAppBar() || state.topAppBarStyle() !== "glass") return 0;
    return state.isWideScreen() ? 56 : 102;
  });

  const bottomInset = computed(() => {
    if (!state.showNavigationBar()) return 12;
    return state.useFloatingNavigationBar() ? 92 : 12;
  });

  return (
    <ScrollSync>
      {state.showTopAppBar() && state.topAppBarStyle() === "original" ? (
        <TopAppBar
          title={t("color.title")}
          large={!state.isWideScreen()}
          hideTitle={state.showTopCapsule()}
          glass={false}
        />
      ) : null}

      <ScrollArea topInset={topInset()} bottomInset={bottomInset()} emitScroll={false}>
        <View class={padClass()}>
          <ColorSection
            title={t("color.currentTheme")}
            containerColor={currentContainer()}
            rows={currentRows()}
          />
          <ColorSection
            title={t("color.lightTheme")}
            containerColor="#ffffff"
            rows={LIGHT_ROWS}
          />
          <ColorSection
            title={t("color.dynamicLight")}
            containerColor={mixHex("#ffffff", dynamicSeed(), 0.02)}
            rows={dynamicLightRows()}
          />
          <ColorSection
            title={t("color.darkTheme")}
            containerColor="#242424"
            rows={DARK_ROWS}
          />
          <ColorSection
            title={t("color.dynamicDark")}
            containerColor={mixHex("#242424", dynamicSeed(), 0.06)}
            rows={dynamicDarkRows()}
          />
        </View>
      </ScrollArea>

      {state.showTopAppBar() && state.topAppBarStyle() === "glass" ? (
        <View class="absolute top-0 left-0 right-0">
          <TopAppBar
            title={t("color.title")}
            large={!state.isWideScreen()}
            hideTitle={state.showTopCapsule()}
            glass={true}
            progressiveBlur={state.enableBlur()}
          />
        </View>
      ) : null}
    </ScrollSync>
  );
}
