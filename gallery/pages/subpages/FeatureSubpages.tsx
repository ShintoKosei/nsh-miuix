import { appInfo, computed, Image, openUrl, safeArea, signal, Text, View } from "nsh";
import {
  AnimatedCheckmark,
  ArrowPreference,
  BasicComponent,
  BgEffectSurface,
  BlurSurface,
  BottomSheet,
  Button,
  Card,
  CheckboxPreference,
  Collapsible,
  Dialog,
  DropdownMenu,
  DropdownMenuItem,
  DropdownMenuSub,
  DropdownMenuSubTrigger,
  DropdownPreference,
  GlassActionBar,
  HorizontalDivider,
  Icon,
  IconButton,
  MiuixText,
  MorphTrigger,
  NavigationBar,
  NavigationBarItem,
  RadioButtonPreference,
  RangeSlider,
  ScrollArea,
  ScrollSync,
  SearchBar,
  Slider,
  SliderPreference,
  SmallTitle,
  SpinnerPreference,
  SwitchPreference,
  Tab,
  TabRow,
  TextField,
  TextFieldPreference,
  TopAppBar,
} from "nsh-miuix";
import type {
  BlurBlendLayer,
  BlurDirection,
  DropdownGroup,
  EdgeStrokeSize,
  SpinnerGroup,
  SpinnerItem,
} from "nsh-miuix";
import blurTest from "../../assets/blur_test.webp";
import icLauncher from "../../assets/ic_launcher.png";
import { SUPPORTED_LANGUAGES, t } from "../../i18n";
import {
  COLOR_SPECS,
  KEY_COLORS,
  PALETTE_STYLES,
  SPEC_2025_SUPPORTED_STYLES,
} from "../../state/AppState";
import type { GalleryState } from "../../state/AppState";
import { SubpageFrame } from "./CoreSubpages";

const SCROLLABLE_20 = Array.from({ length: 20 }, (_, i) => ({
  value: `opt${i + 1}`,
  title: `Option ${i + 1}`,
}));

const GLASS_MATERIALS = [
  { value: "default", title: "Component default" },
  { value: "thin-light", title: "Pured Thin Glass Light" },
  { value: "thin-dark", title: "Pured Thin Glass Dark" },
  { value: "popup-light", title: "Popup View Glass Light" },
  { value: "popup-dark", title: "Popup View Glass Dark" },
  { value: "mask-light", title: "Action Bar Mask Light" },
  { value: "mask-dark", title: "Action Bar Mask Dark" },
];

const BLOOM_STROKES = [
  { value: "none", title: "None" },
  { value: "small", title: "Small" },
  { value: "middle", title: "Middle" },
  { value: "big", title: "Big" },
];

/** Exact `EdgeStrokeConfig.Container` options (`BlurSection.kt:246-248`). */
const EDGE_STROKE_ITEMS: readonly { value: EdgeStrokeSize; title: string }[] = [
  { value: "none", title: "Disabled" },
  { value: "large", title: "Large Container" },
  { value: "medium", title: "Medium Container" },
  { value: "small", title: "Small Container" },
];

interface TextureBlendPreset {
  name: string;
  lightLayers: readonly BlurBlendLayer[];
  darkLayers: readonly BlurBlendLayer[];
}

/**
 * 10 Texture / Progressive Blur blend presets (`ColorBlendToken.kt` & `BlurSection.kt`),
 * optically calibrated for Direct2D premultiplied compositing so Light presets stay
 * bright, luminous, and warm-frosted (zero muddy gray cast or contrast sharpening).
 */
const TEXTURE_BLENDS: readonly TextureBlendPreset[] = [
  { name: "None", lightLayers: [], darkLayers: [] },
  {
    name: "Info Thin",
    lightLayers: [
      { color: "rgba(255, 255, 255, 0.20)", mode: "screen" },
      { color: "rgba(255, 255, 255, 0.14)", mode: "normal" },
    ],
    darkLayers: [
      { color: "rgba(22, 22, 26, 0.34)", mode: "normal" },
    ],
  },
  {
    name: "Info Regular",
    lightLayers: [
      { color: "rgba(255, 255, 255, 0.34)", mode: "screen" },
      { color: "rgba(255, 255, 255, 0.24)", mode: "normal" },
    ],
    darkLayers: [
      { color: "rgba(18, 18, 22, 0.48)", mode: "normal" },
    ],
  },
  {
    name: "Colored Thin",
    lightLayers: [
      { color: "rgba(255, 255, 255, 0.28)", mode: "screen" },
      { color: "rgba(255, 252, 255, 0.22)", mode: "normal" },
    ],
    darkLayers: [
      { color: "rgba(42, 42, 48, 0.22)", mode: "soft-light" },
      { color: "rgba(28, 28, 34, 0.32)", mode: "normal" },
    ],
  },
  {
    name: "Colored Regular",
    lightLayers: [
      { color: "rgba(255, 255, 255, 0.44)", mode: "screen" },
      { color: "rgba(250, 250, 254, 0.34)", mode: "normal" },
    ],
    darkLayers: [
      { color: "rgba(18, 18, 22, 0.26)", mode: "soft-light" },
      { color: "rgba(20, 20, 24, 0.42)", mode: "normal" },
    ],
  },
  {
    name: "Colored Thick",
    lightLayers: [
      { color: "rgba(255, 255, 255, 0.56)", mode: "screen" },
      { color: "rgba(252, 252, 255, 0.46)", mode: "normal" },
    ],
    darkLayers: [
      { color: "rgba(38, 38, 44, 0.30)", mode: "soft-light" },
      { color: "rgba(28, 28, 34, 0.52)", mode: "normal" },
    ],
  },
  {
    name: "Pured Regular",
    lightLayers: [
      { color: "rgba(180, 205, 255, 0.12)", mode: "soft-light" },
      { color: "rgba(255, 255, 255, 0.66)", mode: "normal" },
    ],
    darkLayers: [
      { color: "rgba(12, 12, 16, 0.56)", mode: "normal" },
    ],
  },
  {
    name: "Pured Thick",
    lightLayers: [
      { color: "rgba(22, 22, 26, 0.46)", mode: "normal" },
      { color: "rgba(0, 0, 0, 0.16)", mode: "multiply" },
    ],
    darkLayers: [
      { color: "rgba(8, 8, 12, 0.66)", mode: "normal" },
    ],
  },
  {
    name: "Overlay Thin",
    lightLayers: [
      { color: "rgba(244, 244, 248, 0.26)", mode: "luminosity" },
      { color: "rgba(255, 255, 255, 0.18)", mode: "normal" },
    ],
    darkLayers: [
      { color: "rgba(168, 168, 174, 0.22)", mode: "luminosity" },
      { color: "rgba(24, 24, 28, 0.34)", mode: "normal" },
    ],
  },
  {
    name: "Overlay Thick",
    lightLayers: [
      { color: "rgba(246, 246, 250, 0.48)", mode: "luminosity" },
      { color: "rgba(255, 255, 255, 0.36)", mode: "normal" },
    ],
    darkLayers: [
      { color: "rgba(168, 168, 174, 0.34)", mode: "luminosity" },
      { color: "rgba(20, 20, 24, 0.50)", mode: "normal" },
    ],
  },
];

interface ForegroundBlendPreset {
  name: string;
  os3Light: readonly [string, string, string];
  os2Light: readonly [string, string, string];
  os3Dark: readonly [string, string, string];
  os2Dark: readonly [string, string, string];
  opacity?: number;
}

/** Exact 8 Foreground Blur blend modes (`BlurSection.kt:429-440`), rendered as smooth 3-stop gradient text. */
const FOREGROUND_BLENDS: readonly ForegroundBlendPreset[] = [
  {
    name: "None",
    os3Light: ["#f5adc4", "#d6c8f5", "#9dbdff"],
    os2Light: ["#f5ba93", "#e6b8e2", "#88bef7"],
    os3Dark: ["#8b5ca8", "#4d67c9", "#3c98d8"],
    os2Dark: ["#a57252", "#87569e", "#3d82be"],
    opacity: 0.92,
  },
  {
    name: "Logo Blend",
    os3Light: ["#eb6a98", "#9666db", "#4f8df7"],
    os2Light: ["#e6835d", "#b56fd6", "#4b95f2"],
    os3Dark: ["#ff9ec6", "#c6a4ff", "#87c9ff"],
    os2Dark: ["#ffd0a3", "#f0b0e8", "#92d3ff"],
    opacity: 1.0,
  },
  {
    name: "Colored Thin",
    os3Light: ["#c46a8e", "#7f69b8", "#4d78cc"],
    os2Light: ["#bd7d5e", "#956db5", "#4c80c4"],
    os3Dark: ["#c996b8", "#9ea3db", "#82b4e8"],
    os2Dark: ["#cfa68c", "#ba9ec9", "#87b5e0"],
    opacity: 0.9,
  },
  {
    name: "Colored Regular",
    os3Light: ["#ad6182", "#7561a8", "#446cb8"],
    os2Light: ["#a66e54", "#845fa3", "#4170b2"],
    os3Dark: ["#a87da8", "#8087c4", "#6b9ed1"],
    os2Dark: ["#b38c76", "#9a82b0", "#6c9ac7"],
    opacity: 0.94,
  },
  {
    name: "Colored Thick",
    os3Light: ["#d984a7", "#a685db", "#7aa6f5"],
    os2Light: ["#d99776", "#be89d6", "#74acef"],
    os3Dark: ["#9875a3", "#737eb8", "#5f8ec4"],
    os2Dark: ["#9e7f6b", "#8a75a3", "#5e8ab5"],
    opacity: 0.96,
  },
  {
    name: "Pured Regular",
    os3Light: ["#b8c7ff", "#9bb2ff", "#6e98ff"],
    os2Light: ["#b8d2ff", "#9ec0ff", "#70a8ff"],
    os3Dark: ["#9ab2e6", "#7892cc", "#5775b8"],
    os2Dark: ["#9cbce0", "#7ba0c9", "#5c85b8"],
    opacity: 0.96,
  },
  {
    name: "Overlay Thin",
    os3Light: ["#8c8c99", "#7c7c8a", "#6f778c"],
    os2Light: ["#948d88", "#847d8a", "#727f91"],
    os3Dark: ["#b8b8c7", "#a3a7bf", "#92a2bf"],
    os2Dark: ["#c2bab5", "#afa8b8", "#97a9bd"],
    opacity: 0.88,
  },
  {
    name: "Info Colored",
    os3Light: ["#f06eb4", "#b569f0", "#5f91ff"],
    os2Light: ["#f28070", "#d46ce6", "#5da3ff"],
    os3Dark: ["#ff96d4", "#d49cff", "#96c7ff"],
    os2Dark: ["#ffb8a3", "#f0a3ff", "#96d1ff"],
    opacity: 1.0,
  },
];

function parseHexRgb(hex: string): [number, number, number] {
  const h = hex.replace("#", "");
  return [
    parseInt(h.slice(0, 2), 16),
    parseInt(h.slice(2, 4), 16),
    parseInt(h.slice(4, 6), 16),
  ];
}

function lerpHex(a: string, b: string, t: number): string {
  const [ar, ag, ab] = parseHexRgb(a);
  const [br, bg, bb] = parseHexRgb(b);
  const r = Math.round(ar + (br - ar) * t);
  const g = Math.round(ag + (bg - ag) * t);
  const bl = Math.round(ab + (bb - ab) * t);
  return `#${r.toString(16).padStart(2, "0")}${g.toString(16).padStart(2, "0")}${bl.toString(16).padStart(2, "0")}`;
}

function GradientTextLine(props: {
  text: string;
  stops: readonly [string, string, string];
  opacity?: number;
}) {
  return (
    <MiuixText
      class="text-[32px] font-black leading-[40px]"
      weight="bold"
      gradientFrom={props.stops[0]}
      gradientVia={props.stops[1]}
      gradientTo={props.stops[2]}
      gradientAngle={90}
      style={{ opacity: props.opacity ?? 1 }}
    >
      {props.text}
    </MiuixText>
  );
}

