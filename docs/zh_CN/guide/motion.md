# 物理弹簧动效与光学模糊

`nsh-miuix` 将全部动效基础设施统一沉淀于 `src/foundation/motion.rs`，与官方 `compose-miuix-ui/miuix` 的弹簧物理参数、元素自身高斯模糊及滚动阻尼保持 1:1 对齐。

## Folme 与 Compose 闭式物理弹簧

上游 Miuix 的两套弹簧定义均精确解析换算为 NSH 原生 `Spring`，在中途打断或快速反向切换时完整保留瞬时位置与速度：

- **Folme 弹簧（`folme_spring(damping_ratio, response_sec)`）**：
  `ω = 2π / r`，`k = ω²`，`c = 2 · d · ω`，直接映射至 `Spring::new(response_sec * 1000.0).damping_ratio(damping_ratio)`。
- **Compose 弹簧（`compose_spring(damping_ratio, stiffness)`）**：
  直接映射至 `Spring::from_stiffness(stiffness).damping_ratio(damping_ratio)`。

### 核心 `MotionTokens` 参数速查

| 交互场景 | 上游物理参数 | 对应辅助函数 |
| :--- | :--- | :--- |
| `NavStack` 推入 / 返回 | `folme(0.96, 0.34)` / `folme(0.98, 0.30)` | `nav_push()`、`nav_pop()` |
| `TabDeck` 横向切页 | `spring(0.90, 322.2)` | `tab_page()` |
| `GlassNavigationBar` 液态胶囊 | 前缘 `folme(0.70, 0.40)` · 后缘 `folme(0.75, 0.50)` | `glass_indicator_lead()`、`glass_indicator_trail()` |
| `Switch` 滑块 / 按压膨胀 | `folme(0.60, 0.346)` / `spring(0.60, 987.0)` | `switch_thumb()`、`switch_thumb_scale()` |
| `Slider` 拖拽跟随 / 磁吸落点 | `spring(0.90, 1755.0)` / `spring(0.96, 322.0)` | `slider_drag()`、`slider_settle()` |
| `Card` Sink / Tilt 按压反馈 | `spring(0.80, 600.0)` / `spring(0.60, 400.0)` | `press_sink()`、`press_tilt()` |
| `GlassDropdownPopup` 弧线开合 | `folme(0.80, 0.35)` / `folme(0.80, 0.22)` | `popup_arc_open()`、`popup_arc_close()` |
| `GlassTransformPopup` 锚点形变 | `folme(0.80, 0.40)` / `folme(0.80, 0.28)` | `popup_transform_open()`、`popup_transform_close()` |
| `OverScroll` 越界弹性回弹 | `spring(1.0, 246.74)`（`T = 0.4s`） | `overscroll_return()` |

## 真实元素自身高斯模糊

锚点浮层（`DropdownMenu`、`DropdownPreference` 与弹窗模式 `SpinnerPreference`）共享统一的原生 `GlassTransformPopup` 实现：

- 面板边界与圆角从触发控件原生连续展开（`clip bounds` 生长形变，绝不使用僵硬的整盒等比 `scale`）。
- 仅在 `200ms–350ms` 过渡窗口内驱动原生 GPU 元素自身高斯模糊（`Styled::blur(px(r))`），静止后立即停帧并移除滤镜（静止零开销，严禁使用顶层透明 `backdrop_blur` 蒙版伪造残影）。
- 所有浮层通过 `Presence` 保持挂载直至退场动画完全结束，避免瞬间闪断。

## `ScrollArea` 动态滚动条与零桥接 `ScrollSync`

- **`SlideAndFade` 动态滚动条**：静止时纤细收敛、悬停/拖拽时平滑加宽并在停滚后淡出；内容未超出视口时自动隐藏。
- **弹性 `OverScroll` 与桌面手势滚动**：内置垂直边界阻尼（`overscroll_damped`）、平滑桌面滚轮滑行，以及通过 `ThemeScope.enableGestureScroll` 全局开启的鼠标拖拽滚动与惯性甩动。
- **零桥接 `ScrollSync`**：将 `TopAppBar` 与同级 `ScrollArea` 在 Rust UI 线程内直接联动，滚动过程零 TSX 重渲染。

## 减弱动态效果与离屏零唤醒

- 所有动效均响应系统 `reduce_motion()` 设置，开启减弱动态效果时平滑折叠为瞬时切换。
- 持续型动效（`BgEffectSurface`、`ProgressIndicator`、旋转 `Icon`）自动订阅 `NavStack` / `TabPane` 注入的 `PageActiveContext`，页面切至后台或被二级页遮挡后立即挂起帧驱动，实现零后台 GPU/CPU 消耗。
