# 设计令牌 (Design Tokens)

`nsh-miuix` 中的所有视觉属性均由 Rust 宏 `tokens!` 声明，并自动同步生成 `themes/default.json`（[在 GitHub 查看](https://github.com/ShintoKosei/nsh-miuix/blob/main/themes/default.json)）。组件代码中**严禁出现任何硬编码颜色字面量**。

## 解析优先级

组件通过 `nsh_miuix::theme()` 读取令牌时，按以下顺序命中即生效：

1. **外层 `ThemeScope` / `provide_theme_scope`**（最内层优先；支持强制 `appearance="light" | "dark"` 与莫奈 HCT 派生）。
2. **宿主应用主题**（`nsh.json` 的 `"theme"` 文件或运行时 `setTheme(...)`）。
3. **Miuix 派生默认值**（沿同一优先级求值，因此在局部作用域覆写 `primary` 或 `radius` 会自动级联至 `button-primary`、`slider-active`、`card-radius` 与 `ring` 等组件级令牌）。

> 注：未修改的 `nsh-base` 默认中性值会自动被 Miuix 默认值接管，因此纯 Rust 应用与 `Headless` 测试即使不加载主题 JSON 也能呈现原汁原味的 Miuix 视觉风格。

## 透明色格式约束

所有半透明颜色令牌必须使用 CSS `rgba(r, g, b, a)` 格式，禁止 Kotlin `0xAARRGGBB` 或有歧义的 8 位十六进制色值。`tests/tokens.rs` 会在测试中自动校验整个 `themes/default.json`。

## 第一层：种子令牌（Seeds）

| 令牌名 | 默认值 | 级联派生范围 |
| :--- | :--- | :--- |
| `radius` | `16px` | `radius-xs/sm/md/lg/xl`、`card-radius`、`button-radius`、`dialog-radius`、`glass-popup-radius` |
| `spacing` | `4px` | 卡片/设置项内边距与间距（全局密度基线） |
| `font-size` | `16px` | `font-size-xs/sm/md/lg`、`icon-size-xs/sm/md/lg` |
| `control-height` | `42px` | 桌面指针控件高度（`xs`/`sm`/`md`/`lg`） |
| `control-height-touch` | `48px` | 触屏控件高度（`xs`/`sm`/`md`/`lg`） |
| `duration` | `180`（ms） | `duration-fast`、`duration-slow` |

## 第二层：核心语义与 OS4 玻璃色彩（浅色 / 深色）

| 令牌名 | 浅色模式 | 深色模式 | 用途 |
| :--- | :--- | :--- | :--- |
| `primary` | `#3482ff` | `#277af7` | 主按钮、开关开启态、滑块进度、聚焦光环 |
| `on-primary` | `#ffffff` | `#ffffff` | `primary` 表面上的文本与图标 |
| `surface`（`background`） | `#f7f7f7` | `#000000` | 页面底层画布（`Surface`） |
| `on-surface`（`foreground`） | `#000000` | `#f2f2f2` | 页面主要正文颜色 |
| `surface-container`（`card`） | `#ffffff` | `#242424` | 分组 `Card`、`Dialog`、`BottomSheet`、`DropdownMenu` |
| `on-surface-container` | `#000000` | `rgba(255, 255, 255, 0.9)` | 卡片与弹窗内部主文本 |
| `surface-container-high`（`muted`） | `#f0f0f0` | `#292929` | `TextField` 填充底色、`TabRow` 轨道、悬停背景 |
| `on-surface-variant-summary` | `rgba(0, 0, 0, 0.6)` | `rgba(255, 255, 255, 0.5)` | 设置项副标题、`SmallTitle`、占位提示文字 |
| `on-surface-variant-actions` | `rgba(0, 0, 0, 0.4)` | `rgba(255, 255, 255, 0.4)` | 设置项右侧值文案与箭头图标 |
| `error`（`destructive`） | `#e94634` | `#f12522` | 危险操作按钮、校验错误、错误提示条 |
| `success` | `#18a058` | `#27c26c` | 成功状态 Snackbar / Toaster |
| `outline`（`border`） | `#d9d9d9` | `#404040` | 边框、复选框描边、菜单外框 |
| `divider-line` | `#e0e0e0` | `#393939` | `HorizontalDivider`、`DropdownMenuSeparator` |
| `window-dimming`（`overlay`） | `rgba(0, 0, 0, 0.3)` | `rgba(0, 0, 0, 0.6)` | 模态对话框与底部抽屉遮罩层 |
| `slider-background` | `rgba(0, 0, 0, 0.06)` | `rgba(255, 255, 255, 0.15)` | HyperOS 厚胶囊滑块轨道背景 |
| `glass-popup-background` | `rgba(255, 255, 255, 0.68)` | `rgba(44, 44, 46, 0.72)` | OS4 毛玻璃弹窗与下拉菜单背景 |
| `glass-nav-bar-background` | `rgba(255, 255, 255, 0.74)` | `rgba(38, 38, 40, 0.78)` | 悬浮 `GlassNavigationBar` 与 `GlassNavigationRail` |
| `glass-edge-stroke` | `rgba(255, 255, 255, 0.76)` | `rgba(255, 255, 255, 0.18)` | OS4 斜向高光内描边 |

## 挂载与重新生成 `themes/default.json`

在应用 `nsh.json` 中挂载主题文件后，Tailwind 类名（`bg-background`、`text-muted-foreground`、`border-border`）会自动与 Miuix 调色板对齐：

```json
{
  "theme": "./themes/default.json"
}
```

在 Rust 中新增或修改令牌后，运行以下命令重新生成 `themes/default.json`：

```sh
NSH_MIUIX_WRITE=1 cargo test --test tokens
```