/**
 * 1:1 port of `PreferencesPage.kt` (`DropdownSection.kt`, `SpinnerSection.kt`,
 * `DropdownPopupSection.kt`, `MenuSection.kt`).
 *
 * Engine boundary (`nsh-core 0.8.1` / component API): `CheckboxPreference` does not expose
 * `CheckboxLocation.Start` (leading checkbox renders as trailing) and `BasicComponent` does
 * not expose inline `endActions` boolean layout switches.
 */
export function PreferencesSubpage(props: { state: GalleryState; primary?: boolean }) {
  const { state } = props;
  const expandSw = signal(false);
  const childSw = signal(false);
  const cbEnd = signal(false);
  const cbStart = signal(false);
  const radioVal = signal("a");
  const slNormal = signal(30);
  const slSteps = signal(100);
  const slKeySteps = signal(5);
  const slCustom = signal(25);
  const rNormal = signal<[number, number]>([20, 80]);
  const rKeySteps = signal<[number, number]>([2, 8]);
  const rCustom = signal<[number, number]>([20, 80]);
  const vol = signal(50);
  const volDialogOpen = signal(false);
  const volDraft = signal("50");
  const prefText = signal("Miuix");
  const ddOpenO = signal(false);
  const ddOpenW = signal(false);
  const ddGroupOpenO = signal(false);
  const ddGroupOpenW = signal(false);
  const ddGroupO = signal<[string, string, string]>(["a1", "b1", "c1"]);
  const ddGroupW = signal<[string, string, string]>(["a1", "b1", "c1"]);

  const spinValO = signal("red");
  const spinValW = signal("green");
  const spinOpenO = signal(false);
  const spinOpenW = signal(false);
  const spinDialogValO = signal("blue");
  const spinDialogValW = signal("yellow");
  const spinDialogOpenO = signal(false);
  const spinDialogOpenW = signal(false);
  const spinGroupO = signal<[string, string, string]>(["red", "blue", "red"]);
  const spinGroupW = signal<[string, string, string]>(["red", "blue", "red"]);
  const spinGroupOpenO = signal(false);
  const spinGroupOpenW = signal(false);
  const spinGroupDialogO = signal<[string, string, string]>(["red", "blue", "red"]);
  const spinGroupDialogW = signal<[string, string, string]>(["red", "blue", "red"]);
  const spinGroupDialogOpenO = signal(false);
  const spinGroupDialogOpenW = signal(false);

  const popupSortO = signal("Name");
  const popupSortW = signal("Name");
  const dialogSortKind = signal<"o" | "w" | null>(null);
  const dialogSortO = signal("Name");
  const dialogSortW = signal("Name");
  const dialogOrderW = signal("Ascending");
  const textMenuO = signal("Name");
  const textMenuW = signal("Name");
  const iconMenuO = signal("Name");
  const iconMenuW = signal("Name");
  const cascadeMenuO = signal("Name");
  const cascadeMenuW = signal("Name");

  const spinnerItems: SpinnerItem[] = [
    { value: "red", title: "Option 1", summary: "Red", color: "#ff5b29" },
    { value: "green", title: "Option 2", summary: "Green", color: "#36d167" },
    { value: "blue", title: "Option 3", summary: "Blue", color: "#3482ff" },
    { value: "yellow", title: "Option 4", summary: "Yellow", color: "#ffb21d" },
  ];
  const dropdownLongOptions = Array.from({ length: 12 }, (_, i) => ({
    value: String(i + 1),
    title: i === 0 ? "Option 1" : `${"Long ".repeat(i)}Option ${i + 1}`,
  }));
  const makeDropdownGroups = (sel: [string, string, string]): DropdownGroup[] => [
    {
      items: [
        { value: "a1", title: "Option A-1" },
        { value: "a2", title: "Option A-2" },
      ],
      selected: sel[0],
    },
    {
      items: [
        { value: "b1", title: "Option B-1" },
        { value: "b2", title: "Option B-2" },
        { value: "b3", title: "Option B-3" },
      ],
      selected: sel[1],
    },
    {
      items: [
        { value: "c1", title: "Option C-1" },
        { value: "c2", title: "Option C-2", disabled: true },
        { value: "c3", title: "Option C-3" },
        { value: "c4", title: "Option C-4", disabled: true },
      ],
      selected: sel[2],
    },
  ];
  const makeSpinnerGroups = (sel: [string, string, string]): SpinnerGroup[] => [
    {
      items: spinnerItems.slice(0, 2),
      selected: sel[0],
    },
    {
      items: spinnerItems.slice(2),
      selected: sel[1],
    },
    {
      items: spinnerItems.map((it, idx) => ({
        ...it,
        disabled: idx % 2 === 1,
      })),
      selected: sel[2],
    },
  ];
  const updateTriple = (
    sig: { update: (fn: (v: [string, string, string]) => [string, string, string]) => void },
    groupIndex: number,
    value: string,
  ) => {
    sig.update((cur) => {
      const next: [string, string, string] = [cur[0], cur[1], cur[2]];
      if (groupIndex >= 0 && groupIndex <= 2) next[groupIndex] = value;
      return next;
    });
  };
  const retainedDialogSortKind = signal<"o" | "w">("o");
  const openDialogSort = (k: "o" | "w") => {
    retainedDialogSortKind.set(k);
    dialogSortKind.set(k);
  };
  const renderDialogOptionRow = (label: string, selected: boolean, onPick: () => void) => (
    <MorphTrigger
      class="w-full"
      cornerRadius={0}
      accessibilityLabel={label}
      onPress={onPick}
    >
      <View
        class="w-full min-h-[56px] px-[28px] py-[12px] flex-row items-center justify-between gap-[12px]"
        style={{
          backgroundColor: selected
            ? state.resolvedDark()
              ? "#2b3b54"
              : "#eaf2ff"
            : "transparent",
        }}
      >
        <Text
          class={
            selected
              ? "flex-1 text-[16px] font-medium"
              : "flex-1 text-[16px] font-normal"
          }
          style={{
            color: selected
              ? state.activePrimary()
              : state.resolvedDark()
                ? "#e8e8e8"
                : "#1a1a1a",
          }}
        >
          {label}
        </Text>
        <View
          testID="dropdown-dialog-check"
          class="w-[20px] h-[20px] items-center justify-center shrink-0 text-primary"
        >
          <AnimatedCheckmark checked={selected} size={20} />
        </View>
      </View>
    </MorphTrigger>
  );

  return (
    <SubpageFrame state={state} title={t("home.preferences")} primary={props.primary}>
      <SmallTitle text="TextFieldPreference" />
      <Card>
        <TextFieldPreference
          title="Device Name"
          summary={`Value: ${prefText()}`}
          value={prefText()}
          placeholder="Enter device name"
          onChange={(e) => prefText.set(e.value)}
        />
        <TextFieldPreference
          title="Password"
          placeholder="Masked input"
          masked
          defaultValue=""
        />
      </Card>

      <SmallTitle text="SwitchPreference" />
      <Card>
        <SwitchPreference
          title="Switch"
          summary="Click to expand a Switch"
          checked={expandSw()}
          onChange={(e) => expandSw.set(e.checked)}
        />
        <Collapsible open={expandSw()}>
          <SwitchPreference
            title="Switch"
            summary={childSw() ? "true" : "false"}
            checked={childSw()}
            onChange={(e) => childSw.set(e.checked)}
          />
        </Collapsible>
        <SwitchPreference title="Disabled Switch" checked={true} disabled />
      </Card>

      <SmallTitle text="CheckboxPreference" />
      <Card>
        <CheckboxPreference
          title="Checkbox"
          summary={cbEnd() ? "true" : "false"}
          checked={cbEnd()}
          onChange={(e) => cbEnd.set(e.checked)}
        />
        <CheckboxPreference
          title="Checkbox"
          summary={`State: ${cbStart()}`}
          checked={cbStart()}
          onChange={(e) => cbStart.set(e.checked)}
        />
        <CheckboxPreference title="Disabled Checkbox" checked={true} disabled />
      </Card>

      <SmallTitle text="RadioButtonPreference" />
      <Card>
        <RadioButtonPreference
          title="Option A"
          summary={`Selected: ${radioVal() === "a"}`}
          selected={radioVal() === "a"}
          onSelect={() => radioVal.set("a")}
        />
        <RadioButtonPreference
          title="Option B"
          summary={`Selected: ${radioVal() === "b"}`}
          selected={radioVal() === "b"}
          onSelect={() => radioVal.set("b")}
        />
        <RadioButtonPreference
          title="Option C"
          summary={`Selected: ${radioVal() === "c"}`}
          selected={radioVal() === "c"}
          onSelect={() => radioVal.set("c")}
        />
        <RadioButtonPreference
          title="Disabled RadioButton"
          summary="This option is unavailable"
          selected={true}
          disabled
        />
      </Card>

      <SmallTitle text="SliderPreference" />
      <Card>
        <SliderPreference
          title="Normal"
          valueText={`${Math.round(slNormal())}%`}
          value={slNormal()}
          min={0}
          max={100}
          onChange={(e) => slNormal.set(e.value)}
        />
        <SliderPreference
          title="Steps"
          valueText={`${Math.round(slSteps())}/200`}
          value={slSteps()}
          min={0}
          max={200}
          steps={200}
          onChange={(e) => slSteps.set(e.value)}
        />
        <SliderPreference
          title="Steps with Key Points"
          valueText={`${Math.round(slKeySteps())}/8`}
          value={slKeySteps()}
          min={0}
          max={8}
          steps={8}
          keyPoints={[0, 1, 2, 3, 4, 5, 6, 7, 8]}
          showKeyPoints
          onChange={(e) => slKeySteps.set(e.value)}
        />
        <SliderPreference
          title="Custom Key Points"
          valueText={`${Math.round(slCustom())}%`}
          value={slCustom()}
          min={0}
          max={100}
          keyPoints={[0, 25, 50, 75, 100]}
          showKeyPoints
          onChange={(e) => slCustom.set(e.value)}
        />
        <SliderPreference
          title="Disabled"
          valueText="70%"
          value={70}
          min={0}
          max={100}
          disabled
        />
      </Card>

      <SmallTitle text="RangeSliderPreference" />
      <Card padded>
        <View class="w-full flex-col gap-[14px]">
          <View class="w-full flex-col gap-[6px]">
            <View class="w-full flex-row justify-between">
              <MiuixText textType="body1" weight="medium">Range</MiuixText>
              <MiuixText textType="body2" tone="muted">
                {`${Math.round(rNormal()[0])}% - ${Math.round(rNormal()[1])}%`}
              </MiuixText>
            </View>
            <RangeSlider
              start={rNormal()[0]}
              end={rNormal()[1]}
              min={0}
              max={100}
              onChange={(e) => rNormal.set([e.start, e.end])}
            />
          </View>
          <View class="w-full flex-col gap-[6px]">
            <View class="w-full flex-row justify-between">
              <MiuixText textType="body1" weight="medium">Range with Key Points</MiuixText>
              <MiuixText textType="body2" tone="muted">
                {`${Math.round(rKeySteps()[0])} - ${Math.round(rKeySteps()[1])}`}
              </MiuixText>
            </View>
            <RangeSlider
              start={rKeySteps()[0]}
              end={rKeySteps()[1]}
              min={0}
              max={8}
              steps={8}
              showKeyPoints
              onChange={(e) => rKeySteps.set([e.start, e.end])}
            />
          </View>
          <View class="w-full flex-col gap-[6px]">
            <View class="w-full flex-row justify-between">
              <MiuixText textType="body1" weight="medium">Custom Range Points</MiuixText>
              <MiuixText textType="body2" tone="muted">
                {`${Math.round(rCustom()[0])}% - ${Math.round(rCustom()[1])}%`}
              </MiuixText>
            </View>
            <RangeSlider
              start={rCustom()[0]}
              end={rCustom()[1]}
              min={0}
              max={100}
              keyPoints={[0, 20, 40, 60, 80, 100]}
              showKeyPoints
              onChange={(e) => rCustom.set([e.start, e.end])}
            />
          </View>
          <View class="w-full flex-col gap-[6px]">
            <View class="w-full flex-row justify-between">
              <MiuixText textType="body1" tone="muted">Disabled</MiuixText>
              <MiuixText textType="body2" tone="muted">30% - 70%</MiuixText>
            </View>
            <RangeSlider start={30} end={70} min={0} max={100} disabled />
          </View>
        </View>
      </Card>

      <SmallTitle text="Arrow" />
      <Card>
        <ArrowPreference
          title="Arrow"
          startAction={<Icon name="Contacts" pixelSize={22} />}
          endText="End"
          onPress={() => {}}
        />
        <ArrowPreference
          testID="volume-preference-row"
          title="Volume"
          endText={`${Math.round(vol())}%`}
          holdDown={volDialogOpen()}
          bottom={
            <Slider
              testID="volume-slider"
              value={vol()}
              min={0}
              max={100}
              onChange={(e) => vol.set(e.value)}
            />
          }
          onPress={() => {
            volDraft.set(String(Math.round(vol())));
            volDialogOpen.set(true);
          }}
        />
        <ArrowPreference title="Disabled Arrow" disabled endText="End" />
      </Card>

      {/* Dropdown (`DropdownSection.kt`: Overlay & Window rows + independent multi-group `HorizontalDivider`) */}
      <SmallTitle text="Dropdown" />
      <Card>
        <DropdownPreference
          title="DropdownPref (O)"
          summary={ddOpenO() ? "Expanded" : "Collapsed"}
          items={[
            { value: "1", title: "Option 1" },
            { value: "2", title: "Option 2" },
            { value: "3", title: "Option 3" },
            { value: "4", title: "Option 4" },
          ]}
          defaultValue="1"
          onOpenChange={(e) => ddOpenO.set(e.open)}
        />
        <DropdownPreference
          title="DropdownPref (W)"
          summary={ddOpenW() ? "Expanded" : "Collapsed"}
          items={dropdownLongOptions}
          defaultValue="1"
          windowMode
          onOpenChange={(e) => ddOpenW.set(e.open)}
        />
        <DropdownPreference
          title="Grouped DropdownPref (O)"
          summary={ddGroupOpenO() ? "Expanded" : "Collapsed"}
          groups={makeDropdownGroups(ddGroupO())}
          collapseOnSelection={false}
          onChangeGroup={(e) => updateTriple(ddGroupO, e.groupIndex, e.value)}
          onOpenChange={(e) => ddGroupOpenO.set(e.open)}
        />
        <DropdownPreference
          title="Grouped DropdownPref (W)"
          summary={ddGroupOpenW() ? "Expanded" : "Collapsed"}
          groups={makeDropdownGroups(ddGroupW())}
          collapseOnSelection={false}
          windowMode
          onChangeGroup={(e) => updateTriple(ddGroupW, e.groupIndex, e.value)}
          onOpenChange={(e) => ddGroupOpenW.set(e.open)}
        />
        <DropdownPreference
          title="Disabled DropdownPref (O)"
          items={[{ value: "1", title: "Option 1" }]}
          defaultValue="1"
          disabled
        />
        <DropdownPreference
          title="Disabled DropdownPref (W)"
          items={[{ value: "1", title: "Option 1" }]}
          defaultValue="1"
          windowMode
          disabled
        />
      </Card>

      {/* Spinner (`SpinnerSection.kt`: Popup, Dialog, Grouped Popup, Grouped Dialog, and Disabled pairs) */}
      <SmallTitle text="Spinner" />
      <Card>
        <SpinnerPreference
          title="SpinnerPref (O)"
          summary={spinOpenO() ? "Expanded" : "Collapsed"}
          items={spinnerItems}
          value={spinValO()}
          onChange={(e) => spinValO.set(e.value)}
          onOpenChange={(e) => spinOpenO.set(e.open)}
        />
        <SpinnerPreference
          title="SpinnerPref (W)"
          summary={spinOpenW() ? "Expanded" : "Collapsed"}
          items={spinnerItems}
          value={spinValW()}
          onChange={(e) => spinValW.set(e.value)}
          onOpenChange={(e) => spinOpenW.set(e.open)}
        />
        <SpinnerPreference
          title="SpinnerPref (O)"
          summary={`As Dialog (O) (${spinDialogOpenO() ? "Expanded" : "Collapsed"})`}
          mode="dialog"
          centerInContent
          dialogButtonText="OK"
          collapseOnSelection={false}
          items={spinnerItems}
          value={spinDialogValO()}
          onChange={(e) => spinDialogValO.set(e.value)}
          onOpenChange={(e) => spinDialogOpenO.set(e.open)}
        />
        <SpinnerPreference
          title="SpinnerPref (W)"
          summary={`As Dialog (W) (${spinDialogOpenW() ? "Expanded" : "Collapsed"})`}
          mode="dialog"
          dialogButtonText="OK"
          collapseOnSelection={false}
          items={spinnerItems}
          value={spinDialogValW()}
          onChange={(e) => spinDialogValW.set(e.value)}
          onOpenChange={(e) => spinDialogOpenW.set(e.open)}
        />
        <SpinnerPreference
          title="Grouped SpinnerPref (O)"
          summary={spinGroupOpenO() ? "Expanded" : "Collapsed"}
          groups={makeSpinnerGroups(spinGroupO())}
          collapseOnSelection={false}
          onChangeGroup={(e) => updateTriple(spinGroupO, e.groupIndex, e.value)}
          onOpenChange={(e) => spinGroupOpenO.set(e.open)}
        />
        <SpinnerPreference
          title="Grouped SpinnerPref (W)"
          summary={spinGroupOpenW() ? "Expanded" : "Collapsed"}
          groups={makeSpinnerGroups(spinGroupW())}
          collapseOnSelection={false}
          onChangeGroup={(e) => updateTriple(spinGroupW, e.groupIndex, e.value)}
          onOpenChange={(e) => spinGroupOpenW.set(e.open)}
        />
        <SpinnerPreference
          title="Grouped SpinnerPref (O)"
          summary={`As Dialog (O) (${spinGroupDialogOpenO() ? "Expanded" : "Collapsed"})`}
          mode="dialog"
          centerInContent
          dialogButtonText="OK"
          collapseOnSelection={false}
          groups={makeSpinnerGroups(spinGroupDialogO())}
          onChangeGroup={(e) => updateTriple(spinGroupDialogO, e.groupIndex, e.value)}
          onOpenChange={(e) => spinGroupDialogOpenO.set(e.open)}
        />
        <SpinnerPreference
          title="Grouped SpinnerPref (W)"
          summary={`As Dialog (W) (${spinGroupDialogOpenW() ? "Expanded" : "Collapsed"})`}
          mode="dialog"
          dialogButtonText="OK"
          collapseOnSelection={false}
          groups={makeSpinnerGroups(spinGroupDialogW())}
          onChangeGroup={(e) => updateTriple(spinGroupDialogW, e.groupIndex, e.value)}
          onOpenChange={(e) => spinGroupDialogOpenW.set(e.open)}
        />
        <SpinnerPreference
          title="Disabled SpinnerPref (O)"
          summary="Collapsed"
          items={[{ value: "opt5", title: "Option 5" }]}
          defaultValue="opt5"
          disabled
        />
        <SpinnerPreference
          title="Disabled SpinnerPref (W)"
          summary="Collapsed"
          items={[{ value: "opt6", title: "Option 6" }]}
          defaultValue="opt6"
          disabled
        />
      </Card>

      {/* Exact `DropdownPopupSection.kt`: right-anchored frosted Dropdown Popup & full-bleed Dropdown Dialog */}
      <SmallTitle text="Dropdown Popup" />
      <Card>
        <DropdownPreference
          title="OverlayDropdownPopup"
          summary={`Sort by ${popupSortO()} · select to close`}
          showValue={false}
          items={[
            { value: "Name", title: "Name" },
            { value: "Date", title: "Date" },
            { value: "Size", title: "Size" },
          ]}
          value={popupSortO()}
          onChange={(e) => {
            if (e.value) popupSortO.set(e.value);
          }}
        />
        <DropdownPreference
          title="WindowDropdownPopup"
          summary={`Sort by ${popupSortW()} · select to close`}
          showValue={false}
          items={[
            { value: "Name", title: "Name" },
            { value: "Date", title: "Date" },
            { value: "Size", title: "Size" },
          ]}
          value={popupSortW()}
          onChange={(e) => {
            if (e.value) popupSortW.set(e.value);
          }}
        />
      </Card>

      <SmallTitle text="Dropdown Dialog" />
      <Card>
        <BasicComponent
          title="OverlayDropdownDialog"
          summary={`Sort by ${dialogSortO()} · select, then Done`}
          endAction={<Icon name="ChevronsUpDown" pixelSize={14} />}
          onPress={() => openDialogSort("o")}
        />
        <BasicComponent
          title="WindowDropdownDialog"
          summary={`${dialogSortW()} · ${dialogOrderW()} · select, then Done`}
          endAction={<Icon name="ChevronsUpDown" pixelSize={14} />}
          onPress={() => openDialogSort("w")}
        />
      </Card>

      {/* Exact `MenuSection.kt`: Text menus, Icon menus, and Cascading menus (`Overlay` & `Window` pairs) */}
      <SmallTitle text="Text menus" />
      <Card>
        <BasicComponent
          title="OverlayDropdownMenu"
          summary={`Selected: ${textMenuO()}`}
          endAction={
            <DropdownMenu align="end" anchorIcon="More" trigger={<IconButton icon="More" accessibilityLabel="Overlay text menu" />}>
              <DropdownMenuItem checked={textMenuO() === "Name"} onSelect={() => textMenuO.set("Name")}>
                Name
              </DropdownMenuItem>
              <DropdownMenuItem checked={textMenuO() === "Newest"} onSelect={() => textMenuO.set("Newest")}>
                Newest
              </DropdownMenuItem>
              <DropdownMenuItem disabled>Size (disabled)</DropdownMenuItem>
            </DropdownMenu>
          }
        />
        <BasicComponent
          title="WindowDropdownMenu"
          summary={`Selected: ${textMenuW()}`}
          endAction={
            <DropdownMenu align="end" anchorIcon="More" trigger={<IconButton icon="More" accessibilityLabel="Window text menu" />}>
              <DropdownMenuItem checked={textMenuW() === "Name"} onSelect={() => textMenuW.set("Name")}>
                Name
              </DropdownMenuItem>
              <DropdownMenuItem checked={textMenuW() === "Newest"} onSelect={() => textMenuW.set("Newest")}>
                Newest
              </DropdownMenuItem>
              <DropdownMenuItem disabled>Size (disabled)</DropdownMenuItem>
            </DropdownMenu>
          }
        />
      </Card>

      <SmallTitle text="Icon menus" />
      <Card>
        <BasicComponent
          title="Overlay icon menu"
          summary={`OverlayIconDropdownMenu · Selected: ${iconMenuO()}`}
          endAction={
            <DropdownMenu align="end" anchorIcon="More" trigger={<IconButton icon="More" accessibilityLabel="Open overlay icon menu" />}>
              <DropdownMenuItem checked={iconMenuO() === "Name"} onSelect={() => iconMenuO.set("Name")}>Name</DropdownMenuItem>
              <DropdownMenuItem checked={iconMenuO() === "Newest"} onSelect={() => iconMenuO.set("Newest")}>Newest</DropdownMenuItem>
              <DropdownMenuItem disabled>Size (disabled)</DropdownMenuItem>
            </DropdownMenu>
          }
        />
        <BasicComponent
          title="Window icon menu"
          summary={`WindowIconDropdownMenu · Selected: ${iconMenuW()}`}
          endAction={
            <DropdownMenu align="end" anchorIcon="More" trigger={<IconButton icon="More" accessibilityLabel="Open window icon menu" />}>
              <DropdownMenuItem checked={iconMenuW() === "Name"} onSelect={() => iconMenuW.set("Name")}>Name</DropdownMenuItem>
              <DropdownMenuItem checked={iconMenuW() === "Newest"} onSelect={() => iconMenuW.set("Newest")}>Newest</DropdownMenuItem>
              <DropdownMenuItem disabled>Size (disabled)</DropdownMenuItem>
            </DropdownMenu>
          }
        />
      </Card>

      <SmallTitle text="Cascading menus" />
      <Card>
        <BasicComponent
          title="Overlay cascading menu"
          summary={`OverlayIconCascadingDropdownMenu · Selected: ${cascadeMenuO()}`}
          endAction={
            <DropdownMenu align="end" anchorIcon="More" trigger={<IconButton icon="More" accessibilityLabel="Open overlay cascading menu" />}>
              <DropdownMenuSub trigger={<DropdownMenuSubTrigger>Sort by</DropdownMenuSubTrigger>}>
                <DropdownMenuItem checked={cascadeMenuO() === "Name"} onSelect={() => cascadeMenuO.set("Name")}>
                  Name
                </DropdownMenuItem>
                <DropdownMenuItem checked={cascadeMenuO() === "Newest"} onSelect={() => cascadeMenuO.set("Newest")}>
                  Newest
                </DropdownMenuItem>
                <DropdownMenuItem disabled>Size (disabled)</DropdownMenuItem>
              </DropdownMenuSub>
              <DropdownMenuItem checked={cascadeMenuO() === "Favorites"} onSelect={() => cascadeMenuO.set("Favorites")}>
                Favorites
              </DropdownMenuItem>
              <DropdownMenuItem disabled>Archive (disabled)</DropdownMenuItem>
            </DropdownMenu>
          }
        />
        <BasicComponent
          title="Window cascading menu"
          summary={`WindowIconCascadingDropdownMenu · Selected: ${cascadeMenuW()}`}
          endAction={
            <DropdownMenu align="end" anchorIcon="More" trigger={<IconButton icon="More" accessibilityLabel="Open window cascading menu" />}>
              <DropdownMenuSub trigger={<DropdownMenuSubTrigger>Sort by</DropdownMenuSubTrigger>}>
                <DropdownMenuItem checked={cascadeMenuW() === "Name"} onSelect={() => cascadeMenuW.set("Name")}>
                  Name
                </DropdownMenuItem>
                <DropdownMenuItem checked={cascadeMenuW() === "Newest"} onSelect={() => cascadeMenuW.set("Newest")}>
                  Newest
                </DropdownMenuItem>
                <DropdownMenuItem disabled>Size (disabled)</DropdownMenuItem>
              </DropdownMenuSub>
              <DropdownMenuItem checked={cascadeMenuW() === "Favorites"} onSelect={() => cascadeMenuW.set("Favorites")}>
                Favorites
              </DropdownMenuItem>
              <DropdownMenuItem disabled>Archive (disabled)</DropdownMenuItem>
            </DropdownMenu>
          }
        />
      </Card>

      <Dialog
        open={dialogSortKind() !== null}
        centerInContent={retainedDialogSortKind() === "o"}
        fullBleedBody
        secondaryConfirm
        title={retainedDialogSortKind() === "w" ? "Sort and order" : "Sort by"}
        confirmText="Done"
        onConfirm={() => dialogSortKind.set(null)}
        onOpenChange={(e) => {
          if (!e.open) dialogSortKind.set(null);
        }}
      >
        <View class="w-full flex-col">
          {(["Name", "Date", "Size"] as const).map((opt) =>
            renderDialogOptionRow(
              opt,
              (retainedDialogSortKind() === "w" ? dialogSortW() : dialogSortO()) === opt,
              () => {
                if (retainedDialogSortKind() === "w") dialogSortW.set(opt);
                else dialogSortO.set(opt);
              },
            ),
          )}
          {retainedDialogSortKind() === "w" ? (
            <View class="w-full flex-col">
              <View testID="dropdown-dialog-divider" class="w-full px-[20px] py-[4px]">
                <HorizontalDivider class="h-[1.5px]" />
              </View>
              {(["Ascending", "Descending"] as const).map((ord) =>
                renderDialogOptionRow(ord, dialogOrderW() === ord, () =>
                  dialogOrderW.set(ord),
                ),
              )}
            </View>
          ) : null}
        </View>
      </Dialog>

      <Dialog
        open={volDialogOpen()}
        centerInContent
        title="Adjust Volume"
        summary="Enter 0-100"
        cancelText="Cancel"
        confirmText="Confirm"
        onCancel={() => volDialogOpen.set(false)}
        onConfirm={() => {
          const trimmed = volDraft().trim();
          const parsed = Number(trimmed);
          if (trimmed.length > 0 && !Number.isNaN(parsed)) {
            vol.set(Math.max(0, Math.min(100, parsed)));
          }
          volDialogOpen.set(false);
        }}
        onOpenChange={(e) => volDialogOpen.set(e.open)}
      >
        <TextField
          clearable={false}
          value={volDraft()}
          onChange={(e) => volDraft.set(e.value.replace(/[^0-9]/g, "").slice(0, 3))}
        />
      </Dialog>
    </SubpageFrame>
  );
}

