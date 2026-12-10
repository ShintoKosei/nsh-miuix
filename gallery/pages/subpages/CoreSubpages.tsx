import { computed, signal, View } from "nsh";
import {
  ArrowPreference,
  BottomSheet,
  Button,
  Card,
  ColorPicker,
  Dialog,
  DropdownPreference,
  IconButton,
  MiuixText,
  RangeSlider,
  ScrollArea,
  ScrollSync,
  Slider,
  SliderPreference,
  SmallTitle,
  SwitchPreference,
  TextField,
  TopAppBar,
  VerticalDivider,
  VerticalSlider,
} from "nsh-miuix";
import { t } from "../../i18n";
import type { GalleryState } from "../../state/AppState";

const DROPDOWN_4 = [
  { value: "opt1", title: "Option 1" },
  { value: "opt2", title: "Option 2" },
  { value: "opt3", title: "Option 3" },
  { value: "opt4", title: "Option 4" },
];

export function SubpageFrame(props: {
  state: GalleryState;
  title: string;
  primary?: boolean;
  covered?: () => boolean;
  transparent?: boolean;
  chromelessHeader?: boolean;
  actions?: any;
  bottom?: any;
  children: any;
}) {
  const { state } = props;
  const padClass = computed(() =>
    state.isNarrow()
      ? "px-[12px] pb-[24px] w-full flex-col gap-[12px]"
      : "px-[12px] pb-[28px] w-full flex-col gap-[12px]",
  );
  const isGlass = computed(() => state.topAppBarStyle() === "glass");
  const topInset = computed(() => {
    if (props.chromelessHeader) return 52;
    if (!state.showTopAppBar() || !isGlass()) return 0;
    const base = state.isWideScreen() ? 56 : 102;
    return props.bottom ? base + 148 : base;
  });
  const bottomInset = computed(() => {
    if (!props.primary) return 16;
    if (!state.showNavigationBar()) return 12;
    return state.useFloatingNavigationBar() ? 92 : 12;
  });

  const renderBackBtn = () =>
    props.primary ? undefined : (
      <IconButton
        icon={isGlass() ? "ChevronBackward" : "Back"}
        accessibilityLabel={props.covered?.() ? "Covered Back" : t("nav.back")}
        onPress={() => state.popSubpage()}
      />
    );

  return (
    <ScrollSync class="bg-transparent">
      {!props.chromelessHeader && state.showTopAppBar() && !isGlass() ? (
        <TopAppBar
          title={props.title}
          large={!state.isWideScreen()}
          glass={false}
          hideTitle={props.primary ? state.showTopCapsule() : false}
          navigation={renderBackBtn()}
          actions={props.actions}
          bottom={props.bottom}
        />
      ) : null}

      <ScrollArea topInset={topInset()} bottomInset={bottomInset()}>
        <View class={padClass()}>{props.children}</View>
      </ScrollArea>

      {props.chromelessHeader ? (
        <View class="absolute top-0 left-0 right-0">
          <TopAppBar
            title={props.title}
            large={false}
            glass={isGlass()}
            chromeless={true}
            hideTitle={true}
            navigation={renderBackBtn()}
            actions={props.actions}
          />
        </View>
      ) : state.showTopAppBar() && isGlass() ? (
        <View class="absolute top-0 left-0 right-0">
          <TopAppBar
            title={props.title}
            large={!state.isWideScreen()}
            glass={true}
            progressiveBlur={state.enableBlur()}
            hideTitle={props.primary ? state.showTopCapsule() : false}
            navigation={renderBackBtn()}
            actions={props.actions}
            bottom={props.bottom}
          />
        </View>
      ) : null}
    </ScrollSync>
  );
}

/**
 * 1:1 port of `PullToRefreshPage.kt` (alternating O/W rows `1..N`, shared dropdown state,
 * `+6` items per refresh, dynamic threshold summary with no invented valueText).
 *
 * Engine boundary (`nsh-core 0.8.1`): native `ScrollArea` pull-to-refresh does not stream
 * live drag `pullProgress` or accept a custom trigger `threshold`, so `Refresh Threshold`
 * updates UI state and the header reports `0%` / `100%` during refresh.
 */
