# Component Index

`nsh-miuix` exports **50+ native HyperOS / Miuix components** from a single safe Rust `nshm` module (`#[native_module("nsh-miuix")]`). Every component is available with identical behavior, physics springs, and token styling in both **TSX** (`import { ... } from "nsh-miuix"`) and **Rust** (`use nsh_miuix::*`).

## Basic Components

| Group | Components | Link |
| :--- | :--- | :--- |
| **Shell & Navigation** | `Scaffold`, `TopAppBar`, `NavigationBar`, `NavigationBarItem`, `NavigationRail`, `NavigationRailItem`, `TopNavigationCapsule`, `NavStack`, `TabDeck`, `TabPane`, `TabRow`, `Tab`, `BreadcrumbBar` | [Shell & Navigation](/components/basic/shell) |
| **Actions & Buttons** | `Button`, `TextButton`, `IconButton`, `FloatingActionButton`, `FloatingToolbar` | [Actions & Buttons](/components/basic/actions) |
| **Inputs & Selection** | `Switch`, `Checkbox`, `RadioGroup`, `Radio`, `Slider`, `VerticalSlider`, `RangeSlider`, `NumberPicker`, `TextField`, `SearchBar`, `ColorPicker`, `ColorPalette` | [Inputs & Selection](/components/basic/inputs) |
| **Containers & Display** | `Surface`, `Card`, `Collapsible`, `ScrollArea`, `ScrollSync`, `MiuixText`, `SmallTitle`, `Badge`, `HorizontalDivider`, `VerticalDivider`, `Icon`, `Icons`, `AnimatedCheckmark` | [Containers & Display](/components/basic/display) |
| **Feedback & Overlays** | `Dialog`, `BottomSheet`, `Snackbar`, `Toaster`, `Tooltip`, `RichTooltip`, `ProgressIndicator`, `MorphOverlay`, `MorphTrigger` | [Feedback & Overlays](/components/basic/overlays) |

## Preferences & Menus

| Group | Components | Link |
| :--- | :--- | :--- |
| **Preference Rows** | `BasicComponent`, `ArrowPreference`, `SwitchPreference`, `CheckboxPreference`, `RadioButtonPreference`, `SliderPreference` | [Preference Rows](/components/extended/preferences) |
| **Dropdowns & Spinners** | `DropdownPreference`, `SpinnerPreference` | [Dropdowns & Spinners](/components/extended/dropdowns) |
| **Cascading Menus** | `DropdownMenu`, `DropdownMenuItem`, `DropdownMenuSeparator`, `DropdownMenuSub`, `DropdownMenuSubTrigger` | [Cascading Menus](/components/extended/menus) |

## OS4 Glass & Blur

| Group | Components | Link |
| :--- | :--- | :--- |
| **Glass Shell & Overlays** | `GlassNavigationRail`, `GlassSearchOverlay`, OS4 `glass` mode (`TopAppBar`, `NavigationBar`, `FloatingToolbar`, `FloatingActionButton`) | [Glass Shell & Overlays](/components/glass/glass-shell) |
| **Blur & Aurora Surfaces** | `BlurSurface`, `BgEffectSurface`, `BlurBlendLayer`, `EdgeStrokeSize` | [Blur & Aurora Surfaces](/components/glass/blur) |