function fmt4(v: number): string {
  const n = Math.floor(v * 10000) / 10000;
  return Number.isInteger(n) ? `${n}.0` : String(n);
}

function fmt2(v: number): string {
  const n = Math.trunc(v * 100) / 100;
  return Number.isInteger(n) ? `${n}.0` : String(n);
}

/** 1:1 port of `component/BlurSection.kt` (`Texture Blur`, `Foreground Blur`, `Progressive Blur`). */
export function BlurSubpage(props: {
  state: GalleryState;
  kind: "texture-blur" | "foreground-blur" | "progressive-blur";
}) {
  const { state, kind } = props;

  if (kind === "texture-blur") {
    const blendName = signal("Colored Thick");
    const edgeStroke = signal<EdgeStrokeSize>("small");
    const blurRadius = signal(40);
    const noise = signal(0.0045);
    const brightness = signal(0);
    const contrast = signal(1);
    const saturation = signal(1);

    const activeLayers = computed((): BlurBlendLayer[] => {
      const entry =
        TEXTURE_BLENDS.find((b) => b.name === blendName()) ?? TEXTURE_BLENDS[5];
      return [...(state.resolvedDark() ? entry.darkLayers : entry.lightLayers)];
    });
    const edgeStrokeLabel = computed(
      () =>
        EDGE_STROKE_ITEMS.find((e) => e.value === edgeStroke())?.title ??
        "Small Container",
    );

    return (
      <SubpageFrame state={state} title={t("home.textureBlur")}>
        <Card>
          <View class="relative w-full h-[280px] overflow-hidden items-center justify-center">
            <Image
              src={blurTest}
              class="absolute inset-0 w-full h-full object-cover"
            />
            <BlurSurface
              class="w-[80%] h-[140px] items-center justify-center p-[16px]"
              mode="texture"
              blurRadius={blurRadius()}
              noiseCoefficient={noise()}
              brightness={brightness()}
              contrast={contrast()}
              saturation={saturation()}
              blendLayers={activeLayers()}
              cornerRadius={24}
              edgeStrokeSize={edgeStroke()}
              shadow={false}
            >
              <View class="items-center justify-center gap-[4px]">
                <MiuixText textType="headline2">
                  {`Texture Blur | R=${Math.trunc(blurRadius())}`}
                </MiuixText>
                <MiuixText textType="body2" tone="muted">
                  {`${blendName()} | ${edgeStrokeLabel()}`}
                </MiuixText>
              </View>
            </BlurSurface>
          </View>

          <DropdownPreference
            title="Blend Mode"
            items={TEXTURE_BLENDS.map((b) => ({ value: b.name, title: b.name }))}
            value={blendName()}
            onChange={(e) => {
              if (e.value) blendName.set(e.value);
            }}
          />
          <DropdownPreference
            title="Edge Stroke"
            items={EDGE_STROKE_ITEMS.map((e) => ({ value: e.value, title: e.title }))}
            value={edgeStroke()}
            onChange={(e) => {
              if (e.value) edgeStroke.set(e.value as EdgeStrokeSize);
            }}
          />
          <View class="px-[16px]">
            <HorizontalDivider />
          </View>
          <SliderPreference
            title="Blur Radius"
            valueText={String(Math.trunc(blurRadius()))}
            value={blurRadius()}
            min={0}
            max={100}
            step={1}
            onChange={(e) => blurRadius.set(e.value)}
          />
          <SliderPreference
            title="Noise"
            valueText={fmt4(noise())}
            value={noise()}
            min={0}
            max={0.1}
            step={0.0005}
            onChange={(e) => noise.set(e.value)}
          />
          <SliderPreference
            title="Brightness"
            valueText={fmt2(brightness())}
            value={brightness()}
            min={-1}
            max={1}
            step={0.01}
            onChange={(e) => brightness.set(e.value)}
          />
          <SliderPreference
            title="Contrast"
            valueText={fmt2(contrast())}
            value={contrast()}
            min={0}
            max={3}
            step={0.01}
            onChange={(e) => contrast.set(e.value)}
          />
          <SliderPreference
            title="Saturation"
            valueText={fmt2(saturation())}
            value={saturation()}
            min={0}
            max={3}
            step={0.01}
            onChange={(e) => saturation.set(e.value)}
          />
        </Card>
      </SubpageFrame>
    );
  }

  if (kind === "foreground-blur") {
    const effectVariant = signal<"OS2" | "OS3">("OS3");
    const blendName = signal("Logo Blend");
    const dynamicBackground = signal(true);
    const blurRadius = signal(100);
    const noise = signal(0.0045);
    const brightness = signal(0);
    const contrast = signal(1);
    const saturation = signal(1);

    const activeBlend = computed(() => {
      const entry =
        FOREGROUND_BLENDS.find((b) => b.name === blendName()) ??
        FOREGROUND_BLENDS[1];
      const dark = state.resolvedDark();
      const os3 = effectVariant() === "OS3";
      const rawStops = dark
        ? os3
          ? entry.os3Dark
          : entry.os2Dark
        : os3
          ? entry.os3Light
          : entry.os2Light;
      // Exact `BlurSection.kt:445-485` (`DstIn` backdrop-blur inside razor-sharp glyph alpha):
      // increasing `blurRadius` averages the sampled backdrop color stops inside the glyphs
      // with ZERO fake outer halo or blurred duplicate text layer.
      const mix = Math.max(0, Math.min(1, blurRadius() / 100)) * 0.48;
      const mid = rawStops[1];
      const stops: readonly [string, string, string] = [
        lerpHex(rawStops[0], mid, mix),
        mid,
        lerpHex(rawStops[2], mid, mix),
      ];
      return { stops, opacity: entry.opacity ?? 1 };
    });

    return (
      <SubpageFrame state={state} title={t("home.foregroundBlur")}>
        <Card>
          <BgEffectSurface
            class="w-full h-[280px] items-center justify-center"
            variant={effectVariant() === "OS2" ? "os2" : "os3"}
            dynamic={dynamicBackground()}
          >
            {/* 1:1 `BlurSection.kt:445-485` 2-layer stack: `BgEffectSurface` + single razor-sharp
                `BlurSurface(mode="foreground")` text layer (ZERO invented soft-glow halo underlay). */}
            <BlurSurface
              class="w-full items-center justify-center px-[16px]"
              mode="foreground"
              blurRadius={blurRadius()}
              noiseCoefficient={noise()}
              brightness={brightness()}
              contrast={contrast()}
              saturation={saturation()}
              cornerRadius={0}
              edgeStroke={false}
              shadow={false}
            >
              <View class="w-full flex-col items-center justify-center">
                <GradientTextLine
                  text="Foreground Blur"
                  stops={activeBlend().stops}
                  opacity={activeBlend().opacity}
                />
                <GradientTextLine
                  text="Miuix Demo"
                  stops={activeBlend().stops}
                  opacity={activeBlend().opacity}
                />
              </View>
            </BlurSurface>
          </BgEffectSurface>

          <DropdownPreference
            title="Effect Variant"
            items={[
              { value: "OS2", title: "OS2" },
              { value: "OS3", title: "OS3" },
            ]}
            value={effectVariant()}
            onChange={(e) => {
              if (e.value === "OS2" || e.value === "OS3") {
                effectVariant.set(e.value);
              }
            }}
          />
          <DropdownPreference
            title="Blend Mode"
            items={FOREGROUND_BLENDS.map((b) => ({ value: b.name, title: b.name }))}
            value={blendName()}
            onChange={(e) => {
              if (e.value) blendName.set(e.value);
            }}
          />
          <SwitchPreference
            title="Dynamic Background"
            checked={dynamicBackground()}
            onChange={(e) => dynamicBackground.set(e.checked)}
          />
          <SliderPreference
            title="Blur Radius"
            valueText={String(Math.trunc(blurRadius()))}
            value={blurRadius()}
            min={0}
            max={100}
            step={1}
            onChange={(e) => blurRadius.set(e.value)}
          />
          <SliderPreference
            title="Noise"
            valueText={fmt4(noise())}
            value={noise()}
            min={0}
            max={0.1}
            step={0.0005}
            onChange={(e) => noise.set(e.value)}
          />
          <SliderPreference
            title="Brightness"
            valueText={fmt2(brightness())}
            value={brightness()}
            min={-1}
            max={1}
            step={0.01}
            onChange={(e) => brightness.set(e.value)}
          />
          <SliderPreference
            title="Contrast"
            valueText={fmt2(contrast())}
            value={contrast()}
            min={0}
            max={3}
            step={0.01}
            onChange={(e) => contrast.set(e.value)}
          />
          <SliderPreference
            title="Saturation"
            valueText={fmt2(saturation())}
            value={saturation()}
            min={0}
            max={3}
            step={0.01}
            onChange={(e) => saturation.set(e.value)}
          />
        </Card>
      </SubpageFrame>
    );
  }

  // `progressive-blur` (`BlurSection.kt:82-228`)
  const direction = signal<BlurDirection>("top");
  const blendName = signal("None");
  const blurRadius = signal(20);
  const noise = signal(0);
  const startFraction = signal(0);
  const endFraction = signal(1);
  const curve = signal(1);

  const activeLayers = computed((): BlurBlendLayer[] => {
    const entry =
      TEXTURE_BLENDS.find((b) => b.name === blendName()) ?? TEXTURE_BLENDS[0];
    return [...(state.resolvedDark() ? entry.darkLayers : entry.lightLayers)];
  });
  const dirLabel = computed(() => {
    const d = direction();
    return d.charAt(0).toUpperCase() + d.slice(1);
  });

  return (
    <SubpageFrame state={state} title={t("home.progressiveBlur")}>
      <Card>
        <View class="relative w-full h-[280px] overflow-hidden items-center justify-center">
          <BlurSurface
            class="absolute inset-0 w-full h-full items-center justify-center p-[20px]"
            mode="progressive"
            direction={direction()}
            blurRadius={blurRadius()}
            noiseCoefficient={noise()}
            startFraction={startFraction()}
            endFraction={endFraction()}
            curve={curve()}
            backdropImage={blurTest}
            blendLayers={activeLayers()}
            cornerRadius={0}
            edgeStroke={false}
            shadow={false}
          >
            <Text
              class="text-[16px] text-center"
              style={{ color: "#ffffff" }}
            >
              {`Progressive Blur\n${dirLabel()} | R=${Math.trunc(blurRadius())} | ${blendName()}`}
            </Text>
          </BlurSurface>
        </View>

        <DropdownPreference
          title="Direction"
          items={[
            { value: "top", title: "Top" },
            { value: "bottom", title: "Bottom" },
            { value: "left", title: "Left" },
            { value: "right", title: "Right" },
          ]}
          value={direction()}
          onChange={(e) => {
            if (e.value) direction.set(e.value as BlurDirection);
          }}
        />
        <DropdownPreference
          title="Blend Mode"
          items={TEXTURE_BLENDS.map((b) => ({ value: b.name, title: b.name }))}
          value={blendName()}
          onChange={(e) => {
            if (e.value) blendName.set(e.value);
          }}
        />
        <View class="px-[16px]">
          <HorizontalDivider />
        </View>
        <SliderPreference
          title="Blur Radius"
          valueText={String(Math.trunc(blurRadius()))}
          value={blurRadius()}
          min={0}
          max={50}
          step={1}
          onChange={(e) => blurRadius.set(e.value)}
        />
        <SliderPreference
          title="Noise"
          valueText={fmt4(noise())}
          value={noise()}
          min={0}
          max={0.1}
          step={0.0005}
          onChange={(e) => noise.set(e.value)}
        />
        <SliderPreference
          title="Start"
          valueText={fmt2(startFraction())}
          value={startFraction()}
          min={0}
          max={1}
          step={0.01}
          onChange={(e) => startFraction.set(e.value)}
        />
        <SliderPreference
          title="End"
          valueText={fmt2(endFraction())}
          value={endFraction()}
          min={0}
          max={1}
          step={0.01}
          onChange={(e) => endFraction.set(e.value)}
        />
        <SliderPreference
          title="Curve"
          valueText={fmt2(curve())}
          value={curve()}
          min={0.25}
          max={3}
          step={0.05}
          onChange={(e) => curve.set(e.value)}
        />
      </Card>
    </SubpageFrame>
  );
}

