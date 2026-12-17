import { computed, effect, signal, Text, untracked, View } from "nsh";
import type { Signal } from "nsh";
import {
  ArrowPreference,
  BasicComponent,
  Card,
  DropdownPreference,
  IconButton,
  MiuixText,
  NavStack,
  ProgressIndicator,
  Scaffold,
  ScrollArea,
  ScrollSync,
  SmallTitle,
  TopAppBar,
} from "nsh-miuix";
import { t } from "../../i18n";
import type { GalleryState } from "../../state/AppState";
import { SubpageFrame } from "./CoreSubpages";

interface NavTestFrame {
  depth: number;
  expansion: boolean;
}

function resolveNavStyle(state: GalleryState, forceExpansion = false) {
  if (forceExpansion) return "expansion" as const;
  return state.navTransitionStyle() === "AOSP"
    ? ("aosp" as const)
    : state.navTransitionStyle() === "Expansion"
      ? ("expansion" as const)
      : ("miuix" as const);
}

function NavTestLayer(props: {
  state: GalleryState;
  stack: Signal<NavTestFrame[]>;
  index: number;
}) {
  const { state, stack, index } = props;
  const frame = computed(
    () => stack()[index] ?? { depth: index + 1, expansion: false },
  );
  const hasChild = computed(() => stack().length > index + 1);
  const retainedChild = signal<NavTestFrame | null>(null);

  effect(() => {
    const s = stack();
    if (s.length > index + 1) {
      const next = s[index + 1];
      untracked(() => retainedChild.set(next));
    }
  });

  const isGlassBar = computed(() => state.topAppBarStyle() === "glass");
  const topInset = computed(() => {
    if (!state.showTopAppBar() || !isGlassBar()) return 0;
    return state.isWideScreen() ? 56 : 102;
  });

  const handleBack = () => {
    if (index > 0) {
      stack.update((s) => {
        const next = s.slice(0, index);
        state.navTestDepth.set(next[next.length - 1]?.depth ?? 1);
        return next;
      });
    } else {
      state.navTestDepth.set(1);
      state.popSubpage();
    }
  };

  const backBtn = () => (
    <IconButton
      icon={isGlassBar() ? "ChevronBackward" : "Back"}
      accessibilityLabel="Back"
      onPress={handleBack}
    />
  );

  const pushOne = (expansion = false) => {
    stack.update((s) => {
      const topDepth = s[s.length - 1]?.depth ?? frame().depth;
      const nextDepth = topDepth + 1;
      state.navTestDepth.set(nextDepth);
      return [...s, { depth: nextDepth, expansion }];
    });
  };

  const pushThree = () => {
    stack.update((s) => {
      const topDepth = s[s.length - 1]?.depth ?? frame().depth;
      const nextDepth = topDepth + 3;
      state.navTestDepth.set(nextDepth);
      return [
        ...s,
        { depth: topDepth + 1, expansion: false },
        { depth: topDepth + 2, expansion: false },
        { depth: nextDepth, expansion: false },
      ];
    });
  };

  const popAll = () => {
    state.navTestDepth.set(1);
    state.popSubpage();
  };

  const title = computed(() => `Navigate Test ${frame().depth}`);

  const pageBody = (
    <View testID={`nav-test-layer-${frame().depth}`} class="w-full h-full flex-1 min-h-0 flex-col">
      <ScrollSync>
      {state.showTopAppBar() && !isGlassBar() ? (
        <TopAppBar
          title={title()}
          large={!state.isWideScreen()}
          glass={false}
          navigation={backBtn()}
        />
      ) : null}

      <ScrollArea topInset={topInset()} bottomInset={24}>
        <View class="px-[12px] pb-[24px] w-full flex-col gap-[12px]">
          <SmallTitle text="Continuous depth" />
          <Card>
            <ArrowPreference
              title="Push another Navigation page"
              summary="Single push (animatedTop N -> N+1)"
              onPress={() => pushOne(false)}
            />
            <ArrowPreference
              title="Push three pages at once"
              summary="Continuous multi-push (N -> N+3, one shared spring)"
              onPress={pushThree}
            />
            <ArrowPreference
              title="Pop all Navigation pages"
              summary="Continuous multi-pop back to the entry"
              onPress={popAll}
            />
          </Card>

          <SmallTitle text="Component expansion" />
          <Card>
            <ArrowPreference
              title="Push another Navigation page"
              summary="Component expansion"
              onPress={() => pushOne(true)}
            />
          </Card>
          <View class="w-full max-w-[360px] flex-row items-center gap-[12px]">
            <Card
              testID={`nav-expansion-square-${frame().depth}`}
              class="w-[104px] h-[104px] rounded-[20px] items-center justify-center"
              pressFeedback="sink"
              showIndication
              onPress={() => pushOne(true)}
            >
              <MiuixText textType="body1">Title</MiuixText>
            </Card>
            <Card
              testID={`nav-expansion-circle-${frame().depth}`}
              shape="circle"
              class="w-[104px] h-[104px] items-center justify-center"
              pressFeedback="sink"
              showIndication
              onPress={() => pushOne(true)}
            >
              <MiuixText textType="body1">Title</MiuixText>
            </Card>
            <Card
              testID={`nav-expansion-star-${frame().depth}`}
              shape="star"
              class="w-[104px] h-[104px] items-center justify-center"
              pressFeedback="sink"
              showIndication
              onPress={() => pushOne(true)}
            >
              <MiuixText textType="body1">Title</MiuixText>
            </Card>
          </View>

          <SmallTitle text="Gesture back" />
          <Card>
            <BasicComponent
              title="Swipe to go back"
              summary='Turn on "Enable Swipe Back" in Settings, then swipe a pushed page to pop it. Stack several pages with continuous push above and drag back through them; the gesture drives the same animatedTop spring.'
            />
          </Card>

          <SmallTitle text="Layout test" />
          <Card>
            <ArrowPreference
              title="Long Long Long Long Long Title"
              summary="Summary"
              startAction={<MiuixText textType="body2">Start</MiuixText>}
              endText="End1  End2"
              onPress={() => {}}
            />
            <ArrowPreference
              title="Title"
              summary="Long Long Long Long Long Summary"
              startAction={<MiuixText textType="body2">Start</MiuixText>}
              endText="End1  End2"
              onPress={() => {}}
            />
            <ArrowPreference
              title="Title"
              summary="Summary"
              startAction={<MiuixText textType="body2">Start</MiuixText>}
              endText="Long Long Long Long Long End"
              onPress={() => {}}
            />
            <ArrowPreference
              title="Long Long Long Long Long Title"
              summary="Summary"
              startAction={<MiuixText textType="body2">Start</MiuixText>}
              endText="Long Long Long Long Long End"
              onPress={() => {}}
            />
            <ArrowPreference
              title="Title"
              summary="Long Long Long Long Long Summary"
              endText="Long Long Long Long Long End"
              onPress={() => {}}
            />
            <ArrowPreference
              title="Long Long Long Long Long Title"
              summary="Summary"
              endText="Long Long Long Long Long End"
              onPress={() => {}}
            />
            <ArrowPreference
              title="Title"
              summary="Long Long Long Long Long Summary"
              endText="Long Long Long Long Long End"
              onPress={() => {}}
            />
          </Card>
        </View>
      </ScrollArea>

      {state.showTopAppBar() && isGlassBar() ? (
        <View class="absolute top-0 left-0 right-0">
          <TopAppBar
            title={title()}
            large={!state.isWideScreen()}
            glass={true}
            progressiveBlur={state.enableBlur()}
            navigation={backBtn()}
          />
        </View>
      ) : null}
    </ScrollSync>
    </View>
  );

  return (
    <View class="w-full h-full flex-1 min-h-0 flex-col">
      <NavStack
        open={hasChild()}
        transitionStyle={resolveNavStyle(state, retainedChild()?.expansion === true)}
        enableCornerClip={state.enableCornerClip()}
        enableDim={state.enableDim()}
        blockInputDuringTransition={state.blockInputDuringTransition()}
        enableSwipeBack={state.enableSwipeBack()}
        enablePredictiveBack={state.enablePredictiveBack()}
        base={pageBody}
        onSwipeBack={() => {
          stack.update((s) => {
            const next = s.slice(0, index + 1);
            state.navTestDepth.set(next[next.length - 1]?.depth ?? 1);
            return next;
          });
        }}
        onExitComplete={() => {
          if (!hasChild()) {
            retainedChild.set(null);
          }
        }}
      >
        {retainedChild() !== null ? (
          <NavTestLayer state={state} stack={stack} index={index + 1} />
        ) : null}
      </NavStack>
    </View>
  );
}

