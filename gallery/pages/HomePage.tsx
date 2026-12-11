import { computed, signal, View } from "nsh";
import {
  ArrowPreference,
  Badge,
  BasicComponent,
  BreadcrumbBar,
  Button,
  Card,
  Checkbox,
  ColorPalette,
  Dialog,
  DropdownMenu,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubTrigger,
  Icon,
  IconButton,
  MiuixText,
  NumberPicker,
  ProgressIndicator,
  RichTooltip,
  ScrollArea,
  ScrollSync,
  SearchBar,
  SmallTitle,
  Switch,
  Tab,
  TabDeck,
  TabPane,
  TabRow,
  TextField,
  Tooltip,
  TopAppBar,
} from "nsh-miuix";
import { t } from "../i18n";
import type { GalleryState } from "../state/AppState";

const BREADCRUMB_ITEMS = [
  { path: "/storage/emulated/0", label: "Internal storage" },
  { path: "/storage/emulated/0/DataBackup", label: "DataBackup" },
  { path: "/storage/emulated/0/DataBackup/apps", label: "apps" },
  { path: "/storage/emulated/0/DataBackup/apps/com.tencent.mobileqq", label: "com.tencent.mobileqq" },
  { path: "/storage/emulated/0/DataBackup/apps/com.tencent.mobileqq/user_0", label: "user_0" },
];

