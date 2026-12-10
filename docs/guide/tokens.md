# Design Tokens

Every visual property in `nsh-miuix` is driven by design tokens declared in Rust via `tokens!` and mirrored into `themes/default.json` ([view on GitHub](https://github.com/ShintoKosei/nsh-miuix/blob/main/themes/default.json)). Components never contain hardcoded color literals.

## Resolution Order

When a component reads a token through `nsh_miuix::theme()`, the first matching source wins:

1. **Enclosing `ThemeScope` / `provide_theme_scope`** (innermost scope wins; supports forced `appearance="light" | "dark"` and Monet HCT derivation).
2. **Host app theme** (`nsh.json` `"theme"` file or runtime `setTheme(...)`).
3. **Miuix derived default** (evaluated through the same resolution order, so overriding `primary` or `radius` in a scope cascades to derived component tokens such as `button-primary`, `slider-active`, `card-radius`, and `ring`).

> Unmodified `nsh-base` neutral defaults are automatically superseded by Miuix defaults, so pure Rust apps and `Headless` tests render authentic Miuix styling even without loading a theme JSON.

## Alpha Color Rule

All translucent color tokens use CSS `rgba(r, g, b, a)` rather than Kotlin `0xAARRGGBB` or 8-digit hex strings. `tests/tokens.rs` enforces this across `themes/default.json`.

## Tier 1: Seed Tokens

| Token | Default | Scales |
| :--- | :--- | :--- |
| `radius` | `16px` | `radius-xs/sm/md/lg/xl`, `card-radius`, `button-radius`, `dialog-radius`, `glass-popup-radius` |
| `spacing` | `4px` | Card/preference paddings and gaps (density control) |
| `font-size` | `16px` | `font-size-xs/sm/md/lg`, `icon-size-xs/sm/md/lg` |
| `control-height` | `42px` | Pointer control heights (`xs`/`sm`/`md`/`lg`) |
| `control-height-touch` | `48px` | Touch control heights (`xs`/`sm`/`md`/`lg`) |
| `duration` | `180` (ms) | `duration-fast`, `duration-slow` |

## Tier 2: Core Miuix Semantic & OS4 Glass Colors (Light / Dark)

| Token | Light | Dark | Role |
| :--- | :--- | :--- | :--- |
| `primary` | `#3482ff` | `#277af7` | Primary buttons, Switch on, Slider active, focus ring |
| `on-primary` | `#ffffff` | `#ffffff` | Text/icons on `primary` |
| `surface` (`background`) | `#f7f7f7` | `#000000` | Page canvas (`Surface`) |
| `on-surface` (`foreground`) | `#000000` | `#f2f2f2` | Primary page text |
| `surface-container` (`card`) | `#ffffff` | `#242424` | Grouped `Card`, `Dialog`, `BottomSheet`, `DropdownMenu` |
| `on-surface-container` | `#000000` | `rgba(255, 255, 255, 0.9)` | Primary text inside cards & dialogs |
| `surface-container-high` (`muted`) | `#f0f0f0` | `#292929` | `TextField` fill, `TabRow` track, hover wash |
| `on-surface-variant-summary` | `rgba(0, 0, 0, 0.6)` | `rgba(255, 255, 255, 0.5)` | Preference summaries, `SmallTitle`, placeholders |
| `on-surface-variant-actions` | `rgba(0, 0, 0, 0.4)` | `rgba(255, 255, 255, 0.4)` | Trailing preference values and chevrons |
| `error` (`destructive`) | `#e94634` | `#f12522` | Destructive actions, errors, error snackbars |
| `success` | `#18a058` | `#27c26c` | Success snackbars |
| `outline` (`border`) | `#d9d9d9` | `#404040` | Borders, checkboxes, menu strokes |
| `divider-line` | `#e0e0e0` | `#393939` | `HorizontalDivider`, `DropdownMenuSeparator` |
| `window-dimming` (`overlay`) | `rgba(0, 0, 0, 0.3)` | `rgba(0, 0, 0, 0.6)` | Modal & sheet backdrops |
| `slider-background` | `rgba(0, 0, 0, 0.06)` | `rgba(255, 255, 255, 0.15)` | HyperOS thick-capsule slider rail |
| `glass-popup-background` | `rgba(255, 255, 255, 0.68)` | `rgba(44, 44, 46, 0.72)` | OS4 frosted popup & dropdown body |
| `glass-nav-bar-background` | `rgba(255, 255, 255, 0.74)` | `rgba(38, 38, 40, 0.78)` | Floating `GlassNavigationBar` & `GlassNavigationRail` |
| `glass-edge-stroke` | `rgba(255, 255, 255, 0.76)` | `rgba(255, 255, 255, 0.18)` | OS4 directional specular highlight rim |

## Using & Regenerating `themes/default.json`

Mount `themes/default.json` in your app's `nsh.json` so Tailwind utilities (`bg-background`, `text-muted-foreground`, `border-border`) share the exact Miuix palette:

```json
{
  "theme": "./themes/default.json"
}
```

When adding or changing tokens in Rust, regenerate `themes/default.json`:

```sh
NSH_MIUIX_WRITE=1 cargo test --test tokens
```