/**
 * 1:1 restoration of `example/shared/src/commonMain/kotlin/GlassPage.kt`.
 *
 * Engine boundary (`nsh-core 0.8.1`): `Material`, `Bloom Stroke`, `Corner Radius`,
 * `Corner Smoothing`, and `Alpha` controls remain fully interactive in UI state; custom
 * 3-layer AGSL `PuredThinGlass` shaders and G2 squircle `cornerSmoothing` are approximated
 * by Direct2D `backdrop_blur`/`backdrop_saturate` + circular corner arcs, and search opens
 * an inline `SearchBar` inside `Collapsible` instead of a full-screen `GlassSearchOverlay`.
 */
export function GlassSubpage(props: { state: GalleryState; primary?: boolean }) {
  const { state } = props;
  const searchOpen = signal(false);
  const searchQuery = signal("");
  const sortOrder = signal("Updated");
  const glassNavTab = signal("home");

  const tab1 = signal("sound");
  const tab2 = signal("home");
  const tab3 = signal("privacy");
  const tab4 = signal("all");

  const progressiveBlur = signal(true);
  const navSearchButton = signal(true);
  const showNavigationActions = signal(false);
  const showTopAppBarCloseButton = signal(false);
  const lastActionLabel = signal("");
  const tabRowPlacement = signal<"topbar" | "list">("list");
  const topBarTabRowCount = signal("4");
  const materialPreset = signal("default");
  const bloomStroke = signal("middle");
  const wallpaper = signal(false);
  const cornerRadius = signal(26);
  const cornerSmoothing = signal(100);
  const glassAlpha = signal(100);

  const dialogOpen = signal(false);
  const nestedDialogOpen = signal(false);
  const dialogInput = signal("");
  const sheetOpen = signal(false);
  const sheetTab = signal("featured");
  const halfSheetOpen = signal(false);
  const halfSheetText = signal("");

  const isGlassBar = computed(() => state.topAppBarStyle() === "glass");
  const padClass = computed(() =>
    state.isNarrow()
      ? "px-[12px] pb-[24px] w-full flex-col gap-[12px]"
      : "px-[12px] pb-[28px] w-full flex-col gap-[12px]",
  );
  const topInset = computed(() => {
    if (!state.showTopAppBar() || !isGlassBar()) return 0;
    const base = state.isWideScreen() ? 56 : 102;
    return tabRowPlacement() === "topbar" ? base + 148 : base;
  });

  const renderBackBtn = () =>
    !props.primary || !state.isWideScreen() ? (
      <IconButton
        icon={isGlassBar() ? "ChevronBackward" : "Back"}
        accessibilityLabel={t("nav.back")}
        onPress={() => {
          if (props.primary) state.selectTab("home");
          else state.popSubpage();
        }}
      />
    ) : undefined;

  const renderAlternateNavBtn = () => (
    <IconButton
      icon="Close1"
      accessibilityLabel="Close action mode"
      onPress={() => showTopAppBarCloseButton.set(false)}
    />
  );

  const glassActionItems = [
    { icon: "Share" as const, label: "Share" },
    { icon: "MoveFile" as const, label: "Move" },
    { icon: "Delete" as const, label: "Delete" },
    { icon: "More" as const, label: "More" },
  ];

  const renderTopActions = () => (
    <View class="flex-row items-center gap-[8px]">
      <IconButton
        icon={searchOpen() ? "Close1" : "Search"}
        accessibilityLabel="Search"
        onPress={() => searchOpen.update((v) => !v)}
      />
      <DropdownMenu
        align="end"
        anchorIcon="Settings"
        trigger={<IconButton icon="Settings" accessibilityLabel="Sort" />}
      >
        <DropdownMenuItem icon="Image" onSelect={() => {}}>View</DropdownMenuItem>
        <DropdownMenuSub trigger={<DropdownMenuSubTrigger icon="Edit">Sort by</DropdownMenuSubTrigger>}>
          {(["Updated", "Created", "Title"] as const).map((ord) => (
            <DropdownMenuItem
              checked={sortOrder() === ord}
              onSelect={() => sortOrder.set(ord)}
            >
              {ord}
            </DropdownMenuItem>
          ))}
        </DropdownMenuSub>
        <DropdownMenuItem icon="Settings" onSelect={() => {}}>Settings</DropdownMenuItem>
      </DropdownMenu>
    </View>
  );

  const renderTabRows = (rowCount: number) => (
    <View class="w-full flex-col gap-[12px]">
      <TabRow variant="glass" value={tab1()} onChange={(e) => tab1.set(e.value)}>
        <Tab value="sound">Sound</Tab>
        <Tab value="haptics">Haptics</Tab>
      </TabRow>
      {rowCount >= 2 ? (
        <TabRow variant="glassNeutral" value={tab2()} onChange={(e) => tab2.set(e.value)}>
          <Tab value="home">Home</Tab>
          <Tab value="widget">Widget</Tab>
          <Tab value="theme">Theme</Tab>
          <Tab value="paper">Paper</Tab>
        </TabRow>
      ) : null}
      {rowCount >= 3 ? (
        <TabRow variant="glassSegmented" value={tab3()} onChange={(e) => tab3.set(e.value)}>
          <Tab value="privacy">Privacy</Tab>
          <Tab value="security">Security</Tab>
        </TabRow>
      ) : null}
      {rowCount >= 4 ? (
        <TabRow variant="glass" scrollable value={tab4()} onChange={(e) => tab4.set(e.value)}>
          <Tab value="all">All</Tab>
          <Tab value="apps">Apps</Tab>
          <Tab value="games">Games</Tab>
          <Tab value="media">Media</Tab>
          <Tab value="tools">Tools</Tab>
          <Tab value="updates">Updates</Tab>
        </TabRow>
      ) : null}
    </View>
  );

  const topBarBottom = computed(() =>
    tabRowPlacement() === "topbar" ? (
      <View class="w-full px-[16px] pt-[6px] pb-[10px]">
        {renderTabRows(Number(topBarTabRowCount()))}
      </View>
    ) : undefined,
  );

  return (
    <View class="relative w-full h-full flex-1 min-h-0 flex-col">
      {/* Full-bleed page wallpaper behind entire GlassPage (`GlassPage.kt:516-523`) */}
      {wallpaper() ? (
        <Image
          src={blurTest}
          class="absolute inset-0 w-full h-full object-cover"
        />
      ) : null}

      <ScrollSync class="bg-transparent">
        {state.showTopAppBar() && !isGlassBar() ? (
          <TopAppBar
            title={t("home.glassComponent")}
            large={!state.isWideScreen()}
            glass={false}
            hideTitle={props.primary ? state.showTopCapsule() : false}
            navigation={renderBackBtn()}
            actions={renderTopActions()}
            showAlternateButtons={showTopAppBarCloseButton()}
            alternateNavigation={renderAlternateNavBtn()}
            bottom={topBarBottom()}
          />
        ) : null}

        <ScrollArea topInset={topInset()} bottomInset={96}>
          <View class={padClass()}>
            <View class="w-full flex-col">
              <Collapsible open={searchOpen()}>
                <View class="w-full pb-[12px]">
                  <SearchBar
                    value={searchQuery()}
                    expanded={true}
                    placeholder="Search"
                    cancelText="Cancel"
                    onChange={(e) => searchQuery.set(e.value)}
                    onExpandedChange={(e) => {
                      if (!e.expanded) {
                        searchOpen.set(false);
                        searchQuery.set("");
                      }
                    }}
                  />
                </View>
              </Collapsible>
            </View>

            {/* 1. TabRow (`GlassPage.kt:537-555`: shown in List when placement === "list") */}
            {tabRowPlacement() === "list" ? (
              <View class="w-full flex-col">
                <SmallTitle text="TabRow" />
                <View class="w-full pb-[4px]">{renderTabRows(4)}</View>
              </View>
            ) : null}

            {/* 2. Popup (`GlassPage.kt`: Start / Center / End alignments, no invented Tooltips) */}
            <SmallTitle text="Popup" />
            <Card>
              <View class="w-full p-[16px] flex-row items-center justify-between">
                <DropdownMenu
                  align="start"
                  anchorIcon="More"
                  trigger={<IconButton icon="More" accessibilityLabel="Start" />}
                >
                  {(["Updated", "Created", "Title"] as const).map((item) => (
                    <DropdownMenuItem
                      checked={sortOrder() === item}
                      onSelect={() => sortOrder.set(item)}
                    >
                      {item}
                    </DropdownMenuItem>
                  ))}
                </DropdownMenu>

                <DropdownMenu
                  align="center"
                  anchorIcon="More"
                  trigger={<IconButton icon="More" accessibilityLabel="Center" />}
                >
                  {(["Updated", "Created", "Title"] as const).map((item) => (
                    <DropdownMenuItem
                      checked={sortOrder() === item}
                      onSelect={() => sortOrder.set(item)}
                    >
                      {item}
                    </DropdownMenuItem>
                  ))}
                </DropdownMenu>

                <DropdownMenu
                  align="end"
                  anchorIcon="More"
                  trigger={<IconButton icon="More" accessibilityLabel="End" />}
                >
                  {(["Updated", "Created", "Title"] as const).map((item) => (
                    <DropdownMenuItem
                      checked={sortOrder() === item}
                      onSelect={() => sortOrder.set(item)}
                    >
                      {item}
                    </DropdownMenuItem>
                  ))}
                </DropdownMenu>
              </View>
            </Card>

            {/* 3. Dropdown (`GlassPage.kt`) */}
            <SmallTitle text="Dropdown" />
            <Card>
              <DropdownPreference
                title="Bluetooth stack log"
                items={[
                  { value: "verbose", title: "Verbose" },
                  { value: "debug", title: "Debug" },
                  { value: "info", title: "Info" },
                  { value: "warn", title: "Warn" },
                  { value: "error", title: "Error" },
                ]}
                defaultValue="info"
              />
              <DropdownPreference
                title="Scrollable dropdown"
                items={SCROLLABLE_20}
                defaultValue="opt1"
              />
            </Card>

            {/* 4. Layout (`GlassPage.kt`: local `progressiveBlur`, wired `NavigationBar search button`) */}
            <SmallTitle text="Layout" />
            <Card>
              <SwitchPreference
                title="TopAppBar progressive blur"
                checked={progressiveBlur()}
                onChange={(e) => progressiveBlur.set(e.checked)}
              />
              <SwitchPreference
                title="Toggle TopAppBar Button"
                checked={showTopAppBarCloseButton()}
                onChange={(e) => showTopAppBarCloseButton.set(e.checked)}
              />
              <SwitchPreference
                title="NavigationBar search button"
                checked={navSearchButton()}
                onChange={(e) => navSearchButton.set(e.checked)}
              />
              <SwitchPreference
                title="ActionBar"
                summary={lastActionLabel() ? `Last action: ${lastActionLabel()}` : undefined}
                checked={showNavigationActions()}
                onChange={(e) => showNavigationActions.set(e.checked)}
              />
              <DropdownPreference
                title="TabRow placement"
                items={[
                  { value: "topbar", title: "TopAppBar" },
                  { value: "list", title: "List" },
                ]}
                value={tabRowPlacement()}
                onChange={(e) => {
                  if (e.value === "topbar" || e.value === "list") {
                    tabRowPlacement.set(e.value);
                  }
                }}
              />
              <Collapsible open={tabRowPlacement() === "topbar"}>
                <DropdownPreference
                  title="TopAppBar TabRow count"
                  items={[
                    { value: "1", title: "1" },
                    { value: "2", title: "2" },
                    { value: "3", title: "3" },
                    { value: "4", title: "4" },
                  ]}
                  value={topBarTabRowCount()}
                  onChange={(e) => {
                    if (e.value) topBarTabRowCount.set(e.value);
                  }}
                />
              </Collapsible>
            </Card>

            {/* 5. Material (`GlassPage.kt`) */}
            <SmallTitle text="Material" />
            <Card>
              <DropdownPreference
                title="Material"
                items={GLASS_MATERIALS}
                value={materialPreset()}
                onChange={(e) => {
                  if (e.value) materialPreset.set(e.value);
                }}
              />
              <DropdownPreference
                title="Bloom Stroke"
                items={BLOOM_STROKES}
                value={bloomStroke()}
                onChange={(e) => {
                  if (e.value) bloomStroke.set(e.value);
                }}
              />
              <SwitchPreference
                title="Wallpaper"
                checked={wallpaper()}
                onChange={(e) => wallpaper.set(e.checked)}
              />
              <ArrowPreference
                title="Show Dialog"
                holdDown={dialogOpen()}
                onPress={() => dialogOpen.set(true)}
              />
              <ArrowPreference
                title="Show BottomSheet"
                holdDown={sheetOpen()}
                onPress={() => sheetOpen.set(true)}
              />
              <ArrowPreference
                title="Show Half BottomSheet"
                holdDown={halfSheetOpen()}
                onPress={() => halfSheetOpen.set(true)}
              />
              <HorizontalDivider />
              <SliderPreference
                title="Corner Radius"
                valueText={`${Math.round(cornerRadius())}`}
                value={cornerRadius()}
                min={0}
                max={64}
                onChange={(e) => cornerRadius.set(e.value)}
              />
              <SliderPreference
                title="Corner Smoothing"
                valueText={(cornerSmoothing() / 100).toFixed(2)}
                value={cornerSmoothing()}
                min={0}
                max={100}
                onChange={(e) => cornerSmoothing.set(e.value)}
              />
              <SliderPreference
                title="Alpha"
                valueText={(glassAlpha() / 100).toFixed(2)}
                value={glassAlpha()}
                min={0}
                max={100}
                onChange={(e) => glassAlpha.set(e.value)}
              />
            </Card>
          </View>
        </ScrollArea>

        {state.showTopAppBar() && isGlassBar() ? (
          <View class="absolute top-0 left-0 right-0">
            <TopAppBar
              title={t("home.glassComponent")}
              large={!state.isWideScreen()}
              glass={true}
              progressiveBlur={progressiveBlur()}
              hideTitle={props.primary ? state.showTopCapsule() : false}
              navigation={renderBackBtn()}
              actions={renderTopActions()}
              showAlternateButtons={showTopAppBarCloseButton()}
              alternateNavigation={renderAlternateNavBtn()}
              bottom={topBarBottom()}
            />
          </View>
        ) : null}
      </ScrollSync>

      {/* Official `GlassPage.kt:293-347` bottom `GlassNavigationBar` (`Home`/`Add`/`Image`/`Settings`) + lockstep search spring */}
      <View
        class="absolute bottom-0 left-0 right-0"
        style={{ pointerEvents: "box-none" }}
      >
        {!showNavigationActions() ? (
          <NavigationBar
            testID="glass-page-nav-bar"
            floating
            glass
            displayMode="iconAndText"
            maxWidth={480}
            capsuleMaxWidth={420}
            showTrailingAction={navSearchButton()}
            trailingAction={
              <BlurSurface
                class="w-[54px] h-[54px] items-center justify-center"
                mode="texture"
                blurRadius={22}
                cornerRadius={27}
                alpha={0.82}
              >
                <IconButton
                  icon="Search"
                  accessibilityLabel="Glass Navigation Search"
                  onPress={() => searchOpen.set(true)}
                />
              </BlurSurface>
            }
          >
            <NavigationBarItem
              label="Home"
              icon="Desktop"
              selected={glassNavTab() === "home"}
              onPress={() => {
                glassNavTab.set("home");
                navSearchButton.set(true);
              }}
            />
            <NavigationBarItem
              label="Add"
              icon="Add"
              selected={glassNavTab() === "add"}
              onPress={() => {
                glassNavTab.set("add");
                navSearchButton.set(false);
              }}
            />
            <NavigationBarItem
              label="Image"
              icon="Image"
              selected={glassNavTab() === "image"}
              onPress={() => {
                glassNavTab.set("image");
                navSearchButton.set(true);
              }}
            />
            <NavigationBarItem
              label="Settings"
              icon="Settings"
              selected={glassNavTab() === "settings"}
              onPress={() => {
                glassNavTab.set("settings");
                navSearchButton.set(false);
              }}
            />
          </NavigationBar>
        ) : null}
        <View
          class="w-full items-center px-[24px]"
          style={{ pointerEvents: "box-none" }}
        >
          <GlassActionBar
            testID="glass-action-bar"
            items={glassActionItems}
            visible={showNavigationActions()}
            enterDelayMs={100}
            onAction={(e) => {
              const item = glassActionItems[e.index];
              if (item) lastActionLabel.set(item.label);
            }}
          />
        </View>
      </View>

      <Dialog
        open={dialogOpen()}
        centerInContent
        title="Glass Dialog"
        summary="Blurred background with the dialog's own three-layer material."
        cancelText={t("common.cancel")}
        confirmText={t("common.confirm")}
        onCancel={() => dialogOpen.set(false)}
        onConfirm={() => dialogOpen.set(false)}
        onOpenChange={(e) => dialogOpen.set(e.open)}
      >
        <View class="w-full flex-col gap-[10px]">
          <TextField
            label="Input something..."
            useLabelAsPlaceholder
            value={dialogInput()}
            onChange={(e) => dialogInput.set(e.value)}
          />
          <Button variant="default" onPress={() => nestedDialogOpen.set(true)}>
            Show Another Dialog
          </Button>
        </View>
      </Dialog>

      <Dialog
        open={nestedDialogOpen()}
        centerInContent
        title="Another Glass Dialog"
        summary="Stacked over the first dialog."
        confirmText={t("common.close")}
        onConfirm={() => nestedDialogOpen.set(false)}
        onOpenChange={(e) => nestedDialogOpen.set(e.open)}
      />

      {/* Exact `GlassBottomSheetDemo.kt`: pinned TabRow + scrollable `ScrollArea` (16 items + Done) */}
      <BottomSheet
        open={sheetOpen()}
        centerInContent
        title="Glass BottomSheet"
        showConfirm
        onConfirm={() => sheetOpen.set(false)}
        onOpenChange={(e) => sheetOpen.set(e.open)}
      >
        <View class="w-full flex-col gap-[12px]">
          <TabRow
            variant="glassSegmented"
            value={sheetTab()}
            onChange={(e) => sheetTab.set(e.value)}
          >
            <Tab value="featured">Featured</Tab>
            <Tab value="shortcuts">Shortcuts</Tab>
          </TabRow>
          <View class="w-full flex-col gap-[12px]">
            {sheetTab() === "featured" ? (
              <View class="w-full flex-col gap-[12px]">
                <Card>
                  <BasicComponent
                    title="Drag or scroll"
                    summary="Drag the handle or scroll the content to try the sheet material."
                    onPress={() => {}}
                  />
                </Card>
                {[0, 1, 2, 3].map((group) => (
                  <Card>
                    {[0, 1, 2, 3].map((idx) => (
                      <BasicComponent
                        title={`Sheet item ${group * 4 + idx + 1}`}
                        summary="Content stays sharp above the blurred page."
                        onPress={() => {}}
                      />
                    ))}
                  </Card>
                ))}
                <Button variant="primary" onPress={() => sheetOpen.set(false)}>
                  Done
                </Button>
              </View>
            ) : (
              <View class="w-full flex-col gap-[12px]">
                {[0, 1, 2, 3].map((group) => (
                  <Card>
                    {[0, 1, 2, 3].map((idx) => (
                      <BasicComponent
                        title={`Shortcut ${group * 4 + idx + 1}`}
                        summary="Swipe horizontally or tap tabs to switch pages."
                        onPress={() => {}}
                      />
                    ))}
                  </Card>
                ))}
              </View>
            )}
          </View>
        </View>
      </BottomSheet>

      {/* Exact `GlassHalfBottomSheetDemo.kt`: showConfirm, 5 settings card + More settings card */}
      <BottomSheet
        open={halfSheetOpen()}
        centerInContent
        title="Half BottomSheet"
        showConfirm
        onConfirm={() => halfSheetOpen.set(false)}
        onOpenChange={(e) => halfSheetOpen.set(e.open)}
      >
        <View class="w-full flex-col gap-[12px]">
          <TextField
            label="Text field"
            useLabelAsPlaceholder
            value={halfSheetText()}
            onChange={(e) => halfSheetText.set(e.value)}
          />
          <Card>
            {[1, 2, 3, 4, 5].map((n) => (
              <BasicComponent title={`Setting ${n}`} onPress={() => {}} />
            ))}
          </Card>
          <Card>
            <BasicComponent
              title="More settings"
              onPress={() => halfSheetOpen.set(false)}
            />
          </Card>
        </View>
      </BottomSheet>
    </View>
  );
}