export function PullToRefreshSubpage(props: { state: GalleryState }) {
  const { state } = props;
  const refreshing = signal(false);
  const threshold = signal(25);
  const count = signal(6);
  const sharedOption = signal("opt1");
  const settingsOpen = signal(false);

  const triggerRefresh = () => {
    if (refreshing()) return;
    refreshing.set(true);
    setTimeout(() => {
      count.update((n) => n + 6);
      refreshing.set(false);
    }, 100);
  };

  const isGlass = computed(() => state.topAppBarStyle() === "glass");
  const padClass = computed(() =>
    state.isNarrow()
      ? "px-[12px] pb-[24px] w-full flex-col gap-[12px]"
      : "px-[12px] pb-[28px] w-full flex-col gap-[12px]",
  );
  const topInset = computed(() => {
    if (!state.showTopAppBar() || !isGlass()) return 0;
    return state.isWideScreen() ? 56 : 102;
  });
  const bottomInset = computed(() => {
    if (!state.showNavigationBar()) return 12;
    return state.useFloatingNavigationBar() ? 92 : 12;
  });

  const renderBackBtn = () => (
    <IconButton
      icon={isGlass() ? "ChevronBackward" : "Back"}
      accessibilityLabel={t("nav.back")}
      onPress={() => state.popSubpage()}
    />
  );
  const renderRefreshBtn = () => (
    <IconButton
      icon="Refresh"
      accessibilityLabel="Refresh"
      onPress={triggerRefresh}
    />
  );

  return (
    <ScrollSync class="bg-transparent">
      {state.showTopAppBar() && !isGlass() ? (
        <TopAppBar
          title={t("home.pullToRefresh")}
          large={!state.isWideScreen()}
          glass={false}
          navigation={renderBackBtn()}
          actions={renderRefreshBtn()}
        />
      ) : null}

      <ScrollArea
        pullToRefresh
        refreshing={refreshing()}
        topInset={topInset()}
        bottomInset={bottomInset()}
        onRefresh={triggerRefresh}
      >
        <View class={padClass()}>
          <Card
            padded
            pressFeedback="sink"
            onPress={() => settingsOpen.set(true)}
          >
            <MiuixText textType="body1">
              {refreshing() ? "Pull Progress: 100%" : "Pull Progress: 0%"}
            </MiuixText>
            <MiuixText textType="body2" tone="muted">
              {`Threshold: ${Math.round(threshold())}%`}
            </MiuixText>
          </Card>

          <Card>
            {Array.from({ length: count() }).map((_, i) => (
              <DropdownPreference
                title={
                  i % 2 === 0
                    ? `OverlayDropdownPref ${i + 1}`
                    : `WindowDropdownPref ${i + 1}`
                }
                items={DROPDOWN_4}
                value={sharedOption()}
                onChange={(e) => {
                  if (e.value) sharedOption.set(e.value);
                }}
              />
            ))}
          </Card>
        </View>
      </ScrollArea>

      {state.showTopAppBar() && isGlass() ? (
        <View class="absolute top-0 left-0 right-0">
          <TopAppBar
            title={t("home.pullToRefresh")}
            large={!state.isWideScreen()}
            glass={true}
            progressiveBlur={state.enableBlur()}
            navigation={renderBackBtn()}
            actions={renderRefreshBtn()}
          />
        </View>
      ) : null}

      <BottomSheet
        open={settingsOpen()}
        title="PullToRefresh Settings"
        onOpenChange={(e) => settingsOpen.set(e.open)}
      >
        <Card>
          <SliderPreference
            title="Refresh Threshold"
            summary={
              Math.round(threshold()) === 0
                ? "Any pull triggers refresh."
                : `Pull ${Math.round(threshold())}% of the drag range to refresh.`
            }
            value={threshold()}
            min={0}
            max={100}
            steps={100}
            keyPoints={[0, 25, 50, 75, 100]}
            showKeyPoints
            onChange={(e) => threshold.set(e.value)}
          />
        </Card>
      </BottomSheet>
    </ScrollSync>
  );
}

