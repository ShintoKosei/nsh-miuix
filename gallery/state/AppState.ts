import {
  colorScheme,
  computed,
  effect,
  signal,
  untracked,
  windowSize,
} from "nsh";
import type { Signal } from "nsh";
import type {
  FabPosition,
  NavigationBarDisplayMode,
  SnackbarVariant,
  ThemeAppearance,
  ThemeStyle,
  ToastItem,
} from "nsh-miuix";
import { applyLocale, DEFAULT_LOCALE } from "../i18n";
import type { SupportedLocale } from "../i18n";

export type TopTab =
  | "home"
  | "icon"
  | "color"
  | "textstyle"
  | "settings"
  | "preferences"
  | "glass";

export type SubpageId =
  | "pull-to-refresh"
  | "dialog"
  | "bottom-sheet"
  | "snackbar"
  | "slider"
  | "color-picker"
  | "preferences"
  | "texture-blur"
  | "foreground-blur"
  | "progressive-blur"
  | "glass"
  | "nav-test"
  | "multi-scaffold-test"
  | "nested-nav-test"
  | "overscroll-load-more"
  | "theme-settings"
  | "about"
  | "license";

export interface KeyColorOption {
  name: string;
  hex: string | null;
}

/** Exact official KeyColors from `example/shared/src/commonMain/kotlin/ui/Theme.kt`. */
export const KEY_COLORS: readonly KeyColorOption[] = [
  { name: "Default", hex: null },
  { name: "Blue", hex: "#3482ff" },
  { name: "Green", hex: "#36d167" },
  { name: "Purple", hex: "#7c4dff" },
  { name: "Yellow", hex: "#ffb21d" },
  { name: "Orange", hex: "#ff5722" },
  { name: "Pink", hex: "#e91e63" },
  { name: "Teal", hex: "#00bcd4" },
];

/** Exact 10 entries from `ThemePaletteStyle.entries` (incl. `Cmf`). */
export const PALETTE_STYLES = [
  "TonalSpot",
  "Neutral",
  "Vibrant",
  "Expressive",
  "Rainbow",
  "FruitSalad",
  "Monochrome",
  "Fidelity",
  "Content",
  "Cmf",
] as const;

export const SPEC_2025_SUPPORTED_STYLES = new Set<string>([
  "TonalSpot",
  "Neutral",
  "Vibrant",
  "Expressive",
]);

export const COLOR_SPECS = ["Spec2021", "Spec2025"] as const;

export const FLOATING_TOOLBAR_POSITIONS = [
  "TopStart",
  "CenterStart",
  "BottomStart",
  "TopEnd",
  "CenterEnd",
  "BottomEnd",
  "TopCenter",
  "BottomCenter",
] as const;

export type FloatingToolbarPosition = (typeof FLOATING_TOOLBAR_POSITIONS)[number];

export interface ToastOptions {
  message: string;
  variant?: SnackbarVariant;
  actionLabel?: string;
  dismissible?: boolean;
  durationMs?: number;
  onAction?: () => void;
  onDismiss?: () => void;
}

export interface GalleryState {
  // Exact 3-stage responsive viewport metrics (`AdaptiveUtils.kt` + `AppContent.kt`)
  viewportWidth: () => number;
  viewportHeight: () => number;
  isWideScreen: () => boolean;
  shouldExpandRail: () => boolean;
  isNarrow: () => boolean;
  isLandscape: () => boolean;
  iconColumns: () => number;

  // Navigation & push/pop subpage stack
  activeTab: Signal<TopTab>;
  subpages: Signal<SubpageId[]>;
  navTestDepth: Signal<number>;
  currentSubpage: () => SubpageId | null;
  pushSubpage: (page: SubpageId) => void;
  popSubpage: () => void;
  selectTab: (tab: TopTab) => void;

