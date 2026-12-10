# 可变图标与排版

`nsh-miuix` 在原生模块内部完整内置了 **580 枚官方 `miuix-icons-symbol` 可变字重矢量符号**，以及 **完整 4 字重简体中文 + 拉丁 `MiSans` WOFF2 字库**，确保在 Windows、Linux、macOS、iOS、Android 与 Web 六端呈现完全一致的字形与图标细节（零系统字体回退）。

## 580 枚官方可变字重图标（`Icon` & `Icons`）

`src/foundation/symbol_data.rs` 完整收录了官方 `compose-miuix-ui/miuix`（`miuix-icons-symbol`）全部 580 枚 PascalCase 符号的 Base91 TrueType 轮廓，并在 Rust 端直接解码为 `CanvasView` 矢量绘制指令（内置按 `(glyph, wght)` 分桶缓存）。

- **连续可变字重（`wght`）**：支持 `150.0` 到 `700.0` 连续调节（精确到整数刻度）。
- **语义预设（`IconWeight`）**：

| 预设名 | `wght` 数值 | 典型用途 |
| :--- | :---: | :--- |
| `"light"` | `250` | 纤细装饰图标 |
| `"normal"` | `305` | 轻量列表图标 |
| `"regular"` | `330` | Miuix 默认标准字重 |
| `"medium"` | `430` | 导航栏激活态与工具栏图标 |
| `"semibold"` | `500` | 强调型指示符号 |
| `"bold"` | `700` | 官方选中对勾与醒目标识 |

### 查询全局图标注册表（`Icons`）

`Icons` 由 Rust 单一数据源直接导出至 TSX 与 Rust，避免维护重复名单：

::: code-group

```tsx [TSX]
import { Icon, Icons } from "nsh-miuix";

const allNames: string[] = Icons.names();        // 580 枚按字母排序的官方图标名
const category: string = Icons.category("Tune"); // "Core" | "Content" | "Layout"

export function IconDemo() {
  return (
    <>
      <Icon name="HomeScreen" size="md" weight="medium" />
      <Icon name="Tune" pixelSize={28} wght={430} />
      <Icon name="Refresh" size="sm" spin />
    </>
  );
}
```

```rust [Rust]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn IconDemo() -> impl IntoElement {
    let names = Icons::names();
    let _count = names.len(); // 580

    view()
        .flex_row()
        .gap(px(12.0))
        .child(icon().name("HomeScreen").size(Size::Md).weight(IconWeight::Medium))
        .child(icon().name("Tune").pixel_size(28.0).wght(430.0))
        .child(icon().name("Refresh").size(Size::Sm).spin(true))
}
```

:::

## 内置完整 4 字重中文 `MiSans`

`src/lib.rs` 通过 `r.assets(assets!())` 随模块内置四款全量简中 + 拉丁 `MiSans` WOFF2 字库：

- `MiSans-Regular.woff2`（`400`）
- `MiSans-Medium.woff2`（`500`）
- `MiSans-Demibold.woff2`（`600`）
- `MiSans-Bold.woff2`（`700`）

所有文本与原生 `<Input>` 输入控件（`TextField`、`SearchBar`、`ColorPicker`、`ColorPalette`）统一使用 `"MiSans"`，跨平台字体渲染完全一致。

## 14 档 `MiuixText` 排版预设

`MiuixText` 与官方 `TextStyles.kt` 1:1 映射：

| `textType` | 默认字号 | 典型场景 |
| :--- | :---: | :--- |
| `"title1"` | `32px` | 展开态大标题 `TopAppBar` |
| `"title2"` | `24px` | 弹窗与页面主标题 |
| `"title3"` | `20px` | 吸顶态紧凑 `TopAppBar` 标题 |
| `"title4"` | `18px` | 卡片或子模块标题 |
| `"main"` | `17px` | 标准主要内容（默认） |
| `"button"` | `17px` | 按钮与主操作文案 |
| `"headline1"` | `17px` | 列表主标题 |
| `"paragraph"` | `16px` | 多行正文段落 |
| `"body1"` | `16px` | 设置项主标题 |
| `"headline2"` | `16px` | 次级列表标题 |
| `"body2"` | `14px` | 设置项副标题与说明文本 |
| `"subtitle"` | `14px`（粗体） | 分组 `SmallTitle` 与区段标题 |
| `"footnote1"` | `13px` | 辅助注释与提示 |
| `"footnote2"` | `11px` | 徽标、角标与时间戳 |
