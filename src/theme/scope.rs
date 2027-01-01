//! Subtree theme scopes (`ThemeScope` and `provide_theme_scope`) for overriding
//! tokens or forcing light/dark appearance on part of a screen.

use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
};

use nsh_core::{
    JsonValue,
    element::{IntoProp, JsHost, JsIn, JsOwned, PropError, Reactive, TsTypes},
    prelude::*,
};

use super::{
    monet::MonetConfig,
    resolve::{Theme, parse_color},
    semantic::{ON_SURFACE, SURFACE},
};
use crate::foundation::{
    icon::provide_text_color,
    motion::{FrameDriver, SpringChannel, SpringSpec},
    typography::miuix_font_family,
};

/// Forced appearance for a [`ThemeScope`] subtree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum ThemeAppearance {
    /// Forces light appearance values.
    Light,
    /// Forces dark appearance values.
    Dark,
}

/// Visual generation style for popups and surfaces (`"os4"` frosted glass vs `"os3"` classic).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ThemeStyle {
    /// HyperOS 4 frosted glass popups (`backdrop_blur`, no dark dimming veil, primary-colored selected text + check).
    #[default]
    Os4,
    /// Classic OS3 opaque popups (dimmed backdrop, tinted selected row fill).
    Os3,
}

nsh_core::static_reactive!(ThemeStyle: ThemeStyle);

/// Parsed token overrides for a [`ThemeScope`] or [`provide_theme_scope`].
#[derive(Debug, Clone, Default)]
pub struct ScopeTokens(Arc<TokensInner>);

#[derive(Debug, Clone, Default)]
struct TokensInner {
    json: JsonValue,
    parsed: OnceLock<Arc<Scoped>>,
}

impl PartialEq for ScopeTokens {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.json == other.0.json
    }
}

impl ScopeTokens {
    /// Empty token overrides.
    pub fn new() -> Self {
        Self::of(JsonValue::Object(Default::default()))
    }

    fn of(json: JsonValue) -> Self {
        Self(Arc::new(TokensInner {
            json,
            parsed: OnceLock::new(),
        }))
    }

    /// Sets `name` to a CSS color, length, or numeric value.
    pub fn set(mut self, name: &str, value: impl Into<JsonValue>) -> Self {
        let inner = Arc::make_mut(&mut self.0);
        inner.parsed = OnceLock::new();
        if !inner.json.is_object() {
            inner.json = JsonValue::Object(Default::default());
        }
        if let JsonValue::Object(map) = &mut inner.json {
            map.insert(name.to_owned(), value.into());
        }
        self
    }

    /// Sets `name` to distinct light and dark CSS color strings.
    pub fn set_light_dark(self, name: &str, light: &str, dark: &str) -> Self {
        let mut pair = serde_json::Map::new();
        pair.insert("light".into(), light.into());
        pair.insert("dark".into(), dark.into());
        self.set(name, JsonValue::Object(pair))
    }

    fn parsed(&self) -> &Arc<Scoped> {
        self.0.parsed.get_or_init(|| {
            Arc::new(Scoped {
                layer: Arc::new(Layer::parse(&self.0.json)),
                parent: None,
                appearance: None,
                style: None,
                monet_enabled: false,
            })
        })
    }
}