/** 1:1 port of `DialogSection.kt`. */
export function DialogSubpage(props: { state: GalleryState }) {
  const { state } = props;
  const openKind = signal<string | null>(null);
  const retainedKind = signal<string>("overlay");
  const retainedWideKind = signal<string>("wide-o");
  const showKind = (k: string) => {
    if (k === "wide-o" || k === "wide-w") {
      retainedWideKind.set(k);
    } else {
      retainedKind.set(k);
    }
    openKind.set(k);
  };

  return (
    <SubpageFrame state={state} title={t("home.dialog")}>
      <Card>
        <ArrowPreference
          title="Dialog (O)"
          summary="Click to show an OverlayDialog"
          holdDown={openKind() === "overlay"}
          onPress={() => showKind("overlay")}
        />
        <ArrowPreference
          title="Dialog (W)"
          summary="Click to show a WindowDialog"
          holdDown={openKind() === "window"}
          onPress={() => showKind("window")}
        />
        <ArrowPreference
          title="Wide Dialog (O)"
          summary="Portrait shows a regular dialog; landscape shows a two-column dialog"
          holdDown={openKind() === "wide-o"}
          onPress={() => showKind("wide-o")}
        />
        <ArrowPreference
          title="Wide Dialog (W)"
          summary="Portrait shows a regular dialog; landscape shows a two-column dialog"
          holdDown={openKind() === "wide-w"}
          onPress={() => showKind("wide-w")}
        />
        <ArrowPreference
          title="Centered Dialog (O)"
          summary="Force the large-screen presentation with largeScreen = true"
          holdDown={openKind() === "centered"}
          onPress={() => showKind("centered")}
        />
      </Card>

      <Dialog
        open={openKind() === "overlay" || openKind() === "window" || openKind() === "centered"}
        centerInContent={retainedKind() === "overlay" || retainedKind() === "centered"}
        largeScreen={retainedKind() === "centered"}
        title={
          retainedKind() === "window"
            ? "Dialog (W)"
            : retainedKind() === "centered"
              ? "Centered Dialog"
              : "Dialog (O)"
        }
        summary={
          retainedKind() === "window"
            ? "A window-level dialog, no MiuixPopupHost required."
            : retainedKind() === "centered"
              ? "largeScreen = true forces the centered presentation on any window size."
              : "A dialog component inside MiuixPopupHost."
        }
        cancelText={t("common.cancel")}
        confirmText={t("common.confirm")}
        onCancel={() => openKind.set(null)}
        onConfirm={() => openKind.set(null)}
        onOpenChange={(e) => {
          if (!e.open) openKind.set(null);
        }}
      />

      <Dialog
        open={openKind() === "wide-o" || openKind() === "wide-w"}
        centerInContent={retainedWideKind() === "wide-o"}
        title={state.isLandscape() ? undefined : "Wide Dialog"}
        maxWidth={state.isLandscape() ? 560 : 420}
        onOpenChange={(e) => {
          if (!e.open) openKind.set(null);
        }}
      >
        {state.isLandscape() ? (
          <View class="w-full flex-row items-center gap-[16px]">
            <View class="flex-1 min-w-0 flex-col gap-[8px]">
              <MiuixText textType="title4" weight="medium">Wide Dialog</MiuixText>
              <MiuixText textType="body1" tone="secondary">
                Rotate to landscape to see the effect.
              </MiuixText>
            </View>
            <VerticalDivider />
            <View class="flex-1 min-w-0 flex-col gap-[8px]">
              <Button variant="primary" onPress={() => openKind.set(null)}>
                Allow Once
              </Button>
              <Button variant="default" onPress={() => openKind.set(null)}>
                Always Allow
              </Button>
              <Button variant="default" onPress={() => openKind.set(null)}>
                Deny
              </Button>
            </View>
          </View>
        ) : (
          <View class="w-full flex-col gap-[10px]">
            <MiuixText textType="body1" tone="secondary">
              Rotate to landscape to see the effect.
            </MiuixText>
            <Button variant="primary" onPress={() => openKind.set(null)}>
              Allow Once
            </Button>
            <Button variant="default" onPress={() => openKind.set(null)}>
              Always Allow
            </Button>
            <Button variant="default" onPress={() => openKind.set(null)}>
              Deny
            </Button>
          </View>
        )}
      </Dialog>
    </SubpageFrame>
  );
}

/**
 * 1:1 port of `BottomSheetSection.kt`.
 * Engine boundary (`nsh-core 0.8.1`): `BottomSheet` supports scrollable `ScrollArea` body
 * and `allowDismiss` backdrop/Escape gating; drag-handle gesture & nested scroll handoff
 * are not exposed by `nsh_core::scroll`.
 */