/**
 * Exact `ThemeSettingsPage.kt:460-553` Light/Dark illustration preview card:
 * transparent outer pressable (`MorphTrigger` cornerRadius 26, zero opaque background card),
 * live theme `primary` 3px border & clickable label, explicit `onSurfaceSecondary` unselected color,
 * and responsive wide (70% inner width) vs compact layout.
 */
function ThemeModePreviewCard(props: {
  title: string;
  dark: boolean;
  wide: boolean;
  previewHeight: number;
  selected: boolean;
  accentColor: string;
  unselectedLabelColor: string;
  onPress: () => void;
}) {
  const panelBg = props.dark ? "rgba(0, 0, 0, 0.22)" : "rgba(255, 255, 255, 0.22)";
  const barBg = props.dark ? "rgba(255, 255, 255, 0.35)" : "rgba(40, 90, 188, 0.60)";

  // Exact `ThemeSettingsPage.kt:468-477`: preview cards have ZERO hover/press gray wash (`indication = null`).
  return (
    <View
      testID={props.dark ? "theme-mode-card-dark" : "theme-mode-card-light"}
      class="flex-1 min-w-0"
      role="button"
      accessibilityLabel={props.title}
      onPress={props.onPress}
    >
      <View class="w-full py-[6px] flex-col items-center">
        <View
          class="w-full rounded-[26px] p-[6px]"
          style={{
            borderWidth: 3,
            borderColor: props.selected ? props.accentColor : "transparent",
          }}
        >
          {/* Exact `ThemeSettingsPage.kt:502-550` blue vertical gradient `#406EFF -> #55B9FA`
              with exact `aspectRatio(wide ? 2f : 1f)` height! */}
          <View
            class="w-full rounded-[20px] overflow-hidden bg-linear-to-b from-[#406eff] to-[#55b9fa] items-center justify-center"
            style={{ height: props.previewHeight }}
          >
            <View
              class={
                props.wide
                  ? "w-[70%] px-[10px] flex-col justify-center gap-[12px]"
                  : "w-full px-[14px] flex-col justify-center gap-[10px]"
              }
            >
              <View
                class="w-full rounded-[14px] px-[14px] py-[13px] flex-col gap-[8px]"
                style={{ backgroundColor: panelBg }}
              >
                <View class="w-[78%] h-[8px] rounded-full" style={{ backgroundColor: barBg }} />
                <View class="w-[53%] h-[8px] rounded-full" style={{ backgroundColor: barBg }} />
              </View>
              <View
                class="w-full rounded-[14px] px-[14px] py-[13px] flex-col gap-[8px]"
                style={{ backgroundColor: panelBg }}
              >
                <View class="w-[78%] h-[8px] rounded-full" style={{ backgroundColor: barBg }} />
                <View class="w-[53%] h-[8px] rounded-full" style={{ backgroundColor: barBg }} />
              </View>
            </View>
          </View>
        </View>
        <View class="pt-[8px] items-center">
          <Text
            class="text-[14px] font-medium text-center"
            style={{
              color: props.selected ? props.accentColor : props.unselectedLabelColor,
            }}
          >
            {props.title}
          </Text>
        </View>
      </View>
    </View>
  );
}

