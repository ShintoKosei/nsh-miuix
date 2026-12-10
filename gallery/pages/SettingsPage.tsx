import { appInfo, computed, View } from "nsh";
import {
  ArrowPreference,
  BasicComponent,
  Card,
  Collapsible,
  DropdownPreference,
  ScrollArea,
  ScrollSync,
  SmallTitle,
  SwitchPreference,
  TopAppBar,
} from "nsh-miuix";
import type { FabPosition, NavigationBarDisplayMode } from "nsh-miuix";
import { t } from "../i18n";
import { FLOATING_TOOLBAR_POSITIONS } from "../state/AppState";
import type { FloatingToolbarPosition, GalleryState } from "../state/AppState";

const TOOLBAR_POS_ITEMS = FLOATING_TOOLBAR_POSITIONS.map((p) => ({
  value: p,
  title: p,
}));

/** 1:1 port of `example/shared/src/commonMain/kotlin/SettingsPage.kt`. */
export function SettingsPage(props: { state: GalleryState }) {
  const { state } = props;

  const barStyleItems = computed(() => [
    { value: "original", title: t("common.original") },
    { value: "glass", title: t("common.glass") },
  ]);

  const navModeItems = computed(() => [
    { value: "iconAndText", title: t("settings.navModeIconAndText") },
    { value: "iconOnly", title: t("settings.navModeIconOnly") },
    { value: "iconWithSelectedLabel", title: t("settings.navModeIconWithSelectedLabel") },
  ]);

  const floatingNavPosItems = computed(() => [
    { value: "center", title: t("common.center") },
    { value: "start", title: t("common.start") },
    { value: "end", title: t("common.end") },
  ]);

  const toolbarOrientationItems = computed(() => [
    { value: "Horizontal", title: t("common.horizontal") },
    { value: "Vertical", title: t("common.vertical") },
  ]);

  const fabPosItems = computed(() => [
    { value: "start", title: t("common.start") },
    { value: "center", title: t("common.center") },
    { value: "end", title: t("common.end") },
    { value: "endOverlay", title: t("common.endOverlay") },
  ]);

  const padClass = computed(() =>
    state.isNarrow()
      ? "px-[12px] pb-[20px] w-full flex-col gap-[12px]"
      : "px-[12px] pb-[24px] w-full flex-col gap-[12px]",
  );

  const topInset = computed(() => {
    if (!state.showTopAppBar() || state.topAppBarStyle() !== "glass") return 0;
    return state.isWideScreen() ? 56 : 122;
  });

  const bottomInset = computed(() => {
    if (!state.showNavigationBar()) return 12;
    return state.useFloatingNavigationBar() ? 92 : 12;
  });

  const railActive = computed(() => {
    const manual = state.railOverride();
    return manual !== null ? manual : state.isWideScreen();
  });

  const appVersion = `v${appInfo().version ?? "0.1.3"}`;

  return (
    <ScrollSync>
      {state.showTopAppBar() && state.topAppBarStyle() === "original" ? (
        <TopAppBar
          title={t("settings.title")}
          subtitle={appVersion}
          large={!state.isWideScreen()}
          hideTitle={state.showTopCapsule()}
          glass={false}
        />
      ) : null}

      <ScrollArea topInset={topInset()} bottomInset={bottomInset()} emitScroll={false}>
        <View class={padClass()}>
          {/* Top Preferences Card (Exact `SettingsPage.kt:114-137` — no invented summary) */}
          <Card>
            <SwitchPreference
              title={t("settings.showFpsMonitor")}
              checked={state.showFPSMonitor()}
              onChange={(e) => state.showFPSMonitor.set(e.checked)}
            />
            <ArrowPreference
              title={t("settings.themeSettings")}
              onPress={() => state.pushSubpage("theme-settings")}
            />
          </Card>

          {/* Layout Shell Control Console (`SettingsPage.kt:139-334`) */}
          <SmallTitle text={t("settings.layout")} />
          <Card>
            <SwitchPreference
              title={t("settings.showTopAppBar")}
              checked={state.showTopAppBar()}
              onChange={(e) => state.showTopAppBar.set(e.checked)}
            />
            <Collapsible open={state.showTopAppBar()}>
              <DropdownPreference
                title={t("settings.topAppBarStyle")}
                items={barStyleItems()}
                value={state.topAppBarStyle()}
                onChange={(e) => {
                  if (e.value === "glass" || e.value === "original") {
                    state.topAppBarStyle.set(e.value);
                  }
                }}
              />
            </Collapsible>

            <SwitchPreference
              title={t("settings.showNavigationRail")}
              checked={railActive()}
              onChange={(e) => {
                state.railOverride.set(e.checked);
                if (e.checked) state.sidebarHidden.set(false);
              }}
            />
            <Collapsible open={railActive()}>
              <DropdownPreference
                title={t("settings.sidebarStyle")}
                items={barStyleItems()}
                value={state.sidebarStyle()}
                onChange={(e) => {
                  if (e.value === "glass" || e.value === "original") {
                    state.sidebarStyle.set(e.value);
                  }
                }}
              />
            </Collapsible>

            <SwitchPreference
              title={t("settings.showNavigationBar")}
              checked={state.showNavigationBar()}
              onChange={(e) => state.bottomBarOverride.set(e.checked)}
            />

            <Collapsible open={state.hasLayoutOverride()}>
              <BasicComponent
                title={t("settings.resetLayoutAuto")}
                summary={t("settings.viewportSummary", {
                  width: Math.round(state.viewportWidth()),
                  height: Math.round(state.viewportHeight()),
                })}
                onPress={() => state.resetLayoutAuto()}
              />
            </Collapsible>

            <Collapsible open={railActive() || state.showNavigationBar()}>
              <SwitchPreference
                title={t("settings.showNavigationBadge")}
                checked={state.showNavigationBadge()}
                onChange={(e) => state.showNavigationBadge.set(e.checked)}
              />
            </Collapsible>

            {/* Exact `SettingsPage.kt:200-253`: `NavigationBar Mode` precedes `Use FloatingNavigationBar`
                and gates mobile bottom-bar options when wide unless explicitly overridden */}
            <Collapsible
              open={
                (!state.isWideScreen() || state.bottomBarOverride() === true) &&
                state.showNavigationBar() &&
                !state.useFloatingNavigationBar()
              }
            >
              <DropdownPreference
                title={t("settings.navigationBarMode")}
                items={navModeItems()}
                value={state.navigationBarMode()}
                onChange={(e) => {
                  if (e.value) {
                    state.navigationBarMode.set(e.value as NavigationBarDisplayMode);
                  }
                }}
              />
            </Collapsible>

            <Collapsible
              open={
                (!state.isWideScreen() || state.bottomBarOverride() === true) &&
                state.showNavigationBar()
              }
            >
              <SwitchPreference
                title={t("settings.useFloatingNavigationBar")}
                checked={state.useFloatingNavigationBar()}
                onChange={(e) => state.useFloatingNavigationBar.set(e.checked)}
              />
            </Collapsible>

            <Collapsible
              open={
                (!state.isWideScreen() || state.bottomBarOverride() === true) &&
                state.showNavigationBar() &&
                state.useFloatingNavigationBar()
              }
            >
              <DropdownPreference
                title={t("settings.floatingNavBarStyle")}
                items={barStyleItems()}
                value={state.floatingNavBarStyle()}
                onChange={(e) => {
                  if (e.value === "glass" || e.value === "original") {
                    state.floatingNavBarStyle.set(e.value);
                  }
                }}
              />
            </Collapsible>

            <Collapsible
              open={
                (!state.isWideScreen() || state.bottomBarOverride() === true) &&
                state.showNavigationBar() &&
                state.useFloatingNavigationBar() &&
                state.floatingNavBarStyle() === "original"
              }
            >
              <DropdownPreference
                title={t("settings.floatingNavBarPosition")}
                items={floatingNavPosItems()}
                value={state.floatingNavBarPosition()}
                onChange={(e) => {
                  if (e.value === "center" || e.value === "start" || e.value === "end") {
                    state.floatingNavBarPosition.set(e.value);
                  }
                }}
              />
            </Collapsible>

            <SwitchPreference
              title={t("settings.showFloatingToolbar")}
              checked={state.showFloatingToolbar()}
              onChange={(e) => state.showFloatingToolbar.set(e.checked)}
            />
            <Collapsible open={state.showFloatingToolbar()}>
              <DropdownPreference
                title={t("settings.floatingToolbarPosition")}
                items={TOOLBAR_POS_ITEMS}
                value={state.floatingToolbarPosition()}
                onChange={(e) => {
                  if (e.value) {
                    state.floatingToolbarPosition.set(e.value as FloatingToolbarPosition);
                  }
                }}
              />
              <DropdownPreference
                title={t("settings.floatingToolbarOrientation")}
                items={toolbarOrientationItems()}
                value={state.floatingToolbarOrientation()}
                onChange={(e) => {
                  if (e.value === "Horizontal" || e.value === "Vertical") {
                    state.floatingToolbarOrientation.set(e.value);
                  }
                }}
              />
              <DropdownPreference
                title={t("settings.floatingToolbarStyle")}
                items={barStyleItems()}
                value={state.floatingToolbarStyle()}
                onChange={(e) => {
                  if (e.value === "glass" || e.value === "original") {
                    state.floatingToolbarStyle.set(e.value);
                  }
                }}
              />
            </Collapsible>

            <SwitchPreference
              title={t("settings.showFloatingActionButton")}
              checked={state.showFloatingActionButton()}
              onChange={(e) => state.showFloatingActionButton.set(e.checked)}
            />
            <Collapsible open={state.showFloatingActionButton()}>
              <DropdownPreference
                title={t("settings.fabPosition")}
                items={fabPosItems()}
                value={state.fabPosition()}
                onChange={(e) => {
                  if (e.value) {
                    state.fabPosition.set(e.value as FabPosition);
                  }
                }}
              />
              <DropdownPreference
                title={t("settings.fabStyle")}
                items={barStyleItems()}
                value={state.fabStyle()}
                onChange={(e) => {
                  if (e.value === "glass" || e.value === "original") {
                    state.fabStyle.set(e.value);
                  }
                }}
              />
            </Collapsible>
          </Card>

          {/* Other */}
          <SmallTitle text={t("common.other")} />
          <Card>
            <ArrowPreference
              title={t("settings.about")}
              summary={t("settings.aboutSummary")}
              onPress={() => state.pushSubpage("about")}
            />
          </Card>
        </View>
      </ScrollArea>

      {state.showTopAppBar() && state.topAppBarStyle() === "glass" ? (
        <View class="absolute top-0 left-0 right-0">
          <TopAppBar
            title={t("settings.title")}
            subtitle={appVersion}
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