export function BottomSheetSubpage(props: { state: GalleryState }) {
  const { state } = props;
  const openKind = signal<"o" | "w" | null>(null);
  const retainedKind = signal<"o" | "w">("o");
  const showSheet = (k: "o" | "w") => {
    retainedKind.set(k);
    openKind.set(k);
  };
  const allowDismissO = signal(true);
  const allowDismissW = signal(true);
  const nestedScrollO = signal(true);
  const nestedScrollW = signal(true);
  const sheetText = signal("");
  const sheetDropdown = signal("1");
  const sheetSwitch = signal(true);

  const curAllowDismiss = computed(() =>
    retainedKind() === "w" ? allowDismissW() : allowDismissO(),
  );
  const curNestedScroll = computed(() =>
    retainedKind() === "w" ? nestedScrollW() : nestedScrollO(),
  );

  return (
    <SubpageFrame state={state} title={t("home.bottomSheet")}>
      <Card>
        <ArrowPreference
          title="BottomSheet (O)"
          summary="Click to show an OverlayBottomSheet"
          holdDown={openKind() === "o"}
          onPress={() => showSheet("o")}
        />
        <ArrowPreference
          title="BottomSheet (W)"
          summary="Click to show a WindowBottomSheet"
          holdDown={openKind() === "w"}
          onPress={() => showSheet("w")}
        />
      </Card>

      <BottomSheet
        open={openKind() !== null}
        centerInContent={retainedKind() === "o"}
        title={retainedKind() === "w" ? "BottomSheet (W)" : "BottomSheet (O)"}
        showConfirm
        closeOnBackdropPress={curAllowDismiss()}
        closeOnEscape={curAllowDismiss()}
        onConfirm={() => openKind.set(null)}
        onOpenChange={(e) => {
          if (!e.open) openKind.set(null);
        }}
      >
        <View class="w-full flex-col gap-[12px]">
          <Card>
            <SwitchPreference
              title="Allow Dismiss"
              summary="Drag or Back to dismiss"
              checked={curAllowDismiss()}
              onChange={(e) => {
                if (retainedKind() === "w") allowDismissW.set(e.checked);
                else allowDismissO.set(e.checked);
              }}
            />
            <SwitchPreference
              title="Enable NestedScroll"
              summary="Scroll content vs Drag sheet"
              checked={curNestedScroll()}
              onChange={(e) => {
                if (retainedKind() === "w") nestedScrollW.set(e.checked);
                else nestedScrollO.set(e.checked);
              }}
            />
          </Card>
          <TextField
            label="TextField"
            value={sheetText()}
            onChange={(e) => sheetText.set(e.value)}
          />
          <Card>
            <DropdownPreference
              title={retainedKind() === "w" ? "DropdownPref (W)" : "DropdownPref (O)"}
              windowMode={retainedKind() === "w"}
              items={[
                { value: "1", title: "Option 1" },
                { value: "2", title: "Option 2" },
              ]}
              value={sheetDropdown()}
              onChange={(e) => {
                if (e.value) sheetDropdown.set(e.value);
              }}
            />
            <SwitchPreference
              title="SwitchPref"
              checked={sheetSwitch()}
              onChange={(e) => sheetSwitch.set(e.checked)}
            />
          </Card>
        </View>
      </BottomSheet>
    </SubpageFrame>
  );
}

