import { computed, View } from "nsh";
import {
  Card,
  HorizontalDivider,
  MiuixText,
  ScrollArea,
  ScrollSync,
  SmallTitle,
  TopAppBar,
} from "nsh-miuix";
import type { MiuixTextType } from "nsh-miuix";
import { t } from "../i18n";
import type { GalleryState } from "../state/AppState";

const SAMPLE_CN = "天地玄黄 宇宙洪荒";
const SAMPLE_EN = "The Quick Brown Fox Jumps";
const SAMPLE_NUM = "0123456789 !@#$%&";

interface TextStyleSpec {
  name: string;
  textType: MiuixTextType;
  desc: string;
}

const ALL_ENTRIES: readonly TextStyleSpec[] = [
  { name: "title1", textType: "title1", desc: "32sp" },
  { name: "title2", textType: "title2", desc: "24sp" },
  { name: "title3", textType: "title3", desc: "20sp" },
  { name: "title4", textType: "title4", desc: "18sp" },
  { name: "headline1", textType: "headline1", desc: "17sp" },
  { name: "headline2", textType: "headline2", desc: "16sp" },
  { name: "subtitle", textType: "subtitle", desc: "14sp / Bold" },
  { name: "main", textType: "main", desc: "17sp" },
  { name: "paragraph", textType: "paragraph", desc: "17sp / lineHeight 1.2em" },
  { name: "body1", textType: "body1", desc: "16sp" },
  { name: "body2", textType: "body2", desc: "14sp" },
  { name: "button", textType: "button", desc: "17sp" },
  { name: "footnote1", textType: "footnote1", desc: "13sp" },
  { name: "footnote2", textType: "footnote2", desc: "11sp" },
];

/** Exact 5 cards from `example/shared/src/commonMain/kotlin/TextStylePage.kt`. */
const GROUPS: readonly {
  titleKey:
    | "textStyle.titleStyles"
    | "textStyle.headlineStyles"
    | "textStyle.bodyStyles"
    | "textStyle.footnoteStyles"
    | "textStyle.allOverview";
  entries: readonly TextStyleSpec[];
}[] = [
  { titleKey: "textStyle.titleStyles", entries: ALL_ENTRIES.slice(0, 4) },
  { titleKey: "textStyle.headlineStyles", entries: ALL_ENTRIES.slice(4, 6) },
  { titleKey: "textStyle.bodyStyles", entries: ALL_ENTRIES.slice(6, 12) },
  { titleKey: "textStyle.footnoteStyles", entries: ALL_ENTRIES.slice(12, 14) },
  { titleKey: "textStyle.allOverview", entries: ALL_ENTRIES },
];

export function TextStylePage(props: { state: GalleryState }) {
  const { state } = props;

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
          title={t("textStyle.title")}
          large={!state.isWideScreen()}
          hideTitle={state.showTopCapsule()}
          glass={false}
        />
      ) : null}

      <ScrollArea topInset={topInset()} bottomInset={bottomInset()} emitScroll={false}>
        <View class={padClass()}>
          {GROUPS.map((group) => (
            <View class="w-full flex-col">
              <SmallTitle text={t(group.titleKey)} />
              <Card>
                <View class="w-full px-[16px] flex-col">
                  {group.entries.map((entry, idx) => (
                    <View class="w-full flex-col">
                      {idx > 0 ? (
                        <View class="py-[2px]">
                          <HorizontalDivider />
                        </View>
                      ) : null}
                      <View class="w-full py-[10px] flex-col">
                        <View class="w-full flex-row items-center justify-between">
                          <MiuixText textType="footnote1">{entry.name}</MiuixText>
                          <MiuixText textType="footnote2" tone="muted">
                            {entry.desc}
                          </MiuixText>
                        </View>
                        <View class="pt-[8px] flex-col gap-[2px]">
                          <MiuixText textType={entry.textType}>{SAMPLE_CN}</MiuixText>
                          <MiuixText textType={entry.textType}>{SAMPLE_EN}</MiuixText>
                          <MiuixText textType={entry.textType} tone="muted">
                            {SAMPLE_NUM}
                          </MiuixText>
                        </View>
                      </View>
                    </View>
                  ))}
                </View>
              </Card>
            </View>
          ))}
        </View>
      </ScrollArea>

      {state.showTopAppBar() && state.topAppBarStyle() === "glass" ? (
        <View class="absolute top-0 left-0 right-0">
          <TopAppBar
            title={t("textStyle.title")}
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