impl JsValue for ScopeTokens {
    fn ts_type(_types: &mut TsTypes) -> String {
        "Record<string, string | number | { light: string; dark: string }>".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        JsonValue::from_js(value).map(Self::of)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.json.to_js(host)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Layer {
    colors: HashMap<Box<str>, AdaptiveColor>,
    numbers: HashMap<Box<str>, f32>,
}

impl Layer {
    fn parse(tokens: &JsonValue) -> Layer {
        let mut out = Layer::default();
        if let JsonValue::Object(map) = tokens {
            for (name, value) in map {
                match parse_value(value) {
                    Some(Value::Color(c)) => out.set_color(name, c),
                    Some(Value::Number(n)) => {
                        out.colors.remove(name.as_str());
                        out.numbers.insert(name.as_str().into(), n);
                    }
                    None => log::warn!(
                        "nsh-miuix: scope token `{name}`: {value} is not a color, length, or number; ignored"
                    ),
                }
            }
        } else if !tokens.is_null() {
            log::warn!("nsh-miuix: scope tokens must be an object; ignored");
        }
        out
    }

    pub(crate) fn set_color(&mut self, name: &str, color: AdaptiveColor) {
        self.numbers.remove(name);
        self.colors.insert(name.into(), color);
    }

    #[cfg(test)]
    pub(crate) fn get_color(&self, name: &str) -> Option<AdaptiveColor> {
        self.colors.get(name).copied()
    }

    pub(crate) fn merge_over(base: &Layer, top: &Layer) -> Layer {
        let mut out = base.clone();
        for (k, v) in &top.colors {
            out.numbers.remove(k);
            out.colors.insert(k.clone(), *v);
        }
        for (k, v) in &top.numbers {
            out.colors.remove(k);
            out.numbers.insert(k.clone(), *v);
        }
        out
    }

    fn is_empty(&self) -> bool {
        self.colors.is_empty() && self.numbers.is_empty()
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Scoped {
    layer: Arc<Layer>,
    parent: Option<Arc<Scoped>>,
    pub(crate) appearance: Option<ThemeAppearance>,
    pub(crate) style: Option<ThemeStyle>,
    pub(crate) monet_enabled: bool,
}

impl PartialEq for Scoped {
    fn eq(&self, other: &Self) -> bool {
        let same_parent = match (&self.parent, &other.parent) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b) || a == b,
            _ => false,
        };
        self.appearance == other.appearance
            && self.style == other.style
            && self.monet_enabled == other.monet_enabled
            && (Arc::ptr_eq(&self.layer, &other.layer) || self.layer == other.layer)
            && same_parent
    }
}

impl Scoped {
    fn chain(&self) -> impl Iterator<Item = &Scoped> {
        std::iter::successors(Some(self), |s| s.parent.as_deref())
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.chain().all(|s| s.layer.is_empty())
    }

    pub(crate) fn color(&self, name: &str) -> Option<AdaptiveColor> {
        self.chain().find_map(|s| {
            s.layer
                .colors
                .get(name)
                .map(|c| Some(*c))
                .or_else(|| s.layer.numbers.contains_key(name).then_some(None))
        })?
    }

    pub(crate) fn number(&self, name: &str) -> Option<f32> {
        self.chain().find_map(|s| {
            s.layer
                .numbers
                .get(name)
                .map(|n| Some(*n))
                .or_else(|| s.layer.colors.contains_key(name).then_some(None))
        })?
    }

    pub(crate) fn over_monet(
        parent: Option<Arc<Scoped>>,
        tokens: &ScopeTokens,
        monet: MonetConfig,
        appearance: Option<ThemeAppearance>,
        style: Option<ThemeStyle>,
    ) -> Arc<Scoped> {
        let own = tokens.parsed();
        let monet_layer = monet.build_layer();
        if monet_layer.is_none() && parent.is_none() && appearance.is_none() && style.is_none() {
            return own.clone();
        }
        let appearance = appearance.or_else(|| parent.as_ref().and_then(|p| p.appearance));
        let style = style.or_else(|| parent.as_ref().and_then(|p| p.style));
        let monet_enabled = monet.enabled || parent.as_ref().is_some_and(|p| p.monet_enabled);
        let layer = match monet_layer {
            Some(base) => {
                if own.layer.is_empty() {
                    Arc::new(base)
                } else {
                    Arc::new(Layer::merge_over(&base, &own.layer))
                }
            }
            None => own.layer.clone(),
        };
        Arc::new(Scoped {
            layer,
            parent,
            appearance,
            style,
            monet_enabled,
        })
    }

    pub(crate) fn over(
        parent: Option<Arc<Scoped>>,
        tokens: &ScopeTokens,
        appearance: Option<ThemeAppearance>,
        style: Option<ThemeStyle>,
    ) -> Arc<Scoped> {
        Self::over_monet(parent, tokens, MonetConfig::default(), appearance, style)
    }
}

enum Value {
    Color(AdaptiveColor),
    Number(f32),
}

fn parse_value(value: &JsonValue) -> Option<Value> {
    match value {
        JsonValue::Number(n) => n.as_f64().map(|n| Value::Number(n as f32)),
        JsonValue::String(s) => parse_color(s)
            .map(|c| Value::Color(c.into()))
            .or_else(|| parse_number(s).map(Value::Number)),
        JsonValue::Object(pair) => {
            let light = parse_color(pair.get("light")?.as_str()?)?;
            let dark = parse_color(pair.get("dark")?.as_str()?)?;
            Some(Value::Color(AdaptiveColor::new(light, dark)))
        }
        _ => None,
    }
}

fn parse_number(s: &str) -> Option<f32> {
    let s = s.trim();
    let (n, scale) = if let Some(n) = s.strip_suffix("rem") {
        (n, 16.0)
    } else if let Some(n) = s.strip_suffix("px") {
        (n, 1.0)
    } else if let Some(n) = s.strip_suffix("ms") {
        (n, 1.0)
    } else {
        (s, 1.0)
    };
    n.trim()
        .parse::<f32>()
        .ok()
        .filter(|n| n.is_finite())
        .map(|n| n * scale)
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ScopeContext(pub(crate) Memo<Arc<Scoped>>);

/// Decoupled OS3/OS4 visual-generation context so changing Monet / token overrides
/// or `global_scale` NEVER invalidates `Theme::is_os4()` subscribers (preventing
/// mid-exit popup teardown & app-wide `DropdownPreference` effect storms).
#[derive(Debug, Clone, Copy)]
pub(crate) struct StyleContext(pub(crate) Memo<ThemeStyle>);

/// Decoupled spring-animated global scale context (`Theme::scale_factor()`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct ScaleContext(pub(crate) Memo<f32>);

/// Settled global scale context that updates ONLY when a `Global Scale` spring finishes,
/// allowing hidden background `TabPane`s and covered `NavStack` base layers to freeze their
/// local [`ScaleContext`] during 60fps spring flights and eliminate background Taffy re-layouts.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ScaleSettledContext(pub(crate) Memo<f32>);

/// Captured theme scope handle that can be re-provided inside overlay portals.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CapturedScope {
    scope: Option<ScopeContext>,
    style: Option<StyleContext>,
    scale: Option<ScaleContext>,
    scale_settled: Option<ScaleSettledContext>,
}

/// Captures the active theme scope at the current component site.
pub(crate) fn capture_scope() -> CapturedScope {
    CapturedScope {
        scope: use_context::<ScopeContext>(),
        style: use_context::<StyleContext>(),
        scale: use_context::<ScaleContext>(),
        scale_settled: use_context::<ScaleSettledContext>(),
    }
}

impl CapturedScope {
    /// Re-provides the captured scope to descendant components inside an overlay.
    pub(crate) fn provide(self) {
        if let Some(scope) = self.scope {
            provide_context(scope);
        }
        if let Some(style) = self.style {
            provide_context(style);
        }
        if let Some(scale) = self.scale {
            provide_context(scale);
        }
        if let Some(settled) = self.scale_settled {
            provide_context(settled);
        }
    }
}

/// Provides a gated [`ScaleContext`] directly on an existing `#[component]` owner (zero wrapper
/// component so JS slots/children project untouched): follows live `Global Scale` spring frames
/// ONLY while `visible()` is `true`; while hidden/covered, subscribes solely to
/// [`ScaleSettledContext`] so covered `TabPane`s skip per-frame Taffy layout churn.
pub(crate) fn provide_gated_scale(visible: impl Fn() -> bool + 'static) {
    if let Some(parent_live) = use_context::<ScaleContext>() {
        let settled = use_context::<ScaleSettledContext>();
        let gated = computed(move || {
            if visible() {
                parent_live.0.get()
            } else if let Some(s) = settled {
                s.0.get()
            } else {
                parent_live.0.get_untracked()
            }
        });
        provide_context(ScaleContext(gated));
    }
}

fn viewport_bp_bucket(scale: f32) -> u8 {
    let logical_w = window().width.0 / scale.max(0.5);
    if logical_w >= 1200.0 {
        2
    } else if logical_w >= 840.0 {
        1
    } else if logical_w >= 600.0 {
        3
    } else {
        0
    }
}

fn provide_with(
    scope: impl Fn(Option<Arc<Scoped>>) -> Arc<Scoped> + 'static,
    style_prop: Option<Prop<Option<ThemeStyle>>>,
    scale_memo: Option<Memo<f32>>,
) -> Theme {
    let parent_scope = use_context::<ScopeContext>();
    let parent_style = use_context::<StyleContext>();
    let parent_scale = use_context::<ScaleContext>();
    let merged = computed(move || scope(parent_scope.and_then(|p| p.0.try_get())));
    provide_context(ScopeContext(merged));

    let style_memo = computed(move || {
        style_prop
            .and_then(|p| p.get())
            .or_else(|| parent_style.and_then(|p| p.0.try_get()))
            .unwrap_or(ThemeStyle::Os4)
    });
    provide_context(StyleContext(style_memo));

    let final_scale = match scale_memo {
        Some(m) => {
            provide_context(ScaleContext(m));
            Some(m)
        }
        None => parent_scale.map(|p| p.0),
    };

    Theme::of_contexts(merged, style_memo, final_scale)
}

/// Provides a scoped set of token overrides to descendant `nsh-miuix` components
/// without introducing an extra layout view.
pub fn provide_theme_scope<M>(tokens: impl IntoProp<ScopeTokens, M>) -> Theme {
    provide_theme_scope_with(tokens, Reactive::Static(None))
}

/// Provides scoped token overrides and an optional forced light/dark appearance.
pub fn provide_theme_scope_with<M, N>(
    tokens: impl IntoProp<ScopeTokens, M>,
    appearance: impl IntoProp<Option<ThemeAppearance>, N>,
) -> Theme {
    let tokens = tokens.into_prop();
    let appearance = appearance.into_prop();
    provide_with(
        move |parent| Scoped::over(parent, &tokens.get(), appearance.get(), None),
        None,
        None,
    )
}

/// Provides scoped token overrides, forced appearance, and OS3/OS4 style.
pub fn provide_theme_scope_full<M, N, S>(
    tokens: impl IntoProp<ScopeTokens, M>,
    appearance: impl IntoProp<Option<ThemeAppearance>, N>,
    style: impl IntoProp<Option<ThemeStyle>, S>,
) -> Theme {
    let tokens = tokens.into_prop();
    let appearance = appearance.into_prop();
    let style = style.into_prop();
    let style_for_scope = style.clone();
    provide_with(
        move |parent| {
            Scoped::over(
                parent,
                &tokens.get(),
                appearance.get(),
                style_for_scope.get(),
            )
        },
        Some(style.into()),
        None,
    )
}

/// Events emitted by [`ThemeScope`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ThemeScopeEvent {
    /// Emitted on each animated spring frame when `globalScale` transitions, allowing
    /// responsive containers to sync logical viewport breakpoints (`window_px / scale`).
    #[args(scale)]
    ScaleFrame(f32),
}

/// The props of [`ThemeScope`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThemeScopeProps {
    /// Token overrides for `nsh-miuix` components inside this subtree, keyed by
    /// kebab-case token name (e.g. `{ primary: "#ff6700", radius: "12px" }`).
    #[prop(default)]
    pub tokens: Prop<ScopeTokens>,
    /// Forces `"light"` or `"dark"` appearance for `nsh-miuix` components inside.
    pub appearance: Prop<Option<ThemeAppearance>>,
    /// Visual style generation (`"os4"` frosted glass by default, or `"os3"` classic).
    pub theme_style: Prop<Option<ThemeStyle>>,
    /// Enables Monet dynamic HCT palette derivation over all 53 semantic tokens.
    #[prop(default)]
    pub monet_enabled: Prop<bool>,
    /// Key color seed index (`0=Default, 1=Blue, 2=Green, 3=Purple, 4=Yellow, 5=Orange, 6=Pink, 7=Teal`).
    #[prop(default)]
    pub monet_key_color: Prop<i32>,
    /// Monet palette style (`0=TonalSpot..9=Cmf`).
    #[prop(default)]
    pub monet_palette_style: Prop<i32>,
    /// Monet color specification (`0=Spec2021, 1=Spec2025, 2=Spec2026`).
    #[prop(default)]
    pub monet_color_spec: Prop<i32>,
    /// Target global UI density scale (`0.8..=1.1`, default `1.0`), spring-animated smoothly on change.
    #[prop(default = 1.0)]
    pub global_scale: Prop<f32>,
    /// Enables boundary haptic feedback on descendant [`crate::ScrollArea`] instances (`true` default).
    #[prop(default = true)]
    pub enable_scroll_end_haptic: Prop<bool>,
    /// Enables pointer/mouse drag-to-scroll simulation with elastic overscroll and momentum fling
    /// on descendant [`crate::ScrollArea`] instances (`false` default).
    #[prop(default)]
    pub enable_gesture_scroll: Prop<bool>,
    /// When `true`, paints this scope's Miuix `surface` background and `on-surface` text color.
    #[prop(default)]
    pub surface: Prop<bool>,
    /// Child content rendered inside the theme scope.
    pub children: Prop<Children>,
}