/** 1:1 port of `example/shared/src/commonMain/kotlin/NavigateTestPage.kt`. */
export function NavigateTestSubpage(props: { state: GalleryState }) {
  const { state } = props;
  const initDepth = Math.max(1, state.navTestDepth());
  const stack = signal<NavTestFrame[]>([{ depth: initDepth, expansion: false }]);
  return <NavTestLayer state={state} stack={stack} index={0} />;
}

const MULTI_SCAFFOLD_OPTS = [
  { value: "A", title: "A" },
  { value: "B", title: "B" },
  { value: "C", title: "C" },
];

/** 1:1 port of `example/shared/src/commonMain/kotlin/MultiScaffoldTestPage.kt`. */
export function MultiScaffoldSubpage(props: { state: GalleryState }) {
  const { state } = props;
  const topLeft = signal("A");
  const topRight = signal("A");
  const bottomLeft = signal("A");
  const bottomRight = signal("A");

  const paneBg = computed(() =>
    state.resolvedDark() ? "#1b1b1e" : "#f0f0f3",
  );

  const renderPane = (title: string, val: typeof topLeft) => (
    <View
      class="flex-1 min-w-0 min-h-[260px] rounded-[16px] overflow-hidden"
      style={{ backgroundColor: paneBg() }}
    >
      <Scaffold>
        <View class="w-full flex-col pb-[12px]">
          <SmallTitle text={title} />
          <View class="px-[12px] w-full">
            <Card>
              <DropdownPreference
                title="Dropdown"
                items={MULTI_SCAFFOLD_OPTS}
                value={val()}
                onChange={(e) => {
                  if (e.value) val.set(e.value);
                }}
              />
            </Card>
          </View>
        </View>
      </Scaffold>
    </View>
  );

  return (
    <SubpageFrame state={state} title={t("subpage.multiScaffold")}>
      <View class="w-full flex-col gap-[10px]">
        <View class="w-full flex-row gap-[10px]">
          {renderPane("Top Left", topLeft)}
          {renderPane("Top Right", topRight)}
        </View>
        <View class="w-full flex-row gap-[10px]">
          {renderPane("Bottom Left", bottomLeft)}
          {renderPane("Bottom Right", bottomRight)}
        </View>
      </View>
    </SubpageFrame>
  );
}