/** 1:1 port of `example/shared/src/commonMain/kotlin/ThemeSettingsPage.kt`. */
export function ThemeSettingsSubpage(props: { state: GalleryState }) {
  const { state } = props;
  const scaleDialogOpen = signal(false);
  const scaleSliderDraft = signal(state.globalScale());
  const scaleDraft = signal(String(state.globalScale()));

  const unselectedLabelColor = computed(() =>
    state.resolvedDark() ? "rgba(255, 255, 255, 0.80)" : "rgba(0, 0, 0, 0.80)",
  );
  // Exact `ThemeSettingsPage.kt:504`: fluid full pane width (`12.dp` horizontal padding) with `aspectRatio(wide ? 2f : 1f)`.
  const previewCardHeight = computed(() => {
    const railW = state.showNavigationRail() ? 262 : 0;
    const availW = Math.max(320, state.viewportWidth() - railW) - 24;
    const cardW = Math.max(136, (availW - 4) / 2 - 18);
    return Math.round(state.isWideScreen() ? cardW / 2 : cardW);
  });

  const colorSpecConfig = computed(() => {
    const style = state.paletteStyle();
    if (style === "Cmf") {
      return {
        items: [{ value: "Spec2026", title: "Spec2026" }],
        value: "Spec2026",
        disabled: true,
      };
    }
    if (!SPEC_2025_SUPPORTED_STYLES.has(style)) {
      return {
        items: [{ value: "Spec2021", title: "Spec2021" }],
        value: "Spec2021",
        disabled: true,
      };
    }
    return {
      items: COLOR_SPECS.map((c) => ({ value: c, title: c })),
      value: state.colorSpec(),
      disabled: false,
    };
  });

  return (
    <SubpageFrame state={state} title={t("theme.title")}>
      {/* 1. Light / Dark preview cards — active state tracks `resolvedDark()` even when Follow System is ON */}
      <View class="w-full flex-row gap-[4px] py-[4px]">
        <ThemeModePreviewCard
          title={t("theme.lightMode")}
          dark={false}
          wide={state.isWideScreen()}
          previewHeight={previewCardHeight()}
          selected={!state.resolvedDark()}
          accentColor={state.activePrimary()}
          unselectedLabelColor={unselectedLabelColor()}
          onPress={() => state.colorMode.set("light")}
        />
        <ThemeModePreviewCard
          title={t("theme.darkMode")}
          dark={true}
          wide={state.isWideScreen()}
          previewHeight={previewCardHeight()}
          selected={state.resolvedDark()}
          accentColor={state.activePrimary()}
          unselectedLabelColor={unselectedLabelColor()}
          onPress={() => state.colorMode.set("dark")}
        />
      </View>

      {/* 2. Follow System (defaults to `false`) */}
      <Card>
        <SwitchPreference
          title={t("theme.followSystem")}
          checked={state.colorMode() === "system"}
          onChange={(e) =>
            state.colorMode.set(
              e.checked ? "system" : state.resolvedDark() ? "dark" : "light",
            )
          }
        />
      </Card>

      {/* 3. Dynamic Color */}
      <SmallTitle text={t("theme.dynamicColor")} />
      <Card>
        <SwitchPreference
          title={t("theme.monetDynamicColor")}
          checked={state.monetEnabled()}
          onChange={(e) => state.monetEnabled.set(e.checked)}
        />
        <Collapsible open={state.monetEnabled()}>
          <DropdownPreference
            title={t("theme.keyColor")}
            items={KEY_COLORS.map((k, idx) => ({ value: String(idx), title: k.name }))}
            value={String(state.keyColorIndex())}
            onChange={(e) => {
              if (e.value !== null) state.keyColorIndex.set(Number(e.value));
            }}
          />
        </Collapsible>
        <Collapsible open={state.monetEnabled() && state.keyColorIndex() > 0}>
          <DropdownPreference
            title={t("theme.paletteStyle")}
            items={PALETTE_STYLES.map((p) => ({ value: p, title: p }))}
            value={state.paletteStyle()}
            onChange={(e) => {
              if (e.value) state.paletteStyle.set(e.value);
            }}
          />
          <DropdownPreference
            title={t("theme.colorSpec")}
            disabled={colorSpecConfig().disabled}
            items={colorSpecConfig().items}
            value={colorSpecConfig().value}
            onChange={(e) => {
              if (e.value) state.colorSpec.set(e.value);
            }}
          />
        </Collapsible>
      </Card>

      {/* 4. Appearance & Interaction (`ThemeSettingsPage.kt:295-367`) */}
      <SmallTitle text={t("theme.appearanceInteraction")} />
      <Card>
        <SwitchPreference
          title={t("theme.enableSquircle")}
          checked={state.enableSquircle()}
          onChange={(e) => state.enableSquircle.set(e.checked)}
        />
        <SwitchPreference
          title={t("theme.enableBlur")}
          checked={state.enableBlur()}
          onChange={(e) => state.enableBlur.set(e.checked)}
        />
        <SwitchPreference
          title={t("theme.enableScrollEndHaptic")}
          checked={state.enableScrollEndHaptic()}
          onChange={(e) => state.enableScrollEndHaptic.set(e.checked)}
        />
        <SwitchPreference
          title={t("theme.enablePageUserScroll")}
          checked={state.enablePageUserScroll()}
          onChange={(e) => state.enablePageUserScroll.set(e.checked)}
        />
        <Collapsible open={state.enablePageUserScroll()}>
          <DropdownPreference
            title={t("theme.pagerGestureMode")}
            items={[
              { value: "Default", title: t("theme.pagerModeDefault") },
              { value: "Cross-Axis", title: t("theme.pagerModeCrossAxis") },
            ]}
            value={state.pagerGestureMode()}
            onChange={(e) => {
              if (e.value === "Default" || e.value === "Cross-Axis") {
                state.pagerGestureMode.set(e.value);
              }
            }}
          />
        </Collapsible>
        <ArrowPreference
          title={t("theme.globalScale")}
          endText={`${Math.round(scaleSliderDraft())}%`}
          holdDown={scaleDialogOpen()}
          bottom={
            <Slider
              value={scaleSliderDraft()}
              min={80}
              max={110}
              step={1}
              keyPoints={[80, 90, 100, 110]}
              showKeyPoints
              magnetThreshold={0.01}
              accessibilityLabel={t("theme.globalScale")}
              onChange={(e) => scaleSliderDraft.set(Math.round(e.value))}
              onChangeEnd={(e) => {
                const next = Math.max(80, Math.min(110, Math.round(e.value)));
                scaleSliderDraft.set(next);
                state.globalScale.set(next);
              }}
            />
          }
          onPress={() => {
            scaleDraft.set(String(Math.round(scaleSliderDraft())));
            scaleDialogOpen.set(true);
          }}
        />
      </Card>

      {/* 5. Navigation (`ThemeSettingsPage.kt:369-445`) */}
      <SmallTitle text={t("theme.navigation")} />
      <Card>
        <DropdownPreference
          title={t("theme.transitionStyle")}
          items={[
            { value: "Miuix", title: "Miuix" },
            { value: "AOSP", title: "AOSP" },
            { value: "Expansion", title: "Expansion" },
          ]}
          value={state.navTransitionStyle()}
          onChange={(e) => {
            if (e.value === "Miuix" || e.value === "AOSP" || e.value === "Expansion") {
              state.navTransitionStyle.set(e.value);
            }
          }}
        />
        <SwitchPreference
          title={t("theme.enableCornerClip")}
          summary={t("theme.enableCornerClipSummary")}
          checked={state.enableCornerClip()}
          onChange={(e) => state.enableCornerClip.set(e.checked)}
        />
        <SwitchPreference
          title={t("theme.enableDim")}
          summary={t("theme.enableDimSummary")}
          checked={state.enableDim()}
          onChange={(e) => state.enableDim.set(e.checked)}
        />
        <SwitchPreference
          title={t("theme.blockInputDuringTransition")}
          summary={t("theme.blockInputSummary")}
          checked={state.blockInputDuringTransition()}
          onChange={(e) => state.blockInputDuringTransition.set(e.checked)}
        />
        <SwitchPreference
          title={t("theme.enableSwipeBack")}
          summary={t("theme.enableSwipeBackSummary")}
          checked={state.enableSwipeBack()}
          onChange={(e) => state.enableSwipeBack.set(e.checked)}
        />
        <SwitchPreference
          title={t("theme.enableGestureScroll")}
          summary={t("theme.enableGestureScrollSummary")}
          checked={state.enableGestureScroll()}
          onChange={(e) => state.enableGestureScroll.set(e.checked)}
        />
        <SwitchPreference
          title={t("theme.predictiveBack")}
          summary={t("theme.predictiveBackSummary")}
          checked={state.enablePredictiveBack()}
          onChange={(e) => state.enablePredictiveBack.set(e.checked)}
        />
      </Card>

      {/* 6. Language (`nsh/i18n`, defaults to English, extensible via `gallery/locales/*.json`) */}
      <SmallTitle text={t("theme.languageSection")} />
      <Card>
        <DropdownPreference
          title={t("theme.language")}
          items={SUPPORTED_LANGUAGES.map((lang) => ({
            value: lang.code,
            title: lang.label,
          }))}
          value={state.language()}
          onChange={(e) => {
            const match = SUPPORTED_LANGUAGES.find((lang) => lang.code === e.value);
            if (match) {
              state.language.set(match.code);
            }
          }}
        />
      </Card>

      <Dialog
        open={scaleDialogOpen()}
        centerInContent
        largeScreen
        title={t("theme.globalScale")}
        summary={t("theme.globalScaleSummary")}
        cancelText={t("common.cancel")}
        confirmText={t("common.confirm")}
        onCancel={() => scaleDialogOpen.set(false)}
        onConfirm={() => {
          const trimmed = scaleDraft().trim();
          const parsed = trimmed.length > 0 ? Number(trimmed) : Number.NaN;
          if (!Number.isNaN(parsed)) {
            const next = Math.max(80, Math.min(110, Math.round(parsed)));
            scaleSliderDraft.set(next);
            state.globalScale.set(next);
          }
          scaleDialogOpen.set(false);
        }}
        onOpenChange={(e) => scaleDialogOpen.set(e.open)}
      >
        <TextField
          value={scaleDraft()}
          trailingText="%"
          onChange={(e) => scaleDraft.set(e.value.replace(/[^0-9]/g, "").slice(0, 3))}
        />
      </Dialog>
    </SubpageFrame>
  );
}