/** 1:1 port of `SnackbarSection.kt` (verbatim messages + `Action -> Alive -> Undo / Expired`). */
export function SnackbarSubpage(props: { state: GalleryState }) {
  const { state } = props;
  const actionLabel = signal("Action");

  return (
    <SubpageFrame state={state} title={t("home.snackbar")}>
      <Card>
        <View class="w-full p-[12px] flex-col gap-[12px]">
          <View class="w-full flex-row gap-[12px]">
            <Button class="flex-1 min-w-0" onPress={() => state.dismissOldestToast()}>
              Dismiss oldest
            </Button>
            <Button class="flex-1 min-w-0" onPress={() => state.dismissNewestToast()}>
              Dismiss newest
            </Button>
          </View>
          <View class="w-full flex-row gap-[12px]">
            <Button
              class="flex-1 min-w-0"
              onPress={() =>
                state.pushToast({
                  message: "This message stays for 4 seconds.",
                  durationMs: 4000,
                })
              }
            >
              Short (4s)
            </Button>
            <Button
              class="flex-1 min-w-0"
              onPress={() =>
                state.pushToast({
                  message: "This is a longer message that stays for 10 seconds.",
                  durationMs: 10000,
                })
              }
            >
              Long (10s)
            </Button>
          </View>
          <View class="w-full flex-row gap-[12px]">
            <Button
              class="flex-1 min-w-0"
              onPress={() =>
                state.pushToast({
                  message: "This message uses a custom 2-second duration.",
                  durationMs: 2000,
                })
              }
            >
              Custom (2s)
            </Button>
            <Button
              class="flex-1 min-w-0"
              variant="primary"
              onPress={() => {
                actionLabel.set("Action: Alive");
                state.pushToast({
                  message: "This message has an action button.",
                  actionLabel: "Undo",
                  durationMs: 4000,
                  onAction: () => actionLabel.set("Action: Undo"),
                  onDismiss: () => actionLabel.set("Action: Expired"),
                });
              }}
            >
              {actionLabel()}
            </Button>
          </View>
          <View class="w-full flex-row gap-[12px]">
            <Button
              class="flex-1 min-w-0"
              onPress={() =>
                state.pushToast({
                  message: "Tap the close button to dismiss this message.",
                  dismissible: true,
                  durationMs: 10000,
                })
              }
            >
              Dismissible
            </Button>
            <Button
              class="flex-1 min-w-0"
              onPress={() =>
                state.pushToast({
                  message: "This message stays until you dismiss it manually.",
                  dismissible: true,
                  durationMs: 0,
                })
              }
            >
              Indefinite
            </Button>
          </View>
          <Button
            onPress={() =>
              state.pushToast({
                message: "This message has both an action and a close button.",
                actionLabel: "Undo",
                dismissible: true,
                durationMs: 10000,
                onAction: () => {},
              })
            }
          >
            Action + Close
          </Button>
        </View>
      </Card>
    </SubpageFrame>
  );
}

/** 1:1 port of `SliderSection.kt` (`160px` vertical sliders + centered captions). */
export function SliderSubpage(props: { state: GalleryState }) {
  const { state } = props;
  const sNormal = signal(30);
  const sSteps = signal(3);
  const rNormal = signal<[number, number]>([20, 80]);
  const rSteps = signal<[number, number]>([2, 6]);
  const vNormal = signal(30);
  const vSteps = signal(5);
  const vPoints = signal(5);
  const vCustom = signal(50);

  return (
    <SubpageFrame state={state} title={t("home.slider")}>
      <SmallTitle text="Slider" />
      <Card padded>
        <View class="w-full flex-col gap-[14px]">
          <View class="w-full flex-col gap-[6px]">
            <MiuixText textType="body2" tone="muted">
              {`Value: ${Math.round(sNormal())}%`}
            </MiuixText>
            <Slider value={sNormal()} min={0} max={100} onChange={(e) => sNormal.set(e.value)} />
          </View>
          <View class="w-full flex-col gap-[6px]">
            <MiuixText textType="body2" tone="muted">
              {`Steps: ${Math.round(sSteps())}/8`}
            </MiuixText>
            <Slider
              value={sSteps()}
              min={0}
              max={8}
              steps={8}
              showKeyPoints
              onChange={(e) => sSteps.set(e.value)}
            />
          </View>
          <View class="w-full flex-col gap-[6px]">
            <MiuixText textType="body2" tone="muted">Disabled</MiuixText>
            <Slider value={70} min={0} max={100} steps={10} showKeyPoints disabled />
          </View>
        </View>
      </Card>

      <SmallTitle text="RangeSlider" />
      <Card padded>
        <View class="w-full flex-col gap-[14px]">
          <View class="w-full flex-col gap-[6px]">
            <MiuixText textType="body2" tone="muted">
              {`Range: ${Math.round(rNormal()[0])}% - ${Math.round(rNormal()[1])}%`}
            </MiuixText>
            <RangeSlider
              start={rNormal()[0]}
              end={rNormal()[1]}
              min={0}
              max={100}
              onChange={(e) => rNormal.set([e.start, e.end])}
            />
          </View>
          <View class="w-full flex-col gap-[6px]">
            <MiuixText textType="body2" tone="muted">
              {`Steps: ${Math.round(rSteps()[0])} - ${Math.round(rSteps()[1])}`}
            </MiuixText>
            <RangeSlider
              start={rSteps()[0]}
              end={rSteps()[1]}
              min={0}
              max={8}
              steps={8}
              showKeyPoints
              onChange={(e) => rSteps.set([e.start, e.end])}
            />
          </View>
          <View class="w-full flex-col gap-[6px]">
            <MiuixText textType="body2" tone="muted">Disabled</MiuixText>
            <RangeSlider start={30} end={70} min={0} max={100} disabled />
          </View>
        </View>
      </Card>

      <SmallTitle text="VerticalSlider" />
      <Card padded>
        <View class="w-full flex-row items-end justify-between gap-[6px]">
          <View class="flex-1 min-w-0 items-center gap-[8px]">
            <VerticalSlider
              value={vNormal()}
              min={0}
              max={100}
              height={160}
              onChange={(e) => vNormal.set(e.value)}
            />
            <MiuixText class="text-center" textType="footnote2" tone="muted">
              {`Normal\n${Math.round(vNormal())}%`}
            </MiuixText>
          </View>
          <View class="flex-1 min-w-0 items-center gap-[8px]">
            <VerticalSlider
              value={vSteps()}
              min={0}
              max={6}
              steps={6}
              height={160}
              onChange={(e) => vSteps.set(e.value)}
            />
            <MiuixText class="text-center" textType="footnote2" tone="muted">
              {`Steps\n${Math.round(vSteps())}/6`}
            </MiuixText>
          </View>
          <View class="flex-1 min-w-0 items-center gap-[8px]">
            <VerticalSlider
              value={vPoints()}
              min={0}
              max={6}
              steps={6}
              showKeyPoints
              height={160}
              onChange={(e) => vPoints.set(e.value)}
            />
            <MiuixText class="text-center" textType="footnote2" tone="muted">
              {`Points\n${Math.round(vPoints())}/6`}
            </MiuixText>
          </View>
          <View class="flex-1 min-w-0 items-center gap-[8px]">
            <VerticalSlider
              value={vCustom()}
              min={0}
              max={100}
              keyPoints={[0, 25, 50, 75, 100]}
              showKeyPoints
              height={160}
              onChange={(e) => vCustom.set(e.value)}
            />
            <MiuixText class="text-center" textType="footnote2" tone="muted">
              {`Custom\n${Math.round(vCustom())}%`}
            </MiuixText>
          </View>
          <View class="flex-1 min-w-0 items-center gap-[8px]">
            <VerticalSlider value={70} min={0} max={100} height={160} disabled />
            <MiuixText class="text-center" textType="footnote2" tone="muted">
              {"Disabled\n70%"}
            </MiuixText>
          </View>
        </View>
      </Card>
    </SubpageFrame>
  );
}