function NestedInnerLayer(props: {
  state: GalleryState;
  stack: Signal<number[]>;
  index: number;
}) {
  const { state, stack, index } = props;
  const depth = computed(() => stack()[index] ?? index + 1);
  const hasChild = computed(() => stack().length > index + 1);
  const retainedChild = signal<number | null>(null);

  effect(() => {
    const s = stack();
    if (s.length > index + 1) {
      const next = s[index + 1];
      untracked(() => retainedChild.set(next));
    }
  });

  const levelTitle = computed(() => {
    const d = depth();
    return `Level ${Array.from({ length: d }, (_, i) => i + 1).join(" / ")}`;
  });

  const levelBody = (
    <Card testID={`nested-inner-layer-${depth()}`} class="w-full h-full flex-1 rounded-none">
      <View class="w-full h-full flex-col">
        <SmallTitle text={levelTitle()} />
        <ArrowPreference
          title="Push inner level"
          summary="System back pops it before this page"
          onPress={() => {
            stack.update((s) => {
              const top = s[s.length - 1] ?? depth();
              return [...s, top + 1];
            });
          }}
        />
        {depth() > 1 ? (
          <ArrowPreference
            title="Pop inner level"
            onPress={() => stack.update((s) => s.slice(0, index))}
          />
        ) : null}
        <ArrowPreference
          title="Push an outer page on top"
          summary="Back then pops the outer page, not this stack"
          onPress={() => {
            state.navTestDepth.set(1);
            state.pushSubpage("nav-test");
          }}
        />
      </View>
    </Card>
  );

  return (
    <View class="w-full h-full flex-1 min-h-0 flex-col">
      <NavStack
        open={hasChild()}
        transitionStyle={resolveNavStyle(state, false)}
        enableCornerClip={state.enableCornerClip()}
        enableDim={state.enableDim()}
        blockInputDuringTransition={state.blockInputDuringTransition()}
        enableSwipeBack={state.enableSwipeBack()}
        enablePredictiveBack={state.enablePredictiveBack()}
        base={levelBody}
        onSwipeBack={() => stack.update((s) => s.slice(0, index + 1))}
        onExitComplete={() => {
          if (!hasChild()) {
            retainedChild.set(null);
          }
        }}
      >
        {retainedChild() !== null ? (
          <NestedInnerLayer state={state} stack={stack} index={index + 1} />
        ) : null}
      </NavStack>
    </View>
  );
}

