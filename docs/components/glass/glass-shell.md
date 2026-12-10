# Glass Shell & Overlays

Authentic HyperOS 4 translucent glass architecture: a single-container cross-space morphing `GlassNavigationRail` (expanded left floating sidebar ⇄ collapsed centered top capsule), floating `GlassSearchOverlay`, and OS4 `glass` mode across top bars, bottom bars, toolbars, FABs, and anchored popups.

Includes: `GlassNavigationRail`, `GlassSearchOverlay`, and OS4 `glass` mode controls.

## Usage Example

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
            { id: "home", label: "Home", icon: "HomeScreen" },
            { id: "icons", label: "Icons", icon: "App", badgeText: "580" },
            { id: "settings", label: "Settings", icon: "Tune" },
          ]}
          secondaryItems={[
            { id: "glass", label: "Glass", icon: "Sparkles", badgeDot: true },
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
              accessibilityLabel="Search"
              onPress={() => searchOpen.set(true)}
            />
          }
        />
        <ScrollArea topInset={102} bottomInset={24}>
          <View class="px-[12px]">
            <Card padded>Page content glides smoothly behind the frosted sidebar.</Card>
          </View>
        </ScrollArea>
      </ScrollSync>

      <GlassSearchOverlay
        open={searchOpen()}
        value={query()}
        placeholder="Search components"
        showResults={query().length > 0}
        onChange={(e) => query.set(e.value)}
        onOpenChange={(e) => searchOpen.set(e.open)}
      >
        <Card padded>Search results for "{query()}"</Card>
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
                    label: "Home".into(),
                    icon: Some("HomeScreen".into()),
                    badge_text: None,
                    badge_dot: false,
                },
                GlassNavItem {
                    id: "settings".into(),
                    label: "Settings".into(),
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

## API Reference

### `GlassNavigationRail`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `expanded` | `boolean` | `true` | `true` = expanded left floating sidebar; `false` = collapsed centered top glass capsule. |
| `visible` | `boolean` | `true` | Overall visibility (set `false` on compact viewports where `NavigationBar` takes over). |
| `active` | `string` | `""` | Active destination `id` matching `items` or `secondaryItems`. |
| `items` / `secondaryItems` | `GlassNavItem[]` | `[]` | Primary & divider-separated secondary items (`{ id, label, icon?, badgeText?, badgeDot? }`). |
| `showBadges` | `boolean` | `false` | Toggles item badge pills and dots. |
| `expandedWidth` | `number` | `250` | Sidebar width in points when expanded. |
| **Events** | `onSelect({ id })`, `onExpandedChange({ expanded })` | — | Destination activation and integrated sidebar/capsule toggle callbacks. |

### `GlassSearchOverlay`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `open` | `boolean` | `false` | Animated `Presence` visibility of the frosted search overlay. |
| `value` / `placeholder` | `string` | `""` / `"Search"` | Query string and floating pill placeholder. |
| `showResults` | `boolean` | `false` | Reveals the frosted results card when `true`; keeps underlying content softly visible when `false`. |
| **Events** | `onChange({ value })`, `onOpenChange({ open })` | — | Query edit and overlay dismissal callbacks (`×`, `Escape`, or empty backdrop tap). |

### OS4 `glass` Mode Across Controls

Switch `ThemeScope.themeStyle` between `"os4"` (default) and `"os3"`, or opt individual controls into OS4 frosted materials:

- `TopAppBar`: `glass` + `progressiveBlur` (automatic glass fade-in on child `IconButton`s on scroll).
- `NavigationBar`: `floating` + `glass` with dual-edge liquid drag-scrubbing and lockstep `showTrailingAction`.
- `FloatingToolbar` & `FloatingActionButton`: `glass` frosted capsule / `56px` glass circular FAB.
- `DropdownMenu`, `DropdownPreference`, `SpinnerPreference`: unified `GlassTransformPopup` bounds morph + element-own Gaussian blur.