/**
 * 1:1 port of `ColorPickerSection.kt`: 4 cards (`HSV`, `OKHSV`, `OKLAB`, `OKLCH`),
 * all starting at primary `#3482ff`, `RGBA:` float alpha line + 4 capsule sliders + `HEX: #`
 * ARGB field, zero top preview bar, zero invented color swatches.
 */
export function ColorPickerSubpage(props: { state: GalleryState }) {
  const { state } = props;
  const init = state.activePrimary();
  const hsvColor = signal(init);
  const okhsvColor = signal(init);
  const oklabColor = signal(init);
  const oklchColor = signal(init);

  return (
    <SubpageFrame state={state} title={t("home.colorPicker")}>
      <SmallTitle text="ColorPicker (HSV)" />
      <Card padded>
        <ColorPicker
          colorSpace="hsv"
          value={hsvColor()}
          showRgba
          showHex
          showPreview={false}
          onChange={(e) => hsvColor.set(e.value)}
        />
      </Card>

      <SmallTitle text="ColorPicker (OKHSV)" />
      <Card padded>
        <ColorPicker
          colorSpace="okhsv"
          value={okhsvColor()}
          showRgba
          showHex
          showPreview={false}
          onChange={(e) => okhsvColor.set(e.value)}
        />
      </Card>

      <SmallTitle text="ColorPicker (OKLAB)" />
      <Card padded>
        <ColorPicker
          colorSpace="oklab"
          value={oklabColor()}
          showRgba
          showHex
          showPreview={false}
          onChange={(e) => oklabColor.set(e.value)}
        />
      </Card>

      <SmallTitle text="ColorPicker (OKLCH)" />
      <Card padded>
        <ColorPicker
          colorSpace="oklch"
          value={oklchColor()}
          showRgba
          showHex
          showPreview={false}
          onChange={(e) => oklchColor.set(e.value)}
        />
      </Card>
    </SubpageFrame>
  );
}