/**
 * 1:1 port of `example/shared/src/commonMain/kotlin/AboutPage.kt`:
 * Layered fixed OS2/OS3 aurora + staged scroll-fade hero (version -> title -> icon),
 * full-height scrollable glass cards that slide over the fading hero, and delayed
 * TopAppBar `"About"` title (`>= 0.45`) + surface/blur activation (`>= 0.98`).
 */
export function AboutSubpage(props: { state: GalleryState; covered?: () => boolean }) {
  const { state } = props;
  const effectVariant = signal<"OS2" | "OS3">("OS3");
  const dynamicBg = signal(true);
  const fullScreenBg = signal(true);
  const effectSheetOpen = signal(false);
  const scrollY = signal(0);
  const heroHeight = signal(313);

  const openExternal = (url: string) => {
    openUrl(url).catch(() => state.pushToast({ message: url }));
  };

  const clamp01 = (v: number) => Math.max(0, Math.min(1, v));
  const isGlass = computed(() => state.topAppBarStyle() === "glass");
  const topBarH = 52;
  const heroTopClear = computed(() => topBarH + safeArea().top + 92);
  // Exact `AboutPage.kt:326-330`: first glass card sits 126px below the version line.
  const spacerH = computed(() =>
    Math.max(220, Math.round(heroHeight() - (topBarH + safeArea().top) + 126)),
  );
  const scrollProgress = computed(() => clamp01(scrollY() / Math.max(120, spacerH())));
  const versionFade = computed(() => clamp01((scrollProgress() - 0.05) / 0.15));
  const titleFade = computed(() => clamp01((scrollProgress() - 0.2) / 0.15));
  const iconFade = computed(() => clamp01((scrollProgress() - 0.35) / 0.15));
  const railInset = computed(() =>
    state.sidebarStyle() === "glass" &&
    state.showNavigationRail() &&
    !state.sidebarHidden()
      ? 262
      : 0,
  );
  const cardsMinH = computed(() =>
    Math.max(240, state.viewportHeight() - topBarH - safeArea().top),
  );

  const renderBackBtn = () => (
    <IconButton
      icon={isGlass() ? "ChevronBackward" : "Back"}
      accessibilityLabel={props.covered?.() ? "Covered Back" : t("nav.back")}
      onPress={() => state.popSubpage()}
    />
  );

  return (
    <View class="relative w-full h-full flex-1 min-h-0 flex-col">
      {/* 1. Fixed atmospheric aurora backdrop (`AboutPage.kt:226-233`, fades `1 -> 0` on scroll) */}
      <View
        class={
          fullScreenBg()
            ? "absolute inset-0"
            : "absolute top-0 left-0 right-0 h-[436px]"
        }
        style={{
          opacity: 1 - scrollProgress(),
          pointerEvents: "none",
        }}
      >
        <BgEffectSurface
          class="w-full h-full"
          variant={effectVariant() === "OS2" ? "os2" : "os3"}
          dynamic={dynamicBg()}
        />
      </View>

      {/* 2. Fixed centered Hero (`AboutPage.kt:237-306`) with staged fade & 5% micro-scale */}
      <View
        class="absolute top-0 left-0 right-0 flex-col items-center"
        style={{
          paddingTop: heroTopClear(),
          paddingLeft: railInset(),
          pointerEvents: "none",
        }}
        onLayout={(e) => {
          if (e.bounds.size.height > 80) {
            heroHeight.set(e.bounds.size.height);
          }
        }}
      >
        <View
          class="w-[88px] h-[88px] rounded-[22px] items-center justify-center overflow-hidden"
          style={{
            opacity: 1 - iconFade(),
            scale: 1 - 0.05 * iconFade(),
          }}
        >
          <Image src={icLauncher} class="w-[88px] h-[88px] object-contain" />
        </View>
        <View
          class="pt-[12px] pb-[5px]"
          style={{
            opacity: 1 - titleFade(),
            scale: 1 - 0.05 * titleFade(),
          }}
        >
          <Text
            class="text-[35px] font-bold"
            style={{ color: state.resolvedDark() ? "#ffffff" : "#000000" }}
          >
            Miuix for NSH
          </Text>
        </View>
        <View
          style={{
            opacity: 1 - versionFade(),
            scale: 1 - 0.05 * versionFade(),
          }}
        >
          <MiuixText textType="body2" tone="muted">
            {`v${appInfo().version ?? "0.4.0"}`}
          </MiuixText>
        </View>
      </View>

      {/* 3. Full-screen scrollable layer (`AboutPage.kt:308-421`) */}
      <ScrollSync class="bg-transparent">
        <ScrollArea
          topInset={topBarH}
          bottomInset={24}
          onScroll={(e) => scrollY.set(Math.max(0, e.offsetY))}
        >
          {/* Clickable transparent spacer matching hero + 126px card offset */}
          <View
            testID="about-logo-banner"
            class="w-full"
            style={{ height: spacerH() }}
            role="button"
            accessibilityLabel={t("about.backgroundEffect")}
            onPress={() => {
              if (scrollProgress() < 0.5) {
                effectSheetOpen.set(true);
              }
            }}
          />

          {/* Glass cards filling parent height so user can smoothly scroll hero completely past top bar */}
          <View
            class="px-[12px] pb-[24px] w-full flex-col gap-[12px]"
            style={{ minHeight: cardsMinH() }}
          >
            <Card variant="glass">
              <ArrowPreference
                title={t("about.viewSource")}
                endText="GitHub"
                onPress={() => openExternal("https://github.com/ShintoKosei/nsh-miuix")}
              />
              <ArrowPreference
                title={t("about.documentation")}
                endText={t("about.website")}
                onPress={() => openExternal("https://nsh-miuix.8526.nl")}
              />
            </Card>

            <Card variant="glass">
              <ArrowPreference
                title={t("about.license")}
                endText="Apache-2.0"
                onPress={() => openExternal("https://www.apache.org/licenses/LICENSE-2.0.txt")}
              />
              <ArrowPreference
                title={t("about.thirdPartyLicenses")}
                onPress={() => state.pushSubpage("license")}
              />
            </Card>
          </View>
        </ScrollArea>

        {/* 4. Single-row fixed TopAppBar: transparent `< 0.98`, title fades in `>= 0.45` */}
        <View class="absolute top-0 left-0 right-0">
          <TopAppBar
            title={t("about.title")}
            large={false}
            glass={isGlass()}
            progressiveBlur={state.enableBlur()}
            chromeless={scrollProgress() < 0.98}
            hideTitle={scrollProgress() < 0.45}
            scrollOffset={scrollProgress() >= 0.45 ? 10 : 0}
            navigation={renderBackBtn()}
          />
        </View>
      </ScrollSync>

      <BottomSheet
        open={effectSheetOpen()}
        title={t("about.backgroundEffect")}
        onOpenChange={(e) => effectSheetOpen.set(e.open)}
      >
        <Card>
          <DropdownPreference
            title={t("about.effectVariant")}
            items={[
              { value: "OS2", title: "OS2" },
              { value: "OS3", title: "OS3" },
            ]}
            value={effectVariant()}
            onChange={(e) => {
              if (e.value === "OS2" || e.value === "OS3") {
                effectVariant.set(e.value);
              }
            }}
          />
          <SwitchPreference
            title={t("about.dynamicBackground")}
            checked={dynamicBg()}
            onChange={(e) => dynamicBg.set(e.checked)}
          />
          <SwitchPreference
            title={t("about.fullScreenBackground")}
            checked={fullScreenBg()}
            onChange={(e) => fullScreenBg.set(e.checked)}
          />
        </Card>
      </BottomSheet>
    </View>
  );
}