/// Overrides Miuix tokens, Monet dynamic palette, spring-animated global scale,
/// and/or forced light/dark appearance for descendant `nsh-miuix` components.
#[component]
pub fn ThemeScope(props: ThemeScopeProps, cx: Scope<ThemeScopeEvent>) -> impl IntoElement {
    let tokens = props.tokens;
    let appearance = props.appearance;
    let theme_style = props.theme_style;
    let monet_enabled = props.monet_enabled;
    let monet_key_color = props.monet_key_color;
    let monet_palette_style = props.monet_palette_style;
    let monet_color_spec = props.monet_color_spec;
    let global_scale = props.global_scale;
    provide_context(crate::components::scroll_area::ScrollEndHapticContext(
        props.enable_scroll_end_haptic,
    ));
    provide_context(crate::components::scroll_area::GestureScrollContext(
        props.enable_gesture_scroll,
    ));
    if use_context::<crate::components::nav_transition::HorizontalControlLock>().is_none() {
        provide_context(crate::components::nav_transition::HorizontalControlLock::new());
    }

    let init_scale = global_scale.get_untracked().clamp(0.5, 2.0);
    let animated_scale = signal(init_scale);
    let settled_scale = signal(init_scale);
    let scale_ch = stored(SpringChannel::settled(init_scale).with_threshold(0.0015));
    let scale_driver = FrameDriver::new();
    let first_scale = stored(true);
    let last_emitted = stored(init_scale);
    let last_bp = stored(viewport_bp_bucket(init_scale));

    effect(move || {
        let target = global_scale.get().clamp(0.5, 2.0);
        if first_scale.get() {
            first_scale.replace(false);
            return;
        }
        untracked(|| {
            if reduce_motion() {
                scale_driver.stop();
                let _ = scale_ch.try_with(|c| c.snap(target));
                let _ = animated_scale.try_set(target);
                let _ = settled_scale.try_set(target);
                let _ = last_emitted.try_with(|v| *v = target);
                let _ = last_bp.try_with(|v| *v = viewport_bp_bucket(target));
                cx.emit(ThemeScopeEvent::ScaleFrame(target));
                return;
            }
            // Elastic smooth density spring (`folme(0.85, 0.36)`, ~360ms smooth elastic settle).
            let spec = SpringSpec::folme(0.85, 0.36);
            let _ = scale_ch.try_with(|c| c.set_target(target, spec));
            scale_driver.start(move |dt| {
                let Some((val, active)) = scale_ch.try_with(|c| {
                    let moving = c.step(dt);
                    (c.value, moving)
                }) else {
                    return false;
                };
                let next_scale = if !active {
                    target
                } else {
                    let clamped = val.clamp(0.5, 2.0);
                    // Quantize intermediate frames to `0.003` to suppress tail micro-churn.
                    (clamped / 0.003).round() * 0.003
                };
                let cur_anim = untracked(|| animated_scale.try_get()).unwrap_or(next_scale);
                if (!active || (cur_anim - next_scale).abs() >= 0.0025)
                    && !animated_scale.try_set(next_scale)
                {
                    return false;
                }
                let bp = viewport_bp_bucket(next_scale);
                let prev_bp = last_bp.try_with(|v| *v).unwrap_or(bp);
                let prev_emitted = last_emitted.try_with(|v| *v).unwrap_or(next_scale);
                if !active || bp != prev_bp || (next_scale - prev_emitted).abs() >= 0.015 {
                    let _ = last_bp.try_with(|v| *v = bp);
                    let _ = last_emitted.try_with(|v| *v = next_scale);
                    cx.emit(ThemeScopeEvent::ScaleFrame(next_scale));
                }
                if !active {
                    let _ = settled_scale.try_set(target);
                }
                active
            });
        });
    });

    let is_root_scope = use_context::<ScopeContext>().is_none();
    let root_base_tokens = if is_root_scope {
        let base = untracked(nsh_core::element::tokens);
        provide_context(super::resolve::AppBaseTokensContext(stored(base.clone())));
        Some(base)
    } else {
        None
    };
    let scale_memo = computed(move || animated_scale.get());
    let settled_scale_memo = computed(move || settled_scale.get());
    provide_context(ScaleSettledContext(settled_scale_memo));
    let t = provide_with(
        move |parent| {
            let monet = MonetConfig {
                enabled: monet_enabled.get(),
                key_color: monet_key_color.get(),
                palette_style: monet_palette_style.get(),
                color_spec: monet_color_spec.get(),
            };
            Scoped::over_monet(
                parent,
                &tokens.get(),
                monet,
                appearance.get(),
                theme_style.get(),
            )
        },
        Some(theme_style),
        Some(scale_memo),
    );
    if let (Some(base_app_tokens), Some(scope_ctx)) =
        (root_base_tokens, use_context::<ScopeContext>())
    {
        effect(move || {
            let scoped = scope_ctx.0.get();
            let merged = super::resolve::project_semantic_tokens(
                Some(&scoped),
                &base_app_tokens,
                is_desktop(),
            );
            untracked(|| nsh_core::prelude::set_tokens(merged));
        });
    }
    if is_root_scope || props.surface.get_untracked() {
        nsh_core::element::set_snap_to_window_margin(nsh_core::geometry::px(12.0));
    }
    if is_root_scope && is_desktop() {
        effect(move || {
            let theme = crate::components::scroll_area::miuix_scrollbar_theme(t);
            untracked(|| nsh_base::set_scrollbar_theme(Some(theme)));
        });
    }
    provide_text_color();
    view()
        .font_family(miuix_font_family())
        .style_when(props.surface, move |s| {
            s.bg(move || t.color(SURFACE))
                .text_color(move || t.color(ON_SURFACE))
        })
        .child(props.children)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clones_share_one_parse() {
        let table = ScopeTokens::new().set("primary", "#3482ff");
        let copy = table.clone();
        assert!(Arc::ptr_eq(table.parsed(), copy.parsed()));
        assert!(Arc::ptr_eq(
            &Scoped::over(None, &copy, None, None),
            table.parsed()
        ));
    }

    #[test]
    fn nearest_scope_wins() {
        let outer = ScopeTokens::new()
            .set("primary", "#3482ff")
            .set("radius", 12);
        let inner = ScopeTokens::new().set("primary", "#ff6700");
        let chain = Scoped::over(
            Some(Scoped::over(
                None,
                &outer,
                Some(ThemeAppearance::Dark),
                Some(ThemeStyle::Os3),
            )),
            &inner,
            None,
            None,
        );
        assert_eq!(chain.number("radius"), Some(12.0));
        assert!(chain.color("primary").is_some());
        assert_eq!(chain.appearance, Some(ThemeAppearance::Dark));
        assert_eq!(chain.style, Some(ThemeStyle::Os3));
    }
}
