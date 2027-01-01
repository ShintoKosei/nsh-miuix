# 快速开始

`nsh-miuix` 将小米 HyperOS 4 / Miuix 设计语言 1:1 引入 **[Native Shell (NSH) 0.12](https://nsh.dev)**。全部组件均由纯安全 Rust（`unsafe_code = "forbid"`）一次性编写，并通过 `#[native_module("nsh-miuix")]` 同时暴露给 **TSX** 与 **纯 Rust** 应用。

- **支持平台**：**Windows**（Win32 / Direct2D）· **Linux**（GTK 4）· **macOS**（AppKit `arm64` & `x86_64`）· **iOS**（`arm64`）· **Android**（`arm64-v8a` / `armeabi-v7a` / `x86_64`）· **Web**（`wasm32` 静态站点）
- **工具链基线**：Rust `1.97+`，`nsh 0.12.0+`

## 1. 安装 Native Shell CLI

::: code-group

```sh [macOS / Linux]
curl -fsSL https://nsh.dev/install.sh | sh
```

```powershell [Windows (PowerShell)]
irm https://nsh.dev/install.ps1 | iex
```

:::

验证安装结果：

```sh
nsh --version
# nsh 0.12.0+
```

## 2. 将 `nsh-miuix` 添加到应用

::: code-group

```sh [TSX 应用（crates.io / GitHub）]
# 首选（crates.io 正式源）
nsh add nsh-miuix

# 或直接从 GitHub Git 源安装
nsh add github:ShintoKosei/nsh-miuix

# 或从本地检出目录添加
nsh add --path ../nsh-miuix
```

```toml [纯 Rust 应用 (Cargo.toml)]
[dependencies]
nsh-core = "0.12.0"
nsh-base = { version = "0.12.0", default-features = false }
nsh-miuix = "0.4"
# 或使用 Git 源：
# nsh-miuix = { git = "https://github.com/ShintoKosei/nsh-miuix" }
```

:::

### 配置 `nsh.json` 与 `tsconfig.json`

根 `<ThemeScope surface>` 会自动将 Miuix 语义令牌同步到 NSH 全局令牌（`set_tokens`），因此 Tailwind 工具类（`bg-background`、`text-foreground`、`border-border`）无需额外 `theme.json` 即可解析为一致的 Miuix 亮/暗语义色板。如需静态 `theme.json` 覆盖，可将 `themes/default.json` 复制到应用仓库并在 `nsh.json` 中设置 `"theme": "./theme.json"`：

::: code-group

```json [nsh.json]
{
  "name": "My Miuix App",
  "id": "com.example.miuixapp",
  "version": "0.1.0",
  "icon": "./assets/icon.png",
  "dependencies": {
    "nsh-miuix": "0.4"
  }
}
```

```json [tsconfig.json]
{
  "extends": "./.nsh/tsconfig.json",
  "include": ["**/*.ts", "**/*.tsx"]
}
```

:::

## 3. 最小完整应用示例（TSX & Rust）

在应用根节点包裹 `ThemeScope`（开启 `surface`）与 `Scaffold`：

::: code-group

```tsx [App.tsx (TSX)]
import { mount, signal, View } from "nsh";
import {
  Button,
  Card,
  Scaffold,
  ScrollArea,
  ScrollSync,
  SmallTitle,
  SwitchPreference,
  ThemeScope,
  TopAppBar,
} from "nsh-miuix";

export default function App() {
  const monet = signal(false);
  const notifications = signal(true);

  return (
    <ThemeScope class="w-full h-full flex-1 flex-col" monetEnabled={monet()} surface>
      <Scaffold>
        <ScrollSync>
          <TopAppBar title="设置" glass progressiveBlur />
          <ScrollArea topInset={56} bottomInset={24}>
            <View class="px-[12px] pb-[24px] flex-col gap-[12px]">
              <SmallTitle text="偏好设置" />
              <Card>
                <SwitchPreference
                  title="莫奈动态取色"
                  summary="实时派生 53 项 HCT 语义色彩令牌"
                  checked={monet()}
                  onChange={(e) => monet.set(e.checked)}
                />
                <SwitchPreference
                  title="推送通知"
                  checked={notifications()}
                  onChange={(e) => notifications.set(e.checked)}
                />
              </Card>
              <Button variant="primary" onPress={() => monet.update((v) => !v)}>
                切换动态色板
              </Button>
            </View>
          </ScrollArea>
        </ScrollSync>
      </Scaffold>
    </ThemeScope>
  );
}

mount(App);
```

```rust [src/main.rs (纯 Rust)]
use nsh_core::prelude::*;
use nsh_miuix::*;

#[component]
pub fn App() -> impl IntoElement {
    let monet = signal(false);

    theme_scope()
        .monet_enabled(move || monet.get())
        .surface(true)
        .child(
            scaffold().child(
                scroll_sync()
                    .child(top_app_bar().title("设置").glass(true))
                    .child(
                        scroll_area().top_inset(56.0).child(
                            view()
                                .px(px(12.0))
                                .gap(px(12.0))
                                .flex_col()
                                .child(small_title().text("偏好设置"))
                                .child(
                                    card().child(
                                        switch_preference()
                                            .title("莫奈动态取色")
                                            .checked(move || monet.get())
                                            .on_change(move |next| monet.set(*next)),
                                    ),
                                )
                                .child(
                                    button()
                                        .variant(ButtonVariant::Primary)
                                        .on_press(move || monet.set(!monet.get()))
                                        .child("切换动态色板"),
                                ),
                        ),
                    ),
            ),
        )
}
```

:::

## 4. 类型检查、测试与运行

```sh
nsh check                 # TypeScript 7 + Cargo 联合静态检查
nsh test -v               # 无头集成与布局测试
nsh run --target windows  # 热重载原生运行（windows / macos / linux / web）
```

继续阅读 [全平台构建与分发](./multiplatform) 或浏览 [组件总览](/zh_CN/components/)。
