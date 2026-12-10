import { Clipboard, computed, effect, List, signal, View } from "nsh";
import {
  BlurSurface,
  Button,
  Card,
  Collapsible,
  Dialog,
  GlassSearchOverlay,
  Icon,
  IconButton,
  Icons,
  MiuixText,
  MorphTrigger,
  ScrollArea,
  ScrollSync,
  SearchBar,
  Slider,
  SmallTitle,
  TopAppBar,
} from "nsh-miuix";
import { t } from "../i18n";
import type { GalleryState } from "../state/AppState";

const ALL_SYMBOLS = Icons.names();

const WEIGHT_PRESETS = [
  { label: "Light", wght: 250 },
  { label: "Normal", wght: 305 },
  { label: "Regular", wght: 330 },
  { label: "Medium", wght: 430 },
  { label: "Demibold", wght: 500 },
] as const;

type IconListRow =
  | { kind: "header"; key: string; letter: string }
  | {
      kind: "row";
      key: string;
      cells: Array<string | null>;
      isFirst: boolean;
      isLast: boolean;
    };

function rankFilterIcons(query: string): string[] {
  const q = query.trim().toLowerCase();
  if (!q) return ALL_SYMBOLS;
  const exact: string[] = [];
  const prefix: string[] = [];
  const wordBoundary: string[] = [];
  const substr: string[] = [];

  for (const name of ALL_SYMBOLS) {
    const lower = name.toLowerCase();
    if (lower === q) {
      exact.push(name);
    } else if (lower.startsWith(q)) {
      prefix.push(name);
    } else {
      let matchedWord = false;
      for (let i = 1; i < name.length; i++) {
        const ch = name[i];
        if (ch >= "A" && ch <= "Z" && lower.slice(i).startsWith(q)) {
          matchedWord = true;
          break;
        }
      }
      if (matchedWord) {
        wordBoundary.push(name);
      } else if (lower.includes(q)) {
        substr.push(name);
      }
    }
  }
  return [...exact, ...prefix, ...wordBoundary, ...substr];
}

function buildVirtualizedRows(list: string[], cols: number): IconListRow[] {
  const map = new Map<string, string[]>();
  for (const name of list) {
    const ch = (name[0] ?? "#").toUpperCase();
    const bucket = map.get(ch);
    if (bucket) bucket.push(name);
    else map.set(ch, [name]);
  }
  const letters = Array.from(map.entries()).sort((a, b) => a[0].localeCompare(b[0]));
  const out: IconListRow[] = [];
  for (const [letter, items] of letters) {
    out.push({ kind: "header", key: `hdr-${letter}`, letter });
    const rowCount = Math.ceil(items.length / cols);
    for (let r = 0; r < rowCount; r++) {
      const slice = items.slice(r * cols, (r + 1) * cols);
      const cells: Array<string | null> = Array.from({ length: cols }, (_, c) => slice[c] ?? null);
      out.push({
        kind: "row",
        key: `row-${letter}-${cols}-${r}`,
        cells,
        isFirst: r === 0,
        isLast: r === rowCount - 1,
      });
    }
  }
  return out;
}

/**
 * 1:1 port of `example/shared/src/commonMain/kotlin/IconPage.kt`.
 *
 * Engine boundary note: inline grid search filters `flatRows` live (instead of
 * Compose's `GlassSearchOverlay` + `SearchPager` programmatic scroll-to-index).
 */