  // Theme & official ThemeSettingsPage.kt states
  colorMode: Signal<"system" | "light" | "dark">;
  resolvedDark: () => boolean;
  activePrimary: () => string;
  themeAppearance: () => ThemeAppearance | undefined;
  monetEnabled: Signal<boolean>;
  keyColorIndex: Signal<number>;
  paletteStyle: Signal<string>;
  paletteStyleIndex: () => number;
  colorSpec: Signal<string>;
  colorSpecIndex: () => number;
  enableSquircle: Signal<boolean>;
  enableBlur: Signal<boolean>;
  enableScrollEndHaptic: Signal<boolean>;
  enablePageUserScroll: Signal<boolean>;
  pagerGestureMode: Signal<"Default" | "Cross-Axis">;
  globalScale: Signal<number>;
  animatedScale: Signal<number>;
  navTransitionStyle: Signal<"Miuix" | "AOSP" | "Expansion">;
  enableCornerClip: Signal<boolean>;
  enableDim: Signal<boolean>;
  blockInputDuringTransition: Signal<boolean>;
  enableSwipeBack: Signal<boolean>;
  enableGestureScroll: Signal<boolean>;
  enablePredictiveBack: Signal<boolean>;
  language: Signal<SupportedLocale>;
  themeStyle: Signal<ThemeStyle>;
  scopeTokens: () => Record<string, string | number>;

  // Shell & Layout toggles (`SettingsPage.kt` + 3-stage auto responsive)
  showFPSMonitor: Signal<boolean>;
  showTopAppBar: Signal<boolean>;
  topAppBarStyle: Signal<"glass" | "original">;
  railOverride: Signal<boolean | null>;
  bottomBarOverride: Signal<boolean | null>;
  sidebarHidden: Signal<boolean>;
  showNavigationRail: () => boolean;
  showTopCapsule: () => boolean;
  showNavigationBar: () => boolean;
  hasLayoutOverride: () => boolean;
  resetLayoutAuto: () => void;
  sidebarStyle: Signal<"glass" | "original">;
  showNavigationBadge: Signal<boolean>;
  useFloatingNavigationBar: Signal<boolean>;
  floatingNavBarStyle: Signal<"glass" | "original">;
  floatingNavBarPosition: Signal<"center" | "start" | "end">;
  navigationBarMode: Signal<NavigationBarDisplayMode>;
  showFloatingToolbar: Signal<boolean>;
  floatingToolbarPosition: Signal<FloatingToolbarPosition>;
  floatingToolbarOrientation: Signal<"Horizontal" | "Vertical">;
  floatingToolbarStyle: Signal<"glass" | "original">;
  showFloatingActionButton: Signal<boolean>;
  fabPosition: Signal<FabPosition>;
  fabStyle: Signal<"glass" | "original">;

  // Toast / Snackbar queue
  toasts: Signal<ToastItem[]>;
  pushToast: (opts: ToastOptions) => string;
  dismissToast: (id: string) => void;
  dismissOldestToast: () => void;
  dismissNewestToast: () => void;
  triggerToastAction: (id: string) => void;
}

/** Exact `AdaptiveUtils.kt` wide-screen breakpoint: `width >= 840 || (width >= 600 && height / width < 1.2)`. */
export function isWideViewport(width: number, height: number): boolean {
  if (width <= 0) return false;
  return width >= 840 || (width >= 600 && height / width < 1.2);
}

/** Exact `AdaptiveUtils.kt` Stage-1 wide sidebar breakpoint (`EXPAND_RAIL_WIDTH = 1200`). */
export function isExpandedRailViewport(width: number): boolean {
  return width >= 1200;
}

