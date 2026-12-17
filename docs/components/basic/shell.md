# Shell & Navigation

Adaptive application layout, collapsing headers, responsive bottom/side bars, physical push/pop stacks, horizontal tab pagers, and path breadcrumbs.

Includes: `Scaffold`, `TopAppBar`, `NavigationBar`, `NavigationRail`, `TopNavigationCapsule`, `NavStack`, `TabDeck`, `TabPane`, `TabRow`, `Tab`, `BreadcrumbBar`.

## Usage Example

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
            label="Home"
            icon="HomeScreen"
            selected={activeTab() === "home"}
            onPress={() => activeTab.set("home")}
          />
          <NavigationBarItem
            label="Settings"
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
                <TopAppBar title="Home" large glass />
                <ScrollArea topInset={102} bottomInset={96}>
                  <View class="px-[12px] flex-col gap-[12px]">
                    <TabRow value={activeTab()} variant="glass" onChange={(e) => activeTab.set(e.value)}>
                      <Tab value="home">Overview</Tab>
                      <Tab value="settings">Settings</Tab>
                    </TabRow>
                    <BreadcrumbBar
                      items={[{ label: "Storage" }, { label: "Documents" }]}
                      variant="capsule"
                      onSelect={(e) => console.log(e.index, e.path)}
                    />
                  </View>
                </ScrollArea>
              </ScrollSync>
            </TabPane>
            <TabPane value="settings">
              <TopAppBar title="Settings" glass />
            </TabPane>
          </TabDeck>
        }
      >
        <TopAppBar
          title="Detail"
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
                        .label("Home")
                        .icon("HomeScreen")
                        .selected(move || tab.get() == "home")
                        .on_press(move || tab.set(SharedString::from("home"))),
                )
                .child(
                    navigation_bar_item()
                        .label("Settings")
                        .icon("Tune")
                        .selected(move || tab.get() == "settings")
                        .on_press(move || tab.set(SharedString::from("settings"))),
                ),
        )
        .child(
            scroll_sync()
                .child(top_app_bar().title("Home").large(true).glass(true))
                .child(scroll_area().top_inset(102.0).bottom_inset(96.0)),
        )
}
```

:::

## API Reference

### `Scaffold`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `topBar` / `overlayTopBar` | `JSX.Element` / `boolean` | — / `false` | Top app bar slot; floats above scrollable content when `overlayTopBar` is `true`. |
| `navigationRail` / `showNavigationRail` / `floatingNavigationRail` | `JSX.Element` / `boolean` / `boolean` | — / `true` / `false` | Leading side rail slot with animated `Presence`; floats over full viewport in OS4 glass mode. |
| `glassRail` | `JSX.Element` | — | Unified morphing `GlassNavigationRail` slot (sidebar ⇄ top capsule). |
| `topCapsule` / `showTopCapsule` | `JSX.Element` / `boolean` | — / `false` | Centered floating `TopNavigationCapsule` slot with spring drop-down. |
| `bottomBar` / `showBottomBar` / `floatingBottomBar` | `JSX.Element` / `boolean` / `boolean` | — / `true` / `false` | Bottom navigation bar slot (`GlassNavigationBar` when floating). |
| `floatingActionButton` / `fabPosition` | `JSX.Element` / `"start" \| "center" \| "end" \| "endOverlay"` | — / `"end"` | Floating action button slot and corner placement. |
| `floatingToolbar` / `snackbar` | `JSX.Element` | — | Safe-area overlay slots for `FloatingToolbar` and `Snackbar` / `Toaster`. |

### `TopAppBar`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `title` / `largeTitle` / `subtitle` | `string` | `""` | Pinned compact title, optional expanded large title, and subtitle. |
| `large` | `boolean` | `false` | Enables Miuix collapsing large-title header (`1/3` title crossing). |
| `scrollOffset` | `number` | `0` | Manual scroll offset (optional when paired inside `ScrollSync`). |
| `glass` / `progressiveBlur` | `boolean \| null` / `boolean` | theme / `true` | OS4 frosted glass bar & single-pass progressive blur. |
| `hideTitle` | `boolean` | `false` | Hides compact title when a centered `TopNavigationCapsule` is active. |
| `navigation` / `actions` / `bottom` | `JSX.Element` | — | Leading back slot, trailing action icons, and sub-toolbar (`SearchBar`/`TabRow`). |

### `NavigationBar` & `NavigationRail`

| Component | Key Props & Events |
| :--- | :--- |
| `NavigationBar` | `floating`, `glass`, `showDivider`, `displayMode` (`"iconAndText" \| "iconOnly" \| "iconWithSelectedLabel"`), `floatingAlign` (`"start" \| "center" \| "end"`), `maxWidth`, `showTrailingAction`, `trailingAction` |
| `NavigationBarItem` | `label`, `icon`, `selected`, `disabled`, `badge`, `onPress` |
| `NavigationRail` | `width` (`250`), `collapsedWidth` (`80`), `collapsed`, `glass`, `header`, `footer` |
| `NavigationRailItem` | `label`, `icon`, `selected`, `disabled`, `badge`, `onPress` |
| `TopNavigationCapsule` | `leading`, `children` (`NavigationRailItem`) |

### `NavStack`, `TabDeck`, `TabRow` & `BreadcrumbBar`

| Component | Key Props & Events |
| :--- | :--- |
| `NavStack` | `open`, `transitionStyle` (`"miuix" \| "aosp" \| "expansion"`), `enableCornerClip`, `enableDim`, `blockInputDuringTransition`, `enableSwipeBack`, `base`, `onSwipeBack`, `onExitComplete` |
| `TabDeck` / `TabPane` | `TabDeck`: `active`, `snap`, `userScroll`, `gestureMode` (`"default" \| "crossAxis"`), `onChange({ value })`; `TabPane`: `value`, `swipeable` |
| `TabRow` / `Tab` | `TabRow`: `value`, `contour`, `variant` (`"default" \| "contour" \| "glass" \| "glassNeutral" \| "glassSegmented"`), `scrollable`, `onChange({ value })`; `Tab`: `value`, `disabled` |
| `BreadcrumbBar` | `items` (`{ label, path? }[]`), `highlightIndex`, `variant` (`"capsule" \| "plain"`), `disabled`, `fadingEdgeLength` (`20` default), `onSelect({ index, path })` |
