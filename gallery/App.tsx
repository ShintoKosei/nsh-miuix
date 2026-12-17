import {
  computed,
  effect,
  mount,
  openUrl,
  signal,
  untracked,
  View,
} from "nsh";
import { BackHandler } from "nsh/mobile";
import {
  Badge,
  FloatingActionButton,
  FloatingToolbar,
  GlassNavigationRail,
  IconButton,
  NavigationBar,
  NavigationBarItem,
  NavigationRail,
  NavigationRailItem,
  NavStack,
  Scaffold,
  TabDeck,
  TabPane,
  ThemeScope,
  Toaster,
} from "nsh-miuix";
import type { FloatingToolbarPosition as NativeToolbarPosition } from "nsh-miuix";
import { FpsMonitorOverlay } from "./components/FpsMonitorOverlay";
import { t } from "./i18n";
import { ColorPage } from "./pages/ColorPage";
import { HomePage } from "./pages/HomePage";
import { IconPage } from "./pages/IconPage";
import { SettingsPage } from "./pages/SettingsPage";
import { TextStylePage } from "./pages/TextStylePage";
import {
  BottomSheetSubpage,
  ColorPickerSubpage,
  DialogSubpage,
  PullToRefreshSubpage,
  SliderSubpage,
  SnackbarSubpage,
} from "./pages/subpages/CoreSubpages";
import {
  AboutSubpage,
  BlurSubpage,
  GlassSubpage,
  LicenseSubpage,
  PreferencesSubpage,
  ThemeSettingsSubpage,
} from "./pages/subpages/FeatureSubpages";
import {
  MultiScaffoldSubpage,
  NavigateTestSubpage,
  NestedNavSubpage,
  OverscrollLoadMoreSubpage,
} from "./pages/subpages/OtherSubpages";
import { createGalleryState } from "./state/AppState";
import type {
  FloatingToolbarPosition,
  GalleryState,
  SubpageId,
  TopTab,
} from "./state/AppState";

interface NavDest {
  id: TopTab;
  labelKey: "nav.home" | "nav.icon" | "nav.color" | "nav.textStyle" | "nav.settings";
  icon: string;
  badgeCount?: string;
  badgeDot?: boolean;
}

/** Exact 5 official top-level destinations from `AppContent.kt`. */
const DESTINATIONS: readonly NavDest[] = [
  { id: "home", labelKey: "nav.home", icon: "HomeScreen" },
  { id: "icon", labelKey: "nav.icon", icon: "Photos", badgeCount: "8" },
  { id: "color", labelKey: "nav.color", icon: "DecorationMaintenance" },
  { id: "textstyle", labelKey: "nav.textStyle", icon: "Book", badgeDot: true },
  { id: "settings", labelKey: "nav.settings", icon: "AppSettings" },
];

/**
 * Recursive multi-depth `<NavStack>` chain over `state.subpages()` so every push/pop
 * (including nested routes like `About -> Third Party Licenses`) plays full dual-layer
 * parallax, scrim dim, push/pop springs, and interactive Swipe Back.
 */
function SubpageStackLayer(props: {
  state: GalleryState;
  depth: number;
  renderBase: (covered: () => boolean) => any;
  renderSubpage: (id: SubpageId, covered: () => boolean) => any;
}) {
  const { state, depth } = props;
  const layerSubpage = computed<SubpageId | null>(() => {
    const stack = state.subpages();
    return stack.length > depth ? stack[depth] : null;
  });
  const retained = signal<SubpageId | null>(null);
  effect(() => {
    const cur = layerSubpage();
    if (cur !== null) {
      untracked(() => retained.set(cur));
    }
  });
  const isOpen = computed(() => layerSubpage() !== null);
  const isCovered = computed(() => retained() !== null);

  return (
    <NavStack
      open={isOpen()}
      transitionStyle={
        state.navTransitionStyle() === "AOSP"
          ? "aosp"
          : state.navTransitionStyle() === "Expansion"
            ? "expansion"
            : "miuix"
      }
      enableCornerClip={state.enableCornerClip()}
      enableDim={state.enableDim()}
      blockInputDuringTransition={state.blockInputDuringTransition()}
      enableSwipeBack={state.enableSwipeBack()}
      enablePredictiveBack={state.enablePredictiveBack()}
      base={
        <View
          class="w-full h-full flex-1 min-h-0 flex-col"
          accessibilityElementsHidden={isCovered()}
        >
          {props.renderBase(isCovered)}
        </View>
      }
      onSwipeBack={() => state.popSubpage()}
      onExitComplete={() => {
        if (layerSubpage() === null) {
          retained.set(null);
        }
      }}
    >
      {retained() !== null ? (
        <SubpageStackLayer
          state={state}
          depth={depth + 1}
          renderBase={(childCovered) => (
            <View
              testID={`subpage-layer-${depth}`}
              class="w-full h-full flex-1 min-h-0 flex-col"
            >
              {props.renderSubpage(retained()!, childCovered)}
            </View>
          )}
          renderSubpage={props.renderSubpage}
        />
      ) : null}
    </NavStack>
  );
}