export function createGalleryState(): GalleryState {
  const globalScale = signal(100);
  const animatedScale = signal(1.0);
  // Logical dp viewport width reacts smoothly to spring-driven `animatedScale` (`window_px / scale`).
  const viewportWidth = computed(() =>
    Math.round((windowSize().width || 1280) / Math.max(0.5, animatedScale())),
  );
  const viewportHeight = computed(() =>
    Math.round((windowSize().height || 800) / Math.max(0.5, animatedScale())),
  );
  const isWideScreen = computed(() =>
    isWideViewport(viewportWidth(), viewportHeight()),
  );
  const shouldExpandRail = computed(() =>
    isExpandedRailViewport(viewportWidth()),
  );
  const isNarrow = computed(() => viewportWidth() < 600);
  const isLandscape = computed(() => viewportWidth() > viewportHeight());

  const activeTab = signal<TopTab>("home");
  const subpages = signal<SubpageId[]>([]);
  const navTestDepth = signal(1);
  const currentSubpage = computed(() => {
    const stack = subpages();
    return stack.length > 0 ? stack[stack.length - 1] : null;
  });

  const pushSubpage = (page: SubpageId) => {
    subpages.update((s) => (s[s.length - 1] === page ? s : [...s, page]));
  };
  const popSubpage = () => {
    subpages.update((s) => (s.length > 0 ? s.slice(0, -1) : s));
  };
  const selectTab = (tab: TopTab) => {
    subpages.set([]);
    activeTab.set(tab);
  };

  // Theme state: `Follow System` defaults to `false` ("light") per specification, while live
  // system `colorScheme()` resolves whenever `Follow System` is turned ON (`ThemeSettingsPage.kt:117-123`).
  const colorMode = signal<"system" | "light" | "dark">("light");
  const resolvedDark = computed(() => {
    const mode = colorMode();
    if (mode === "dark") return true;
    if (mode === "light") return false;
    return colorScheme() === "dark";
  });
  const themeAppearance = computed<ThemeAppearance | undefined>(() => {
    const mode = colorMode();
    return mode === "system" ? undefined : mode;
  });
  const monetEnabled = signal(false);
  const keyColorIndex = signal(0);
  // Engine boundary (`nsh-core 0.8.1`): The settings below are wired in UI state and preserved
  // 1:1 with `ThemeSettingsPage.kt`/`SettingsPage.kt`, while runtime HCT tonal generation
  // (`paletteStyle`/`colorSpec`), `LocalDensity` scaling (`globalScale`), OS haptics
  // (`enableScrollEndHaptic`), predictive back / cross-activity nav transitions (`navTransitionStyle`,
  // `enableCornerClip`, `enableDim`, `blockInputDuringTransition`, `enableSwipeBack`,
  // `enablePredictiveBack`, `pagerGestureMode`), and FAB glass shader (`fabStyle`) have no direct
  // equivalent hooks in `nsh-core 0.8.1`.
  const paletteStyle = signal<string>("TonalSpot");
  const paletteStyleIndex = computed(() => {
    const idx = PALETTE_STYLES.indexOf(
      paletteStyle() as (typeof PALETTE_STYLES)[number],
    );
    return idx >= 0 ? idx : 0;
  });
  const colorSpec = signal<string>("Spec2021");
  const colorSpecIndex = computed(() => {
    const s = colorSpec();
    return s === "Spec2026" ? 2 : s === "Spec2025" ? 1 : 0;
  });
  const enableSquircle = signal(true);
  const enableBlur = signal(true);
  const enableScrollEndHaptic = signal(true);
  const enablePageUserScroll = signal(true);
  const pagerGestureMode = signal<"Default" | "Cross-Axis">("Cross-Axis");
  const navTransitionStyle = signal<"Miuix" | "AOSP" | "Expansion">("Miuix");
  const enableCornerClip = signal(true);
  const enableDim = signal(true);
  const blockInputDuringTransition = signal(false);
  const enableSwipeBack = signal(false);
  const enableGestureScroll = signal(false);
  const enablePredictiveBack = signal(true);
  const language = signal<SupportedLocale>(DEFAULT_LOCALE);
  // Lock initial UI language strictly to English regardless of host OS locale.
  effect(() => {
    const lang = language();
    untracked(() => applyLocale(lang));
  });
  const themeStyle = signal<ThemeStyle>("os4");

  // NOTE: Do NOT call `setColorScheme("light"|"dark")` here — on Windows NSH 0.8.1
  // overriding host appearance poisons `colorScheme()` so `Follow System` ON -> OFF
  // reads stale `"dark"`. `ThemeScope` owns subtree appearance cleanly while `colorScheme()`
  // remains the unpoisoned live OS theme.

  // Live theme primary color (`Colors.kt` Light `#3482ff` / Dark `#277af7`, or Monet seed incl. Default `#6750a4`).
  const activePrimary = computed(() => {
    if (monetEnabled()) {
      const key = KEY_COLORS[keyColorIndex()] ?? KEY_COLORS[0];
      return key.hex ?? "#6750a4";
    }
    return resolvedDark() ? "#277af7" : "#3482ff";
  });

  const scopeTokens = computed<Record<string, string | number>>(() => {
    const out: Record<string, string | number> = {};
    if (!enableSquircle()) {
      out["radius"] = "12px";
    }
    return out;
  });

  // Layout state — exact 3-stage responsive breakpoints (`AppContent.kt:225-232`):
  //   Stage 1 Wide (`>= 1200`): Expanded Left Floating Sidebar (`NavigationRail`)
  //   Stage 2 Medium (`840..1199` or `600..839 && h/w < 1.2`): Centered Top Floating Glass Capsule
  //   Stage 3 Narrow (`< 600` or `< 840 && h/w >= 1.2`): Bottom Floating `GlassNavigationBar`
  const showFPSMonitor = signal(false);

  const showTopAppBar = signal(true);
  const topAppBarStyle = signal<"glass" | "original">("glass");
  const railOverride = signal<boolean | null>(null);
  const bottomBarOverride = signal<boolean | null>(null);
  const sidebarStyle = signal<"glass" | "original">("glass");
  const sidebarHidden = signal(!isExpandedRailViewport(viewportWidth()));

  // Exact `LaunchedEffect(expandSidebar) { sidebarState.expanded = expandSidebar }` (`AppContent.kt:231`)
  // Debounce crossing the 1200px threshold by 70ms so continuous window dragging near the
  // breakpoint does not repeatedly trigger 7-channel morph springs every frame.
  let firstRailSync = true;
  let railDebounceTimer: ReturnType<typeof setTimeout> | null = null;
  effect(() => {
    const nextHidden = !shouldExpandRail();
    if (firstRailSync) {
      firstRailSync = false;
      untracked(() => sidebarHidden.set(nextHidden));
      return;
    }
    if (railDebounceTimer !== null) {
      clearTimeout(railDebounceTimer);
      railDebounceTimer = null;
    }
    railDebounceTimer = setTimeout(() => {
      railDebounceTimer = null;
      sidebarHidden.set(nextHidden);
    }, 70);
  });

  const showNavigationRail = computed(() => {
    const manual = railOverride();
    const eligible = manual !== null ? manual : isWideScreen();
    if (!eligible) return false;
    // Original sidebar stays visible in collapsed `80px` mode at Stage 2; Glass collapses to TopCapsule.
    if (sidebarStyle() === "original") return true;
    return !sidebarHidden();
  });

  const showTopCapsule = computed(() => {
    if (sidebarStyle() !== "glass") return false;
    const manual = railOverride();
    const desktopRailEligible = manual !== null ? manual : isWideScreen();
    return desktopRailEligible && sidebarHidden();
  });

  const showNavigationBar = computed(() => {
    const manual = bottomBarOverride();
    return manual !== null ? manual : !isWideScreen();
  });

  const hasLayoutOverride = computed(
    () => railOverride() !== null || bottomBarOverride() !== null,
  );
  const resetLayoutAuto = () => {
    if (railDebounceTimer !== null) {
      clearTimeout(railDebounceTimer);
      railDebounceTimer = null;
    }
    railOverride.set(null);
    bottomBarOverride.set(null);
    sidebarHidden.set(!shouldExpandRail());
  };

  const showNavigationBadge = signal(false);
  const useFloatingNavigationBar = signal(true);
  const floatingNavBarStyle = signal<"glass" | "original">("glass");
  const floatingNavBarPosition = signal<"center" | "start" | "end">("center");
  const navigationBarMode = signal<NavigationBarDisplayMode>("iconAndText");
  const showFloatingToolbar = signal(false);
  const floatingToolbarPosition = signal<FloatingToolbarPosition>("CenterStart");
  const floatingToolbarOrientation = signal<"Horizontal" | "Vertical">("Vertical");
  const floatingToolbarStyle = signal<"glass" | "original">("glass");
  const showFloatingActionButton = signal(false);
  const fabPosition = signal<FabPosition>("end");
  const fabStyle = signal<"glass" | "original">("glass");

  // Exact `IconPage.kt`: `((maxW - 24) / 80).coerceIn(3, 8)` using full fluid pane width
  const iconColumns = computed(() => {
    const railW = showNavigationRail() ? 262 : 0;
    const avail = Math.max(280, viewportWidth() - railW);
    return Math.max(3, Math.min(8, Math.floor((avail - 24) / 80)));
  });

  // Toast queue with auto-dismiss timers and `onDismiss` lifecycle callbacks
  const toasts = signal<ToastItem[]>([]);
  const actionHandlers = new Map<string, () => void>();
  const dismissHandlers = new Map<string, () => void>();
  const timers = new Map<string, ReturnType<typeof setTimeout>>();
  let nextToastId = 1;

  const clearToastInternals = (id: string) => {
    const timer = timers.get(id);
    if (timer !== undefined) {
      clearTimeout(timer);
      timers.delete(id);
    }
    actionHandlers.delete(id);
  };

  const dismissToast = (id: string) => {
    clearToastInternals(id);
    const onDismiss = dismissHandlers.get(id);
    dismissHandlers.delete(id);
    toasts.update((list) => list.filter((t) => t.id !== id));
    if (onDismiss) onDismiss();
  };

  const pushToast = (opts: ToastOptions): string => {
    const id = `toast-${nextToastId++}`;
    const item: ToastItem = {
      id,
      message: opts.message,
      variant: opts.variant ?? "default",
      actionLabel: opts.actionLabel ?? null,
      dismissible: opts.dismissible ?? false,
    };
    if (opts.onAction) {
      actionHandlers.set(id, opts.onAction);
    }
    if (opts.onDismiss) {
      dismissHandlers.set(id, opts.onDismiss);
    }
    toasts.update((list) => [...list, item]);
    const dur = opts.durationMs ?? 4000;
    if (dur > 0) {
      const handle = setTimeout(() => dismissToast(id), dur);
      timers.set(id, handle);
    }
    return id;
  };

  const dismissOldestToast = () => {
    const list = toasts();
    if (list.length > 0) dismissToast(list[0].id);
  };

  const dismissNewestToast = () => {
    const list = toasts();
    if (list.length > 0) dismissToast(list[list.length - 1].id);
  };

  const triggerToastAction = (id: string) => {
    const fn = actionHandlers.get(id);
    clearToastInternals(id);
    dismissHandlers.delete(id);
    toasts.update((list) => list.filter((t) => t.id !== id));
    if (fn) fn();
  };

  return {
    viewportWidth,
    viewportHeight,
    isWideScreen,
    shouldExpandRail,
    isNarrow,
    isLandscape,
    iconColumns,
    activeTab,
    subpages,
    navTestDepth,
    currentSubpage,
    pushSubpage,
    popSubpage,
    selectTab,
    colorMode,
    resolvedDark,
    activePrimary,
    themeAppearance,
    monetEnabled,
    keyColorIndex,
    paletteStyle,
    paletteStyleIndex,
    colorSpec,
    colorSpecIndex,
    enableSquircle,
    enableBlur,
    enableScrollEndHaptic,
    enablePageUserScroll,
    pagerGestureMode,
    globalScale,
    animatedScale,
    navTransitionStyle,
    enableCornerClip,
    enableDim,
    blockInputDuringTransition,
    enableSwipeBack,
    enableGestureScroll,
    enablePredictiveBack,
    language,
    themeStyle,
    scopeTokens,
    showFPSMonitor,
    showTopAppBar,
    topAppBarStyle,
    railOverride,
    bottomBarOverride,
    sidebarHidden,
    showNavigationRail,
    showTopCapsule,
    showNavigationBar,
    hasLayoutOverride,
    resetLayoutAuto,
    sidebarStyle,
    showNavigationBadge,
    useFloatingNavigationBar,
    floatingNavBarStyle,
    floatingNavBarPosition,
    navigationBarMode,
    showFloatingToolbar,
    floatingToolbarPosition,
    floatingToolbarOrientation,
    floatingToolbarStyle,
    showFloatingActionButton,
    fabPosition,
    fabStyle,
    toasts,
    pushToast,
    dismissToast,
    dismissOldestToast,
    dismissNewestToast,
    triggerToastAction,
  };
}