export function IconPage(props: { state: GalleryState }) {
  const { state } = props;
  const searchOpen = signal(false);
  const query = signal("");
  const symbolWeight = signal(330);
  // Quantized grid weight during fast slider drag (15-unit buckets -> 15x fewer D2D path rebuilds),
  // snapping to exact `symbolWeight` on release (`onChangeEnd`).
  const gridWeight = signal(330);
  const selectedIcon = signal<string | null>(null);
  const retainedIcon = signal<string | null>(null);
  const detailWeight = signal(330);

  // Only populate `<List>` rows once `IconPage` is actually active & mounted in `TabPane`
  // so `nsh-core` `pace.waiting` NEVER queues and drops unmounted rows (`A` / top of `B` blank bug!).
  const listMounted = signal(state.activeTab() === "icon");
  effect(() => {
    if (state.activeTab() === "icon") {
      listMounted.set(true);
      return;
    }
    const timer = setTimeout(() => {
      if (state.activeTab() !== "icon") {
        listMounted.set(false);
      }
    }, 420);
    return () => clearTimeout(timer);
  });

  const filtered = computed(() => rankFilterIcons(query()));
  // In Glass mode, keep main 580-icon list untouched so scroll position is 100% preserved
  // when opening/closing the viewport-top floating GlassSearchOverlay.
  const mainRows = computed(() =>
    listMounted()
      ? buildVirtualizedRows(
          state.topAppBarStyle() === "original" ? filtered() : ALL_SYMBOLS,
          state.iconColumns(),
        )
      : [],
  );
  const searchRows = computed(() =>
    searchOpen() ? buildVirtualizedRows(filtered(), state.iconColumns()) : [],
  );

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

  const cardSurfaceBg = computed(() =>
    state.resolvedDark() ? "#242424" : "#ffffff",
  );

  const renderSearchAction = () => (
    <IconButton
      icon="Search"
      accessibilityLabel="Search icons"
      onPress={() => searchOpen.set(true)}
    />
  );

  const openDetail = (name: string) => {
    detailWeight.set(symbolWeight());
    retainedIcon.set(name);
    selectedIcon.set(name);
  };

  const copyName = (name: string) => {
    Clipboard.writeText(name).catch(() => {});
    state.pushToast({ message: t("icon.copied", { name }), variant: "success" });
  };

  return (
    <View class="relative w-full h-full flex-1 min-h-0 flex-col">
      <ScrollSync>
        {/* Exact `IconPage.kt:320`: TopAppBar search icon only in Glass mode */}
      {state.showTopAppBar() && state.topAppBarStyle() === "original" ? (
        <TopAppBar
          title={t("icon.title")}
          large={!state.isWideScreen()}
          hideTitle={state.showTopCapsule()}
          glass={false}
        />
      ) : null}

      <ScrollArea topInset={topInset()} bottomInset={bottomInset()}>
        <View class={padClass()}>
          {/* Exact `IconPage.kt:320`: Original TopAppBar shows inline `SearchBar`;
              Glass TopAppBar uses the viewport-top floating GlassSearchOverlay below. */}
          <View class="w-full flex-col">
            <Collapsible open={state.topAppBarStyle() === "original"}>
              <View class="w-full pb-[12px]">
                <SearchBar
                  value={query()}
                  expanded={searchOpen()}
                  placeholder={t("icon.searchPlaceholder")}
                  cancelText={t("common.cancel")}
                  onChange={(e) => query.set(e.value)}
                  onExpandedChange={(e) => {
                    searchOpen.set(e.expanded);
                    if (!e.expanded) query.set("");
                  }}
                />
              </View>
            </Collapsible>

            {/* Exact `IconPage.kt:417`: normal `body2` title + pure numeric value + continuous `150..700` slider */}
            <Card padded>
              <View class="w-full flex-col gap-[10px]">
                <View class="w-full flex-row items-center justify-between">
                  <MiuixText textType="body2">{t("icon.variableWeight")}</MiuixText>
                  <MiuixText textType="body2" tone="muted">
                    {String(Math.round(symbolWeight()))}
                  </MiuixText>
                </View>
                <Slider
                  value={symbolWeight()}
                  min={150}
                  max={700}
                  step={1}
                  accessibilityLabel="Variable Weight"
                  onChange={(e) => {
                    const w = Math.round(e.value);
                    symbolWeight.set(w);
                    const q = Math.max(150, Math.min(700, Math.round(w / 15) * 15));
                    if (gridWeight() !== q) gridWeight.set(q);
                  }}
                  onChangeEnd={(e) => {
                    const w = Math.round(e.value);
                    symbolWeight.set(w);
                    gridWeight.set(w);
                  }}
                />
              </View>
            </Card>
          </View>

          {/* True recycled `<List viewport="parent">` using memoized `<If>` + keyed `<Each key="index">` */}
          <List
            viewport="parent"
            class="w-full"
            each={mainRows()}
            keyExtractor={(r) => r.key}
            estimatedItemSize={76}
          >
            {(row) => {
              const isHeader = computed(() => row().kind === "header");
              const headerLetter = computed(() => {
                const r = row();
                return r.kind === "header" ? r.letter : "";
              });
              const rowCells = computed(() => {
                const r = row();
                return r.kind === "row" ? r.cells : [];
              });
              const rowStyle = computed(() => {
                const r = row();
                const first = r.kind === "row" && r.isFirst;
                const last = r.kind === "row" && r.isLast;
                return {
                  backgroundColor: cardSurfaceBg(),
                  paddingTop: first ? 8 : 2,
                  paddingBottom: last ? 8 : 2,
                  borderTopLeftRadius: first ? 16 : 0,
                  borderTopRightRadius: first ? 16 : 0,
                  borderBottomLeftRadius: last ? 16 : 0,
                  borderBottomRightRadius: last ? 16 : 0,
                  marginBottom: last ? 8 : 0,
                };
              });
              return (
                <View class="w-full">
                  <If
                    when={isHeader()}
                    else={
                      <View class="w-full px-[6px] flex-row gap-[4px]" style={rowStyle()}>
                        <Each of={rowCells()} key="index">
                          {(cellName) => (
                            <If
                              when={cellName() !== null}
                              else={<View class="flex-1 min-w-0" />}
                            >
                              <MorphTrigger
                                testID={`icon-cell-${cellName() ?? ""}`}
                                class="flex-1 min-w-0"
                                cornerRadius={12}
                                accessibilityLabel={cellName() ?? ""}
                                onPress={() => {
                                  const n = cellName();
                                  if (n) openDetail(n);
                                }}
                                onLongPress={() => {
                                  const n = cellName();
                                  if (n) copyName(n);
                                }}
                              >
                                <View class="w-full py-[10px] px-[4px] items-center justify-center gap-[6px]">
                                  <Icon
                                    name={cellName() ?? "HomeScreen"}
                                    pixelSize={28}
                                    wght={gridWeight()}
                                  />
                                  <MiuixText
                                    class="truncate max-w-full"
                                    textType="footnote2"
                                    tone="muted"
                                  >
                                    {cellName() ?? ""}
                                  </MiuixText>
                                </View>
                              </MorphTrigger>
                            </If>
                          )}
                        </Each>
                      </View>
                    }
                  >
                    <SmallTitle text={headerLetter()} />
                  </If>
                </View>
              );
            }}
          </List>
        </View>
      </ScrollArea>

      {state.showTopAppBar() && state.topAppBarStyle() === "glass" ? (
        <View class="absolute top-0 left-0 right-0">
          <TopAppBar
            title={t("icon.title")}
            large={!state.isWideScreen()}
            hideTitle={state.showTopCapsule()}
            glass={true}
            progressiveBlur={state.enableBlur()}
            actions={renderSearchAction()}
          />
        </View>
      ) : null}
      </ScrollSync>

      {/* Exact `GlassSearchOverlay.kt`: smooth Presence slide-down frosted search pill + circular close `×`;
          underlying 580-icon grid stays visible through translucent blur until a query is typed (zero white flash!). */}
      <GlassSearchOverlay
        testID="icon-search-overlay"
        open={state.topAppBarStyle() === "glass" && searchOpen()}
        value={query()}
        placeholder={t("icon.searchPlaceholder")}
        showResults={query().trim().length > 0}
        onChange={(e) => query.set(e.value)}
        onOpenChange={(e) => {
          searchOpen.set(e.open);
          if (!e.open) query.set("");
        }}
      >
        <ScrollArea class="flex-1 min-h-0" bottomInset={bottomInset()}>
          <View class={padClass()}>
            {filtered().length === 0 ? (
              <View class="w-full py-[48px] items-center justify-center">
                <MiuixText textType="body1" tone="muted">
                  {t("icon.noIconsFound")}
                </MiuixText>
              </View>
            ) : (
              <List
                viewport="parent"
                class="w-full"
                each={searchRows()}
                keyExtractor={(r) => `search-${r.key}`}
                estimatedItemSize={76}
              >
                {(row) => {
                  const isHeader = computed(() => row().kind === "header");
                  const headerLetter = computed(() => {
                    const r = row();
                    return r.kind === "header" ? r.letter : "";
                  });
                  const rowCells = computed(() => {
                    const r = row();
                    return r.kind === "row" ? r.cells : [];
                  });
                  const rowStyle = computed(() => {
                    const r = row();
                    const first = r.kind === "row" && r.isFirst;
                    const last = r.kind === "row" && r.isLast;
                    return {
                      backgroundColor: cardSurfaceBg(),
                      paddingTop: first ? 8 : 2,
                      paddingBottom: last ? 8 : 2,
                      borderTopLeftRadius: first ? 16 : 0,
                      borderTopRightRadius: first ? 16 : 0,
                      borderBottomLeftRadius: last ? 16 : 0,
                      borderBottomRightRadius: last ? 16 : 0,
                      marginBottom: last ? 8 : 0,
                    };
                  });
                  return (
                    <View class="w-full">
                      <If
                        when={isHeader()}
                        else={
                          <View class="w-full px-[6px] flex-row gap-[4px]" style={rowStyle()}>
                            <Each of={rowCells()} key="index">
                              {(cellName) => (
                                <If
                                  when={cellName() !== null}
                                  else={<View class="flex-1 min-w-0" />}
                                >
                                  <MorphTrigger
                                    class="flex-1 min-w-0"
                                    cornerRadius={12}
                                    accessibilityLabel={cellName() ?? ""}
                                    onPress={() => {
                                      const n = cellName();
                                      if (n) openDetail(n);
                                    }}
                                    onLongPress={() => {
                                      const n = cellName();
                                      if (n) copyName(n);
                                    }}
                                  >
                                    <View class="w-full py-[10px] px-[4px] items-center justify-center gap-[6px]">
                                      <Icon
                                        name={cellName() ?? "HomeScreen"}
                                        pixelSize={28}
                                        wght={gridWeight()}
                                      />
                                      <MiuixText
                                        class="truncate max-w-full"
                                        textType="footnote2"
                                        tone="muted"
                                      >
                                        {cellName() ?? ""}
                                      </MiuixText>
                                    </View>
                                  </MorphTrigger>
                                </If>
                              )}
                            </Each>
                          </View>
                        }
                      >
                        <SmallTitle text={headerLetter()} />
                      </If>
                    </View>
                  );
                }}
              </List>
            )}
          </View>
        </ScrollArea>
      </GlassSearchOverlay>

      {/* Official frosted `GlassDialog` centered strictly in right main content pane (`centerInContent`) */}
      <Dialog
        open={selectedIcon() !== null}
        centerInContent
        largeScreen
        title={retainedIcon() ?? ""}
        onOpenChange={(e) => {
          if (!e.open) selectedIcon.set(null);
        }}
      >
        {retainedIcon() ? (
          <View class="w-full flex-col items-center gap-[14px]">
            <Icon name={retainedIcon()!} pixelSize={56} wght={detailWeight()} />
            <MiuixText textType="footnote2" tone="muted">
              {`wght = ${Math.round(detailWeight())} (${Icons.category(retainedIcon()!)})`}
            </MiuixText>
            <Slider
              value={detailWeight()}
              min={150}
              max={700}
              step={1}
              accessibilityLabel="Detail Icon Weight"
              onChange={(e) => detailWeight.set(Math.round(e.value))}
            />
            <View class="w-full flex-row items-center justify-between gap-[4px]">
              {WEIGHT_PRESETS.map((p) => (
                <MorphTrigger
                  class="flex-1 min-w-0"
                  cornerRadius={12}
                  accessibilityLabel={p.label}
                  onPress={() => detailWeight.set(p.wght)}
                >
                  <View class="w-full py-[6px] items-center gap-[4px]">
                    <Icon name={retainedIcon()!} pixelSize={28} wght={p.wght} />
                    <MiuixText class="truncate max-w-full" textType="footnote2" tone="muted">
                      {p.label}
                    </MiuixText>
                  </View>
                </MorphTrigger>
              ))}
            </View>
            <View class="w-full pt-[4px]">
              <Button
                class="w-full"
                size="lg"
                variant="default"
                onPress={() => selectedIcon.set(null)}
              >
                {t("common.close")}
              </Button>
            </View>
          </View>
        ) : null}
      </Dialog>
    </View>
  );
}
