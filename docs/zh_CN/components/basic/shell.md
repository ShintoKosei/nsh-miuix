# 应用外壳与响应式导航

自适应应用布局外壳、滚动折叠大标题顶栏、响应式底部栏与侧边栏、物理推入/返回导航栈、横向分页器与路径面包屑。

包含组件：`Scaffold`、`TopAppBar`、`NavigationBar`、`NavigationRail`、`TopNavigationCapsule`、`NavStack`、`TabDeck`、`TabPane`、`TabRow`、`Tab`、`BreadcrumbBar`。

## 使用示例

::: code-group

```tsx [TSX]
import { signal, View } from "nsh";
import {
  BreadcrumbBar,
  IconButton,
  NavigationBar,
  NavigationBarItem,
  NavStack,
  Scaffold,
  ScrollArea,
  ScrollSync,
  Tab,
  TabDeck,
  TabPane,
  TabRow,
  TopAppBar,
} from "nsh-miuix";

export function ShellDemo() {
  const activeTab = signal("home");
  const subpageOpen = signal(false);

  return (
    <Scaffold
      floatingBottomBar
      bottomBar={
        <NavigationBar floating glass>
          <NavigationBarItem
            label="首页"
            icon="HomeScreen"
            selected={activeTab() === "home"}
            onPress={() => activeTab.set("home")}
          />
          <NavigationBarItem
            label="设置"
            icon="Tune"
            selected={activeTab() === "settings"}
            onPress={() => activeTab.set("settings")}
          />
        </NavigationBar>
      }
    >
      <NavStack
        open={subpageOpen()}
        transitionStyle="miuix"
        enableCornerClip
        enableDim
        enableSwipeBack
        onSwipeBack={() => subpageOpen.set(false)}
        base={
          <TabDeck active={activeTab()} userScroll onChange={(e) => activeTab.set(e.value)}>
            <TabPane value="home">
              <ScrollSync>
                <TopAppBar title="首页" large glass />
                <ScrollArea topInset={102} bottomInset={96}>
                  <View class="px-[12px] flex-col gap-[12px]">
                    <TabRow value={activeTab()} variant="glass" onChange={(e) => activeTab.set(e.value)}>
                      <Tab value="home">总览</Tab>
                      <Tab value="settings">设置</Tab>
                    </TabRow>
                    <BreadcrumbBar
                      items={[{ label: "内部存储" }, { label: "文档" }]}
                      variant="capsule"
                      onSelect={(e) => console.log(e.index, e.path)}
                    />
                  </View>
                </ScrollArea>
              </ScrollSync>
            </TabPane>
            <TabPane value="settings">
              <TopAppBar title="设置" glass />
            </TabPane>
          </TabDeck>
        }
      >
        <TopAppBar
          title="详情页"
          navigation={<IconButton icon="Back" onPress={() => subpageOpen.set(false)} />}
        />
      </NavStack>
    </Scaffold>
  );
}
```

```rust [Rust]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn ShellDemo() -> impl IntoElement {
    let tab = signal(SharedString::from("home"));

    scaffold()
        .floating_bottom_bar(true)
        .bottom_bar(
            navigation_bar()
                .floating(true)
                .glass(true)
                .child(
                    navigation_bar_item()
                        .label("首页")
                        .icon("HomeScreen")
                        .selected(move || tab.get() == "home")
                        .on_press(move || tab.set(SharedString::from("home"))),
                )
                .child(
                    navigation_bar_item()
                        .label("设置")
                        .icon("Tune")
                        .selected(move || tab.get() == "settings")
                        .on_press(move || tab.set(SharedString::from("settings"))),
                ),
        )
        .child(
            scroll_sync()
                .child(top_app_bar().title("首页").large(true).glass(true))
                .child(scroll_area().top_inset(102.0).bottom_inset(96.0)),
        )
}
```

:::

## API 速查表

### `Scaffold`