function toNativeToolbarPosition(pos: FloatingToolbarPosition): NativeToolbarPosition {
  switch (pos) {
    case "TopStart":
      return "topStart";
    case "CenterStart":
      return "centerStart";
    case "BottomStart":
      return "bottomStart";
    case "TopEnd":
      return "topEnd";
    case "CenterEnd":
      return "centerEnd";
    case "BottomEnd":
      return "bottomEnd";
    case "TopCenter":
      return "topCenter";
    case "BottomCenter":
      return "bottomCenter";
  }
}

export default function App() {
  const state = createGalleryState();

  // Android system back on non-"home" top-level tabs returns to "home" first;
  // when already on "home" with no subpage open, register zero listeners so the app exits cleanly.
  // Guard `BackHandler?.on` because `nsh/mobile` omits `BackHandler` on Web Wasm.
  effect(() => {
    if (state.currentSubpage() !== null || state.activeTab() === "home") {
      return;
    }
    if (typeof BackHandler?.on !== "function") {
      return;
    }
    return BackHandler.on("press", () => {
      if (state.currentSubpage() !== null || state.activeTab() === "home") {
        return false;
      }
      state.selectTab("home");
      return true;
    });
  });

  const renderBadge = (dest: NavDest) => {
    if (!state.showNavigationBadge()) return undefined;
    if (dest.badgeCount) {
      return <Badge variant="destructive" text={dest.badgeCount} />;
    }
    if (dest.badgeDot) {
      return <Badge variant="destructive" dot />;
    }
    return undefined;
  };

  const renderSubpage = (id: SubpageId, covered: () => boolean) => {
    switch (id) {
      case "pull-to-refresh":
        return <PullToRefreshSubpage state={state} />;
      case "dialog":
        return <DialogSubpage state={state} />;
      case "bottom-sheet":
        return <BottomSheetSubpage state={state} />;
      case "snackbar":
        return <SnackbarSubpage state={state} />;
      case "slider":
        return <SliderSubpage state={state} />;
      case "color-picker":
        return <ColorPickerSubpage state={state} />;
      case "preferences":
        return <PreferencesSubpage state={state} />;
      case "texture-blur":
      case "foreground-blur":
      case "progressive-blur":
        return <BlurSubpage state={state} kind={id} />;
      case "glass":
        return <GlassSubpage state={state} />;
      case "nav-test":
        return <NavigateTestSubpage state={state} />;
      case "multi-scaffold-test":
        return <MultiScaffoldSubpage state={state} />;
      case "nested-nav-test":
        return <NestedNavSubpage state={state} />;
      case "overscroll-load-more":
        return <OverscrollLoadMoreSubpage state={state} />;
      case "theme-settings":
        return <ThemeSettingsSubpage state={state} />;
      case "about":
        return <AboutSubpage state={state} covered={covered} />;
      case "license":
        return <LicenseSubpage state={state} />;
    }
  };

  const primaryDeck = (
    <TabDeck
      active={state.activeTab()}
      snap={state.showNavigationRail()}
      opaqueSurface
      userScroll={state.enablePageUserScroll()}
      gestureMode={state.pagerGestureMode() === "Cross-Axis" ? "crossAxis" : "default"}
      onChange={(e) => state.selectTab(e.value as TopTab)}
    >
      <TabPane value="home">
        <HomePage state={state} />
      </TabPane>
      <TabPane value="icon">
        <IconPage state={state} />
      </TabPane>
      <TabPane value="color">
        <ColorPage state={state} />
      </TabPane>
      <TabPane value="textstyle">
        <TextStylePage state={state} />
      </TabPane>
      <TabPane value="settings">
        <SettingsPage state={state} />
      </TabPane>
      <TabPane value="preferences" swipeable={false}>
        <PreferencesSubpage state={state} primary />
      </TabPane>
      <TabPane value="glass" swipeable={false}>
        <GlassSubpage state={state} primary />
      </TabPane>
    </TabDeck>
  );

  return (
    <ThemeScope
      class="w-full h-full flex-1 min-h-0 flex-col"
      appearance={state.themeAppearance()}
      themeStyle={state.themeStyle()}
      monetEnabled={state.monetEnabled()}
      monetKeyColor={state.keyColorIndex()}
      monetPaletteStyle={state.paletteStyleIndex()}
      monetColorSpec={state.colorSpecIndex()}
      globalScale={state.globalScale() / 100}
      enableScrollEndHaptic={state.enableScrollEndHaptic()}
      enableGestureScroll={state.enableGestureScroll()}
      onScaleFrame={(e) => state.animatedScale.set(e.scale)}
      tokens={state.scopeTokens()}
      surface
    >
      <View class="relative w-full h-full flex-1 min-h-0 flex-col">
        <Scaffold
          showNavigationRail={
            state.sidebarStyle() === "original" && state.showNavigationRail()
          }
          floatingNavigationRail={state.sidebarStyle() === "glass"}
          showTopCapsule={false}
          showBottomBar={
            state.showNavigationBar() &&
            state.currentSubpage() === null &&
            state.activeTab() !== "glass"
          }
          floatingBottomBar={state.useFloatingNavigationBar()}
          fabPosition={state.fabPosition()}
          glassRail={
            state.sidebarStyle() === "glass" ? (
              <GlassNavigationRail
                expanded={!state.sidebarHidden()}
                visible={state.showNavigationRail() || state.showTopCapsule()}
                active={state.currentSubpage() === null ? state.activeTab() : ""}
                items={DESTINATIONS.map((dest) => ({
                  id: dest.id,
                  label: t(dest.labelKey),
                  icon: dest.icon,
                  badgeText: dest.badgeCount ?? null,
                  badgeDot: dest.badgeDot ?? false,
                }))}
                secondaryItems={[
                  { id: "preferences", label: t("nav.preferences"), icon: "Custom" },
                  { id: "glass", label: t("nav.glass"), icon: "Wallpaper" },
                ]}
                showBadges={state.showNavigationBadge()}
                onSelect={(e) => state.selectTab(e.id as TopTab)}
                onExpandedChange={(e) => state.sidebarHidden.set(!e.expanded)}
              />
            ) : undefined
          }
          navigationRail={
            state.sidebarStyle() === "original" ? (
              <NavigationRail
                testID="navigation-rail"
                glass={false}
                collapsed={!state.shouldExpandRail()}
              >
                {DESTINATIONS.map((dest) => (
                  <NavigationRailItem
                    label={t(dest.labelKey)}
                    icon={dest.icon}
                    badge={renderBadge(dest)}
                    selected={
                      state.currentSubpage() === null && state.activeTab() === dest.id
                    }
                    onPress={() => state.selectTab(dest.id)}
                  />
                ))}
              </NavigationRail>
            ) : undefined
          }
          bottomBar={
            <NavigationBar
              testID="navigation-bar"
              floating={state.useFloatingNavigationBar()}
              glass={state.floatingNavBarStyle() === "glass"}
              floatingAlign={state.floatingNavBarPosition()}
              displayMode={state.navigationBarMode()}
            >
              {DESTINATIONS.map((dest) => (
                <NavigationBarItem
                  label={t(dest.labelKey)}
                  icon={dest.icon}
                  badge={renderBadge(dest)}
                  selected={state.activeTab() === dest.id}
                  onPress={() => state.selectTab(dest.id)}
                />
              ))}
            </NavigationBar>
          }
          floatingActionButton={
            <FloatingActionButton
              icon="Link"
              glass={state.fabStyle() === "glass"}
              hidden={!state.showFloatingActionButton()}
              accessibilityLabel="GitHub"
              onPress={() => {
                openUrl("https://github.com/ShintoKosei/nsh-miuix").catch(() => {
                  state.pushToast({
                    message: "https://github.com/ShintoKosei/nsh-miuix",
                    variant: "default",
                  });
                });
              }}
            />
          }
          floatingToolbar={
            <FloatingToolbar
              visible={state.showFloatingToolbar()}
              position={toNativeToolbarPosition(state.floatingToolbarPosition())}
              orientation={
                state.floatingToolbarOrientation() === "Horizontal"
                  ? "horizontal"
                  : "vertical"
              }
              glass={state.floatingToolbarStyle() === "glass"}
            >
              <IconButton icon="Edit" accessibilityLabel="Toolbar Edit" onPress={() => {}} />
              <IconButton icon="Delete" accessibilityLabel="Toolbar Delete" onPress={() => {}} />
              <IconButton icon="More" accessibilityLabel="Toolbar More" onPress={() => {}} />
            </FloatingToolbar>
          }
          snackbar={
            <Toaster
              items={state.toasts()}
              onAction={(e) => state.triggerToastAction(e.id)}
              onDismiss={(e) => state.dismissToast(e.id)}
            />
          }
        >
          <SubpageStackLayer
            state={state}
            depth={0}
            renderBase={() => primaryDeck}
            renderSubpage={renderSubpage}
          />
        </Scaffold>

        {state.showFPSMonitor() ? <FpsMonitorOverlay state={state} /> : null}
      </View>
    </ThemeScope>
  );
}

mount(App);
