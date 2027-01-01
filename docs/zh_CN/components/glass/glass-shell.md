# OS4 毛玻璃导航与搜索

原生 HyperOS 4 半透明玻璃交互外壳：单容器跨空间一体形变导航 `GlassNavigationRail`（展开态左侧悬浮毛玻璃侧栏 ⇄ 收起态顶部居中悬浮胶囊）、悬浮 `GlassSearchOverlay`，以及贯穿顶栏、底栏、工具栏、FAB 与弹窗的 OS4 `glass` 材质模式。

包含组件：`GlassNavigationRail`、`GlassActionBar`、`GlassSearchOverlay` 及 OS4 `glass` 控件家族。

## 使用示例

::: code-group

```tsx [TSX]
import { signal, View } from "nsh";
import {
  Card,
  GlassNavigationRail,
  GlassSearchOverlay,
  IconButton,
  Scaffold,
  ScrollArea,
  ScrollSync,
  TopAppBar,
} from "nsh-miuix";

export function GlassShellDemo() {
  const expanded = signal(true);
  const active = signal("home");
  const searchOpen = signal(false);
  const query = signal("");

  return (
    <Scaffold
      glassRail={
        <GlassNavigationRail
          expanded={expanded()}
          visible
          active={active()}
          items={[
            { id: "home", label: "首页", icon: "HomeScreen" },
            { id: "icons", label: "图标", icon: "App", badgeText: "920" },
            { id: "settings", label: "设置", icon: "Tune" },
          ]}
          secondaryItems={[
            { id: "glass", label: "毛玻璃", icon: "Sparkles", badgeDot: true },
          ]}
          showBadges
          onSelect={(e) => active.set(e.id)}
          onExpandedChange={(e) => expanded.set(e.expanded)}
        />
      }
    >
      <ScrollSync>
        <TopAppBar
          title="HyperOS 4"
          large
          glass
          progressiveBlur
          hideTitle={!expanded()}
          actions={
            <IconButton
              icon="Search"
              glass
              accessibilityLabel="搜索"
              onPress={() => searchOpen.set(true)}
            />
          }
        />
        <ScrollArea topInset={102} bottomInset={24}>
          <View class="px-[12px]">
            <Card padded>页面内容在悬浮毛玻璃侧栏后方顺滑穿梭。</Card>
          </View>
        </ScrollArea>
      </ScrollSync>

      <GlassSearchOverlay
        open={searchOpen()}
        value={query()}
        placeholder="搜索组件"
        showResults={query().length > 0}
        onChange={(e) => query.set(e.value)}
        onOpenChange={(e) => searchOpen.set(e.open)}
      >
        <Card padded>「{query()}」的搜索结果</Card>
      </GlassSearchOverlay>
    </Scaffold>
  );
}
```

```rust [Rust]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn GlassShellDemo() -> impl IntoElement {
    let expanded = signal(true);
    let active = signal(SharedString::from("home"));

    scaffold().glass_rail(
        glass_navigation_rail()
            .expanded(move || expanded.get())
            .visible(true)
            .active(move || active.get())
            .items(vec![
                GlassNavItem {
                    id: "home".into(),
                    label: "首页".into(),
                    icon: Some("HomeScreen".into()),
                    badge_text: None,
                    badge_dot: false,
                },
                GlassNavItem {
                    id: "settings".into(),
                    label: "设置".into(),
                    icon: Some("Tune".into()),
                    badge_text: None,
                    badge_dot: false,
                },
            ])
            .on_select(move |id: &SharedString| active.set(id.clone()))
            .on_expanded_change(move |v| expanded.set(*v)),
    )
}
```

:::

## API 速查表

### `GlassNavigationRail`

| 属性 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `expanded` | `boolean` | `true` | `true` 为左侧展开悬浮侧栏；`false` 一体形变为顶部居中毛玻璃胶囊。 |
| `visible` | `boolean` | `true` | 控制整体显隐（窄屏切换到底部 `NavigationBar` 时置为 `false`）。 |
| `active` | `string` | `""` | 当前激活导航项 `id`（匹配 `items` 或 `secondaryItems`）。 |
| `items` / `secondaryItems` | `GlassNavItem[]` | `[]` | 主导航列表与分割线下方的次级导航列表（`{ id, label, icon?, badgeText?, badgeDot? }`）。 |
| `showBadges` | `boolean` | `false` | 控制角标文字与红点的显示。 |
| `expandedWidth` | `number` | `250` | 展开态左侧栏宽度（点）。 |
| **事件** | `onSelect({ id })`、`onExpandedChange({ expanded })` | — | 导航项点击与内置侧栏/胶囊折叠切换回调。 |

### `GlassActionBar`

居中悬浮毛玻璃操作胶囊（对齐 `compose-miuix-ui/miuix` `v0.9.5-rc08`），内置 `Presence` 淡入淡出、位移与元素自身高斯模糊过渡。

| 属性 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `items` | `GlassActionBarItem[]` | `[]` | 操作项列表（`{ label?, icon?, contentDescription?, disabled? }`）。 |
| `visible` | `boolean` | `true` | 控制操作栏动效显隐，并直接绑定 `pointerEvents` 防穿透。 |
| `enterDelayMs` | `number` | `0` | 入场延迟（毫秒），与底部 `NavigationBar` 切换时可设为 `100`。 |
| `height` | `number` | `54` | 胶囊高度（点，`GLASS_NAV_BAR_HEIGHT`）。 |
| `maxWidth` | `number` | — | 可选最大胶囊宽度（点）。 |
| `glass` | `boolean` | `true` | 开启 OS4 毛玻璃材质与高光内描边。 |
| **事件** | `onAction({ index })` | — | 点击可用操作项时触发。 |

### `GlassSearchOverlay`

| 属性 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `open` | `boolean` | `false` | 控制毛玻璃搜索浮层的 `Presence` 动效显隐。 |
| `value` / `placeholder` | `string` | `""` / `"Search"` | 搜索关键词与占位文本。 |
| `showResults` | `boolean` | `false` | `true` 时展开毛玻璃搜索结果卡片；`false` 时保持底层页面柔和透出。 |
| **事件** | `onChange({ value })`、`onOpenChange({ open })` | — | 输入变化与浮层关闭回调（支持 `×`、`Escape` 或点击空白背景）。 |

### OS4 `glass` 模式覆盖范围

可通过 `ThemeScope.themeStyle` 在 `"os4"`（默认）与 `"os3"` 之间全局切换，也可在单个控件上开启毛玻璃效果：

- `TopAppBar`：`glass` + `progressiveBlur`（滚动时子级 `IconButton` 自动显现毛玻璃圆形胶囊），新增 `showAlternateButtons`、`alternateNavigation`、`alternateActions` 支持操作模式平滑交叉切换。
- `NavigationBar`：`floating` + `glass`，支持双边缘液态拖拽滑块、联动 `showTrailingAction` 以及 `capsuleMaxWidth`（仅约束主导航胶囊宽度，不含 `trailingAction`）。
- `NumberPicker`：默认行高对齐上游为 `42px`（可通过 `itemHeight` 自定义）。
- `FloatingToolbar` 与 `FloatingActionButton`：`glass` 悬浮毛玻璃工具栏与 `56px` 毛玻璃圆形 FAB。
- `DropdownMenu`、`DropdownPreference`、`SpinnerPreference`：共享原生 `GlassTransformPopup` 边界形变与元素自身高斯模糊。