/** 1:1 port of `example/shared/src/commonMain/kotlin/NestedNavTestPage.kt`. */
export function NestedNavSubpage(props: { state: GalleryState }) {
  const { state } = props;
  const innerStack = signal<number[]>([1]);
  const isGlassBar = computed(() => state.topAppBarStyle() === "glass");
  const topInset = computed(() => {
    if (!state.showTopAppBar() || !isGlassBar()) return 0;
    return state.isWideScreen() ? 56 : 102;
  });

  // Matches `NestedNavTestPage.kt:54-56`: inner stack consumes back first; at level 1 falls through to outer pop.
  const handleBack = () => {
    if (innerStack().length > 1) {
      innerStack.update((s) => s.slice(0, -1));
    } else {
      state.popSubpage();
    }
  };

  const backBtn = () => (
    <IconButton
      icon={isGlassBar() ? "ChevronBackward" : "Back"}
      accessibilityLabel={t("nav.back")}
      onPress={handleBack}
    />
  );

  return (
    <ScrollSync>
      {state.showTopAppBar() && !isGlassBar() ? (
        <TopAppBar
          title={t("subpage.nestedNavigation")}
          large={!state.isWideScreen()}
          glass={false}
          navigation={backBtn()}
        />
      ) : null}

      <ScrollArea topInset={topInset()} bottomInset={24}>
        <View class="px-[12px] pb-[24px] w-full flex-col gap-[12px]">
          <SmallTitle text="Back semantics" />
          <Card>
            <BasicComponent
              title="One back stream, nested"
              summary="System back pops the inner stack below first. At inner level 1 it falls through and pops this page. While another page covers this one, back never touches the inner stack."
            />
          </Card>

          <SmallTitle text="Inner stack" />
          <Card testID="nested-inner-stack-card" class="w-full h-[420px]">
            <NestedInnerLayer state={state} stack={innerStack} index={0} />
          </Card>
        </View>
      </ScrollArea>

      {state.showTopAppBar() && isGlassBar() ? (
        <View class="absolute top-0 left-0 right-0">
          <TopAppBar
            title={t("subpage.nestedNavigation")}
            large={!state.isWideScreen()}
            glass={true}
            progressiveBlur={state.enableBlur()}
            navigation={backBtn()}
          />
        </View>
      ) : null}
    </ScrollSync>
  );
}

/** 1:1 port of `example/shared/src/commonMain/kotlin/OverscrollLoadMorePage.kt`. */
export function OverscrollLoadMoreSubpage(props: { state: GalleryState }) {
  const { state } = props;
  const itemCount = signal(30);
  const loadedPages = signal(0);
  const loadingMore = signal(false);

  const isGlassBar = computed(() => state.topAppBarStyle() === "glass");
  const topInset = computed(() => {
    if (!state.showTopAppBar() || !isGlassBar()) return 0;
    return state.isWideScreen() ? 56 : 102;
  });

  const triggerLoadMore = () => {
    if (loadingMore()) return;
    loadingMore.set(true);
    setTimeout(() => {
      itemCount.update((n) => n + 20);
      loadedPages.update((p) => p + 1);
      loadingMore.set(false);
    }, 800);
  };

  const backBtn = () => (
    <IconButton
      icon={isGlassBar() ? "ChevronBackward" : "Back"}
      accessibilityLabel={t("nav.back")}
      onPress={() => state.popSubpage()}
    />
  );

  const items = computed(() =>
    Array.from({ length: itemCount() }, (_, i) => i + 1),
  );

  return (
    <ScrollSync>
      {state.showTopAppBar() && !isGlassBar() ? (
        <TopAppBar
          title={t("subpage.overscrollLoadMore")}
          large={!state.isWideScreen()}
          glass={false}
          navigation={backBtn()}
        />
      ) : null}

      <ScrollArea
        topInset={topInset()}
        bottomInset={24}
        onScroll={(e) => {
          // Each item row is ~48px + 100px hint card; trigger load-more near end (`OverscrollLoadMorePage.kt:72`).
          const approxContentH = 110 + itemCount() * 48;
          const viewH = state.viewportHeight() || 720;
          if (!loadingMore() && e.offsetY + viewH >= approxContentH - 180) {
            triggerLoadMore();
          }
        }}
      >
        <View class="px-[12px] pt-[8px] pb-[24px] w-full flex-col gap-[8px]">
          <Card padded>
            <MiuixText textType="body2">
              Fling to the bottom fast: new items load while the bounce-back plays. Fling again — inertial scrolling must keep working.
            </MiuixText>
            <View class="pt-[8px]">
              <MiuixText textType="body2" tone="muted">
                {`Items: ${itemCount()} · Pages loaded: ${loadedPages()}`}
              </MiuixText>
            </View>
          </Card>

          <Card>
            {items().map((num) => (
              <View class="w-full px-[16px] py-[14px]">
                <MiuixText textType="body1">{`Item ${num}`}</MiuixText>
              </View>
            ))}
            {loadingMore() ? (
              <View class="w-full py-[14px] flex-row items-center justify-center gap-[8px]">
                <ProgressIndicator variant="infinite" />
                <Text class="text-[14px] text-neutral-500">Loading more…</Text>
              </View>
            ) : null}
          </Card>
        </View>
      </ScrollArea>

      {state.showTopAppBar() && isGlassBar() ? (
        <View class="absolute top-0 left-0 right-0">
          <TopAppBar
            title={t("subpage.overscrollLoadMore")}
            large={!state.isWideScreen()}
            glass={true}
            progressiveBlur={state.enableBlur()}
            navigation={backBtn()}
          />
        </View>
      ) : null}
    </ScrollSync>
  );
}