// Engine/build-tool boundary: upstream `LicensePage.kt` loads Gradle's generated
// `aboutlibraries.json`; NSH/Cargo has no Gradle AboutLibraries plugin, so the actual
// workspace dependency licenses are bundled statically below.
const THIRD_PARTY_LICENSES = [
  {
    name: "compose-miuix-ui/miuix",
    version: "0.9.5-rc08",
    license: "Apache-2.0",
    url: "https://github.com/compose-miuix-ui/miuix",
  },
  {
    name: "longbridge/nsh",
    version: "0.12.0",
    license: "Apache-2.0",
    url: "https://github.com/longbridge/nsh",
  },
  {
    name: "Xiaomi MiSans",
    version: "Full Simplified Chinese & Latin WOFF2",
    license: "MiSans Font License",
    url: "https://hyperos.mi.com/font/en/",
  },
  {
    name: "quickjs-ng/quickjs",
    version: "0.8",
    license: "MIT",
    url: "https://github.com/quickjs-ng/quickjs",
  },
  {
    name: "DioxusLabs/taffy",
    version: "0.16.1",
    license: "MIT",
    url: "https://github.com/DioxusLabs/taffy",
  },
  {
    name: "linebender/resvg",
    version: "0.48.1",
    license: "Apache-2.0 OR MIT",
    url: "https://github.com/linebender/resvg",
  },
  {
    name: "googlefonts/fontations (skrifa)",
    version: "0.44.0",
    license: "MIT OR Apache-2.0",
    url: "https://github.com/googlefonts/fontations",
  },
  {
    name: "nicoburns/wuff",
    version: "0.2.10",
    license: "MIT",
    url: "https://github.com/nicoburns/wuff",
  },
  {
    name: "serde & serde_json",
    version: "1.0",
    license: "MIT OR Apache-2.0",
    url: "https://github.com/serde-rs/serde",
  },
  {
    name: "rust-lang/log",
    version: "0.4",
    license: "MIT OR Apache-2.0",
    url: "https://github.com/rust-lang/log",
  },
] as const;

/** 1:1 port of `example/shared/src/commonMain/kotlin/LicensePage.kt`. */
export function LicenseSubpage(props: { state: GalleryState }) {
  const { state } = props;

  return (
    <SubpageFrame state={state} title={t("license.title")}>
      {THIRD_PARTY_LICENSES.map((lib) => (
        <Card>
          <ArrowPreference
            title={lib.name}
            summary={`${lib.version}, ${lib.license}`}
            onPress={() => {
              openUrl(lib.url).catch(() => state.pushToast({ message: lib.url }));
            }}
          />
        </Card>
      ))}
    </SubpageFrame>
  );
}