export function HomePage(props: { state: GalleryState }) {
  const { state } = props;

  // TopAppBar right menu states (exact `MainPage.kt` Options + More menus)
  const sortMode = signal(0);
  const collapseOnSelection = signal(true);
  const viewMode = signal(0);
  const filterMode = signal(0);
  const moreSelection = signal(0);
  const multi1 = signal(false);
  const multi2 = signal(true);
  const multi3 = signal(true);

  // Inline section states
  const searchText = signal("");
  const searchExpanded = signal(false);
  const sw1 = signal(false);
  const sw2 = signal(true);
  const cb1 = signal(false);
  const cb2 = signal(true);
  const triState = signal<"off" | "indeterminate" | "on">("indeterminate");
  const cancelClicks = signal(0);
  const submitClicks = signal(0);
  const stdTab = signal("tab1");
  const contourTab = signal("c1");
  const crumbIdx = signal(4);
  const plainField = signal("");
  const titledField = signal("");
  const maxLenField = signal("");
  const placeholderField = signal("");
  const longPressDialogOpen = signal(false);
  const hourVal = signal(16);
  const minuteVal = signal(30);
  const paletteColor = signal("#3482ff");

  const suggestions = computed(() => {
    const q = searchText().trim().toLowerCase();
    const all = ["Suggestion 0", "Suggestion 1", "Suggestion 2", "Suggestion 3"];
    return q.length === 0 ? all : all.filter((s) => s.toLowerCase().includes(q));
  });

  // Exact `MainPage.kt:214` / `GroupedCardItems.kt:36`: fluid `fillMaxWidth()` with `12.dp` horizontal padding.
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

  const renderTopBarActions = () => (
    <View class="flex-row items-center gap-[8px]">
      <DropdownMenu
        align="end"
        anchorIcon="Tune"
        trigger={
          <IconButton
            icon="Tune"
            accessibilityLabel="Options"
            tooltip={<Tooltip>Options</Tooltip>}
          />
        }
      >
        <DropdownMenuItem
          checked={sortMode() === 0}
          closeOnSelect={collapseOnSelection()}
          onSelect={() => sortMode.set(0)}
        >
          Sort by capture date
        </DropdownMenuItem>
        <DropdownMenuItem
          checked={sortMode() === 1}
          closeOnSelect={collapseOnSelection()}
          onSelect={() => sortMode.set(1)}
        >
          Sort by date added
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem
          checked={collapseOnSelection()}
          closeOnSelect={collapseOnSelection()}
          onSelect={() => collapseOnSelection.update((v) => !v)}
        >
          Collapse On Selection
        </DropdownMenuItem>
        <DropdownMenuSub
          trigger={<DropdownMenuSubTrigger>View mode</DropdownMenuSubTrigger>}
        >
          <DropdownMenuItem
            checked={viewMode() === 0}
            closeOnSelect={collapseOnSelection()}
            onSelect={() => viewMode.set(0)}
          >
            Group by date
          </DropdownMenuItem>
          <DropdownMenuItem
            checked={viewMode() === 1}
            closeOnSelect={collapseOnSelection()}
            onSelect={() => viewMode.set(1)}
          >
            Compact
          </DropdownMenuItem>
        </DropdownMenuSub>
        <DropdownMenuSub
          trigger={<DropdownMenuSubTrigger>Filter</DropdownMenuSubTrigger>}
        >
          <DropdownMenuItem
            checked={filterMode() === 0}
            closeOnSelect={collapseOnSelection()}
            onSelect={() => filterMode.set(0)}
          >
            All items
          </DropdownMenuItem>
          <DropdownMenuItem
            checked={filterMode() === 1}
            closeOnSelect={collapseOnSelection()}
            onSelect={() => filterMode.set(1)}
          >
            Camera album
          </DropdownMenuItem>
        </DropdownMenuSub>
      </DropdownMenu>

      <DropdownMenu
        align="end"
        anchorIcon="More"
        trigger={
          <IconButton
            icon="More"
            accessibilityLabel="More"
            tooltip={<Tooltip>More</Tooltip>}
          />
        }
      >
        <DropdownMenuItem
          checked={moreSelection() === 0}
          closeOnSelect={false}
          onSelect={() => moreSelection.set(0)}
        >
          Selection 1
        </DropdownMenuItem>
        <DropdownMenuItem
          checked={moreSelection() === 1}
          closeOnSelect={false}
          onSelect={() => moreSelection.set(1)}
        >
          Selection 2
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem
          checked={multi1()}
          closeOnSelect={false}
          onSelect={() => multi1.update((v) => !v)}
        >
          Multi selection 1
        </DropdownMenuItem>
        <DropdownMenuItem
          checked={multi2()}
          closeOnSelect={false}
          onSelect={() => multi2.update((v) => !v)}
        >
          Multi selection 2
        </DropdownMenuItem>
        <DropdownMenuItem
          checked={multi3()}
          closeOnSelect={false}
          onSelect={() => multi3.update((v) => !v)}
        >
          Multi selection 3
        </DropdownMenuItem>
      </DropdownMenu>
    </View>
  );

  return (
    <ScrollSync>
      {state.showTopAppBar() && state.topAppBarStyle() === "original" ? (
        <TopAppBar
          title={t("home.title")}
          large={!state.isWideScreen()}
          hideTitle={state.showTopCapsule()}
          glass={false}
          actions={renderTopBarActions()}
        />
      ) : null}

      <ScrollArea topInset={topInset()} bottomInset={bottomInset()} emitScroll={false}>
        <View class={padClass()}>
          {/* 1. SearchBar (`SearchBarSection.kt:64-74`: bare suggestion Column, no invented Card) */}
          <SmallTitle text={t("home.searchBar")} />
          <SearchBar
            value={searchText()}
            expanded={searchExpanded()}
            placeholder={t("common.search")}
            cancelText={t("common.cancel")}
            onChange={(e) => searchText.set(e.value)}
            onExpandedChange={(e) => searchExpanded.set(e.expanded)}
          >
            <View class="w-full flex-col">
              {suggestions().map((item) => (
                <BasicComponent
                  title={item}
                  onPress={() => {
                    searchText.set(item);
                    searchExpanded.set(false);
                  }}
                />
              ))}
            </View>
          </SearchBar>

          {/* 2. Basic Component (`BasicComponentSection.kt:26-48`: no invented toast) */}
          <SmallTitle text={t("home.basicComponent")} />
          <Card>
            <BasicComponent
              title="Title"
              summary="Summary"
              startAction={<MiuixText textType="body2">Start</MiuixText>}
              endAction={
                <View class="flex-row items-center gap-[8px]">
                  <MiuixText textType="body2" tone="muted">End1</MiuixText>
                  <MiuixText textType="body2" tone="muted">End2</MiuixText>
                </View>
              }
            />
            <BasicComponent
              title="Title"
              summary="Summary"
              disabled
              startAction={<MiuixText textType="body2" tone="muted">Start</MiuixText>}
              endAction={
                <View class="flex-row items-center gap-[8px]">
                  <MiuixText textType="body2" tone="muted">End1</MiuixText>
                  <MiuixText textType="body2" tone="muted">End2</MiuixText>
                </View>
              }
            />
          </Card>

          {/* 3. Switch */}
          <SmallTitle text={t("home.switch")} />
          <Card padded>
            <View class="w-full flex-row items-center justify-between">
              <Switch
                checked={sw1()}
                accessibilityLabel="Switch 1"
                onChange={(e) => sw1.set(e.checked)}
              />
              <Switch
                checked={sw2()}
                accessibilityLabel="Switch 2"
                onChange={(e) => sw2.set(e.checked)}
              />
              <Switch checked={false} disabled accessibilityLabel="Disabled Off Switch" />
              <Switch checked={true} disabled accessibilityLabel="Disabled On Switch" />
            </View>
          </Card>

          {/* 4. Checkbox */}
          <SmallTitle text={t("home.checkbox")} />
          <Card padded>
            <View class="w-full flex-row items-center justify-between">
              <Checkbox
                checked={cb1()}
                accessibilityLabel="Checkbox Off"
                onChange={(e) => cb1.set(e.checked)}
              />
              <Checkbox
                checked={cb2()}
                accessibilityLabel="Checkbox On"
                onChange={(e) => cb2.set(e.checked)}
              />
              <Checkbox
                checked={triState() === "on"}
                indeterminate={triState() === "indeterminate"}
                accessibilityLabel="Tri-state Checkbox"
                onChange={() => {
                  const cur = triState();
                  triState.set(
                    cur === "off" ? "indeterminate" : cur === "indeterminate" ? "on" : "off",
                  );
                }}
              />
              <Checkbox checked={false} disabled accessibilityLabel="Disabled Off Checkbox" />
              <Checkbox checked={true} disabled accessibilityLabel="Disabled On Checkbox" />
              <Checkbox
                checked={false}
                indeterminate
                disabled
                accessibilityLabel="Disabled Indeterminate Checkbox"
              />
            </View>
          </Card>

          {/* 5. Button (2x2 Grid) */}
          <SmallTitle text={t("home.button")} />
          <View class="w-full flex-col gap-[12px]">
            <View class="w-full flex-row gap-[12px]">
              <Button
                class="flex-1 min-w-0"
                variant="default"
                onPress={() => cancelClicks.update((n) => n + 1)}
              >
                {cancelClicks() === 0 ? t("common.cancel") : `Click: ${cancelClicks()}`}
              </Button>
              <Button
                class="flex-1 min-w-0"
                variant="primary"
                onPress={() => submitClicks.update((n) => n + 1)}
              >
                {submitClicks() === 0 ? t("common.submit") : `Click: ${submitClicks()}`}
              </Button>
            </View>
            <View class="w-full flex-row gap-[12px]">
              <Button class="flex-1 min-w-0" variant="default" disabled>
                Disabled
              </Button>
              <Button class="flex-1 min-w-0" variant="primary" disabled>
                Disabled
              </Button>
            </View>
          </View>

          {/* 6. TabRow */}
          <SmallTitle text={t("home.tabRow")} />
          <TabRow
            contour={false}
            value={stdTab()}
            onChange={(e) => stdTab.set(e.value)}
          >
            <Tab value="tab1">Tab 1</Tab>
            <Tab value="tab2">Tab 2</Tab>
            <Tab value="tab3">Tab 3</Tab>
          </TabRow>
          <Card padded>
            <View class="w-full flex-col gap-[12px]">
              <TabRow
                contour={true}
                value={contourTab()}
                onChange={(e) => contourTab.set(e.value)}
              >
                <Tab value="c1">Tab 1</Tab>
                <Tab value="c2">Tab 2</Tab>
                <Tab value="c3">Tab 3</Tab>
                <Tab value="c4">Tab 4</Tab>
                <Tab value="c5">Tab 5</Tab>
                <Tab value="c6">Tab 6</Tab>
              </TabRow>
              <View class="w-full h-[24px] overflow-hidden">
                <TabDeck
                  active={contourTab()}
                  snap={false}
                  onChange={(e) => contourTab.set(e.value)}
                >
                  {(["c1", "c2", "c3", "c4", "c5", "c6"] as const).map((cid, idx) => (
                    <TabPane value={cid}>
                      <View class="w-full h-full items-start justify-center">
                        <MiuixText textType="body1">
                          {`Content of Tab ${idx + 1}`}
                        </MiuixText>
                      </View>
                    </TabPane>
                  ))}
                </TabDeck>
              </View>
            </View>
          </Card>

          {/* 7. BreadcrumbBar (Exact `MainPage.kt`: interactive + disabled capsule, NO Card wrapper) */}
          <SmallTitle text={t("home.breadcrumbBar")} />
          <View class="w-full flex-col gap-[8px]">
            <BreadcrumbBar
              variant="capsule"
              items={BREADCRUMB_ITEMS}
              highlightIndex={crumbIdx()}
              onSelect={(e) => crumbIdx.set(e.index)}
            />
            <BreadcrumbBar
              variant="capsule"
              items={BREADCRUMB_ITEMS}
              highlightIndex={4}
              disabled
            />
          </View>

          {/* 8. TextField (Exact `MainPage.kt`: no invented placeholder on TextField #1) */}
          <SmallTitle text={t("home.textField")} />
          <View class="w-full flex-col gap-[12px]">
            <TextField
              value={plainField()}
              accessibilityLabel="Basic TextField"
              onChange={(e) => plainField.set(e.value)}
            />
            <TextField
              label="With title"
              value={titledField()}
              onChange={(e) => titledField.set(e.value)}
            />
            <TextField
              label="State-based (max 20)"
              maxLength={20}
              value={maxLenField()}
              onChange={(e) => maxLenField.set(e.value)}
            />
            <TextField
              label="Placeholder & SingleLine"
              useLabelAsPlaceholder
              value={placeholderField()}
              onChange={(e) => placeholderField.set(e.value)}
            />
          </View>

          {/* 9. ProgressIndicator (`ProgressIndicatorSection.kt`: native 0 <-> 100 reverse loop FIRST, then 0..100 + indeterminate) */}
          <SmallTitle text={t("home.progressIndicator")} />
          <View class="w-full flex-col gap-[12px]">
            <ProgressIndicator looping />
            <ProgressIndicator value={0} />
            <ProgressIndicator value={25} />
            <ProgressIndicator value={50} />
            <ProgressIndicator value={75} />
            <ProgressIndicator value={100} />
            <ProgressIndicator indeterminate />
            <View class="w-full pt-[4px] flex-row flex-wrap items-center justify-between gap-[12px]">
              <ProgressIndicator variant="circular" looping />
              <ProgressIndicator variant="circular" value={0} />
              <ProgressIndicator variant="circular" value={25} />
              <ProgressIndicator variant="circular" value={50} />
              <ProgressIndicator variant="circular" value={75} />
              <ProgressIndicator variant="circular" value={100} />
              <ProgressIndicator variant="circular" indeterminate />
              <ProgressIndicator variant="infinite" />
            </View>
          </View>

          {/* 10. Card (Primary + Sink/Tilt 2-col + Long press dialog, exact `MainPage.kt`) */}
          <SmallTitle text={t("home.card")} />
          <View class="w-full flex-col gap-[12px]">
            <Card
              variant="primary"
              padded
              showIndication
              onPress={() => {}}
            >
              <MiuixText textType="title4" weight="semibold" class="text-white">Card</MiuixText>
              <MiuixText textType="main" class="text-white">ShowIndication: true</MiuixText>
            </Card>
            <View class="w-full flex-row gap-[12px]">
              <Card
                class="flex-1 min-w-0"
                padded
                showIndication={false}
                pressFeedback="sink"
                onPress={() => {}}
              >
                <MiuixText textType="title4" weight="medium">Card</MiuixText>
                <MiuixText textType="body2" tone="muted">PressFeedback{"\n"}Type: Sink</MiuixText>
              </Card>
              <Card
                class="flex-1 min-w-0"
                padded
                showIndication={false}
                pressFeedback="tilt"
                onLongPress={() => {}}
              >
                <MiuixText textType="title4" weight="medium">Card</MiuixText>
                <MiuixText textType="body2" tone="muted">PressFeedback{"\n"}Type: Tilt</MiuixText>
              </Card>
            </View>
            <Card
              padded
              pressFeedback="sink"
              showIndication
              holdDown={longPressDialogOpen()}
              onLongPress={() => longPressDialogOpen.set(true)}
            >
              <MiuixText textType="title4" weight="medium">Card</MiuixText>
              <MiuixText textType="body2" tone="muted">Long press to show dialog</MiuixText>
            </Card>
          </View>

          {/* 11. Tooltip (Exact `MainPage.kt`: Plain + Rich triggers, zero invented captions) */}
          <SmallTitle text={t("home.tooltip")} />
          <Card padded>
            <View class="w-full flex-row items-center justify-around">
              <Tooltip
                trigger={
                  <IconButton
                    icon="Edit"
                    accessibilityLabel="Plain Tooltip Trigger"
                    onPress={() => {}}
                  />
                }
              >
                Edit
              </Tooltip>
              <RichTooltip
                title="Rich tooltip"
                text="Rich tooltips show a title, supporting text, and an optional action. Move onto the tooltip to use the action, or tap outside to dismiss."
                actionLabel="Got it"
                onAction={() => {}}
                trigger={
                  <IconButton
                    icon="Info"
                    accessibilityLabel="Rich Tooltip Trigger"
                  />
                }
              />
            </View>
          </Card>

          {/* 12. Badge (4 states — tight 28×28 `BadgedBox` anchor alignment matching `Badge.kt` & `BadgeSection.kt`) */}
          <SmallTitle text={t("home.badge")} />
          <Card class="px-[16px] py-[12px]">
            <View class="w-full flex-row items-center justify-around">
              <View
                testID="home-badge-anchor-dot"
                class="relative w-[28px] h-[28px] items-center justify-center"
              >
                <Icon name="Messages" pixelSize={28} />
                <View testID="home-badge-dot" class="absolute top-[0px] right-[0px]">
                  <Badge variant="destructive" dot />
                </View>
              </View>
              <View
                testID="home-badge-anchor-8"
                class="relative w-[28px] h-[28px] items-center justify-center"
              >
                <Icon name="Email" pixelSize={28} />
                <View testID="home-badge-8" class="absolute top-[-4px] left-[15px]">
                  <Badge variant="destructive" text="8" />
                </View>
              </View>
              <View
                testID="home-badge-anchor-99"
                class="relative w-[28px] h-[28px] items-center justify-center"
              >
                <Icon name="Settings" pixelSize={28} />
                <View testID="home-badge-99" class="absolute top-[-4px] left-[15px]">
                  <Badge variant="destructive" text="99+" />
                </View>
              </View>
              <View
                testID="home-badge-anchor-5"
                class="relative w-[28px] h-[28px] items-center justify-center"
              >
                <Icon name="Favorites" pixelSize={28} />
                <View testID="home-badge-5" class="absolute top-[-4px] left-[15px]">
                  <Badge variant="destructive" text="5" />
                </View>
              </View>
            </View>
          </Card>

          {/* 13. NumberPicker (16 : 30 dual time wheel filling card width) */}
          <SmallTitle text={t("home.numberPicker")} />
          <Card padded>
            <View class="w-full flex-row items-center justify-center gap-[12px]">
              <NumberPicker
                class="flex-1 min-w-0"
                value={hourVal()}
                min={0}
                max={23}
                wrapAround
                padZero
                accessibilityLabel="Hour"
                onChange={(e) => hourVal.set(e.value)}
              />
              <MiuixText textType="title2" weight="bold">:</MiuixText>
              <NumberPicker
                class="flex-1 min-w-0"
                value={minuteVal()}
                min={0}
                max={59}
                wrapAround
                padZero
                accessibilityLabel="Minute"
                onChange={(e) => minuteVal.set(e.value)}
              />
            </View>
          </Card>

          {/* 14. ColorPalette (Exact `ColorPalette.kt`: gray column on RIGHT) */}
          <SmallTitle text={t("home.colorPalette")} />
          <Card padded>
            <ColorPalette
              value={paletteColor()}
              showRgba
              showAlpha
              showHex
              onChange={(e) => paletteColor.set(e.value)}
            />
          </Card>

          {/* 15. Lower Subpage Entry Groups (exact `MainPage.kt`) */}
          <View class="pt-[8px]">
            <Card>
              <ArrowPreference
                title={t("home.pullToRefresh")}
                onPress={() => state.pushSubpage("pull-to-refresh")}
              />
              <ArrowPreference
                title={t("home.dialog")}
                onPress={() => state.pushSubpage("dialog")}
              />
              <ArrowPreference
                title={t("home.bottomSheet")}
                onPress={() => state.pushSubpage("bottom-sheet")}
              />
              <ArrowPreference
                title={t("home.snackbar")}
                onPress={() => state.pushSubpage("snackbar")}
              />
              <ArrowPreference
                title={t("home.slider")}
                onPress={() => state.pushSubpage("slider")}
              />
              <ArrowPreference
                title={t("home.colorPicker")}
                onPress={() => state.pushSubpage("color-picker")}
              />
            </Card>
          </View>

          <SmallTitle text="miuix-preference" />
          <Card>
            <ArrowPreference
              title={t("home.preferences")}
              onPress={() => state.pushSubpage("preferences")}
            />
          </Card>

          <SmallTitle text="miuix-blur" />
          <Card>
            <ArrowPreference
              title={t("home.textureBlur")}
              onPress={() => state.pushSubpage("texture-blur")}
            />
            <ArrowPreference
              title={t("home.foregroundBlur")}
              onPress={() => state.pushSubpage("foreground-blur")}
            />
            <ArrowPreference
              title={t("home.progressiveBlur")}
              onPress={() => state.pushSubpage("progressive-blur")}
            />
          </Card>

          <SmallTitle text="miuix-glass" />
          <Card>
            <ArrowPreference
              title={t("home.glassComponent")}
              onPress={() => state.pushSubpage("glass")}
            />
          </Card>

          {/* Exact `MainPage.kt` / `OtherPageSection.kt`: 4 official diagnostic test subpages */}
          <SmallTitle text={t("common.other")} />
          <Card>
            <ArrowPreference
              title={t("home.navigationTest")}
              summary={t("home.navigationTestSummary")}
              onPress={() => {
                state.navTestDepth.set(1);
                state.pushSubpage("nav-test");
              }}
            />
            <ArrowPreference
              title={t("home.multiScaffoldTest")}
              summary={t("home.multiScaffoldTestSummary")}
              onPress={() => state.pushSubpage("multi-scaffold-test")}
            />
            <ArrowPreference
              title={t("home.nestedNavTest")}
              summary={t("home.nestedNavTestSummary")}
              onPress={() => state.pushSubpage("nested-nav-test")}
            />
            <ArrowPreference
              title={t("home.overscrollLoadMore")}
              summary={t("home.overscrollLoadMoreSummary")}
              onPress={() => state.pushSubpage("overscroll-load-more")}
            />
          </Card>
        </View>
      </ScrollArea>

      {state.showTopAppBar() && state.topAppBarStyle() === "glass" ? (
        <View class="absolute top-0 left-0 right-0">
          <TopAppBar
            title={t("home.title")}
            large={!state.isWideScreen()}
            hideTitle={state.showTopCapsule()}
            glass={true}
            progressiveBlur={state.enableBlur()}
            actions={renderTopBarActions()}
          />
        </View>
      ) : null}

      <Dialog
        open={longPressDialogOpen()}
        centerInContent
        title={t("home.longPressTitle")}
        summary={t("home.longPressSummary")}
        cancelText={t("common.cancel")}
        confirmText={t("common.confirm")}
        onCancel={() => longPressDialogOpen.set(false)}
        onConfirm={() => longPressDialogOpen.set(false)}
        onOpenChange={(e) => longPressDialogOpen.set(e.open)}
      />
    </ScrollSync>
  );
}