| 属性 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `topBar` / `overlayTopBar` | `JSX.Element` / `boolean` | — / `false` | 顶部栏槽位；开启 `overlayTopBar` 后悬浮于滚动内容之上以透出毛玻璃模糊。 |
| `navigationRail` / `showNavigationRail` / `floatingNavigationRail` | `JSX.Element` / `boolean` / `boolean` | — / `true` / `false` | 左侧导航栏槽位（支持 `Presence` 动效与 OS4 全视口悬浮）。 |
| `glassRail` | `JSX.Element` | — | 跨空间一体形变 `GlassNavigationRail` 槽位（展开侧栏 ⇄ 顶部胶囊）。 |
| `topCapsule` / `showTopCapsule` | `JSX.Element` / `boolean` | — / `false` | 顶部居中悬浮 `TopNavigationCapsule` 槽位。 |
| `bottomBar` / `showBottomBar` / `floatingBottomBar` | `JSX.Element` / `boolean` / `boolean` | — / `true` / `false` | 底部导航栏槽位（悬浮态对应 `GlassNavigationBar`）。 |
| `floatingActionButton` / `fabPosition` | `JSX.Element` / `"start" \| "center" \| "end" \| "endOverlay"` | — / `"end"` | 悬浮动作按钮槽位与停靠位置。 |
| `floatingToolbar` / `snackbar` | `JSX.Element` | — | 安全区内的 `FloatingToolbar` 与 `Snackbar` / `Toaster` 槽位。 |

### `TopAppBar`

| 属性 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `title` / `largeTitle` / `subtitle` | `string` | `""` | 吸顶紧凑标题、可选展开大标题及副标题。 |
| `large` | `boolean` | `false` | 开启 Miuix 折叠大标题（`1/3` 折叠处平滑切换紧凑标题）。 |
| `scrollOffset` | `number` | `0` | 手动滚动偏移（嵌套在 `ScrollSync` 中时无需手传）。 |
| `glass` / `progressiveBlur` | `boolean \| null` / `boolean` | 跟随主题 / `true` | OS4 毛玻璃样式与单通道顶部渐进模糊。 |
| `hideTitle` | `boolean` | `false` | 隐藏居中紧凑标题（例如桌面端收起为顶部导航胶囊时）。 |
| `navigation` / `actions` / `bottom` | `JSX.Element` | — | 左侧返回槽位、右侧图标操作栏及底部子工具栏（如 `SearchBar` / `TabRow`）。 |

### `NavigationBar`、`NavigationRail` 与导航容器

| 组件 | 关键属性与事件 |
| :--- | :--- |
| `NavigationBar` | `floating`、`glass`、`showDivider`、`displayMode`（`"iconAndText" \| "iconOnly" \| "iconWithSelectedLabel"`）、`floatingAlign`、`maxWidth`、`showTrailingAction`、`trailingAction` |
| `NavigationBarItem` | `label`、`icon`、`selected`、`disabled`、`badge`、`onPress` |
| `NavigationRail` | `width`（`250`）、`collapsedWidth`（`80`）、`collapsed`、`glass`、`header`、`footer` |
| `NavigationRailItem` | `label`、`icon`、`selected`、`disabled`、`badge`、`onPress` |
| `TopNavigationCapsule` | `leading`、`children`（`NavigationRailItem`） |
| `NavStack` | `open`、`transitionStyle`（`"miuix" \| "aosp" \| "expansion"`）、`enableCornerClip`、`enableDim`、`blockInputDuringTransition`、`enableSwipeBack`、`base`、`onSwipeBack`、`onExitComplete` |
| `TabDeck` / `TabPane` | `TabDeck`: `active`、`snap`、`userScroll`、`gestureMode`（`"default" \| "crossAxis"`）、`onChange({ value })`；`TabPane`: `value`、`swipeable` |
| `TabRow` / `Tab` | `TabRow`: `value`、`contour`、`variant`（`"default" \| "contour" \| "glass" \| "glassNeutral" \| "glassSegmented"`）、`scrollable`、`onChange({ value })`；`Tab`: `value`、`disabled` |
| `BreadcrumbBar` | `items`（`{ label, path? }[]`）、`highlightIndex`、`variant`（`"capsule" \| "plain"`）、`disabled`、`fadingEdgeLength`（默认 `20`）、`onSelect({ index, path })` |
