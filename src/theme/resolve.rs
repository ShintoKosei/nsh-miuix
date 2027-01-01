//! Reactive token resolution (`ThemeScope` -> app theme -> Miuix derived default).

use std::{cell::Cell, sync::Arc};

use nsh_core::{
    Color,
    color::Hsla,
    element::{AdaptiveColor, Memo, Stored, Tokens, is_desktop, tokens, use_context},
    geometry::{Points, px},
};

use super::{
    scope::{ScaleContext, ScopeContext, Scoped, StyleContext, ThemeAppearance, ThemeStyle},
    token::{ColorExpr, DefaultFn, NumExpr, Token, kind},
};

/// Base app [`Tokens`] captured by the root [`super::ThemeScope`] before it
/// projects Miuix semantic tokens onto global `set_tokens(...)`.
/// Keeping this separate prevents projected tokens from feeding back into
/// Miuix's own resolution.
#[derive(Clone, Copy)]
pub(crate) struct AppBaseTokensContext(pub(crate) Stored<Arc<Tokens>>);

/// Captures the current theme scope in a component body so bindings can read
/// tokens reactively without re-running the component.
#[derive(Clone, Copy, Default)]
pub struct Theme {
    scope: Option<Memo<Arc<Scoped>>>,
    style: Option<Memo<ThemeStyle>>,
    scale: Option<Memo<f32>>,
    app_base: Option<Stored<Arc<Tokens>>>,
}

impl std::fmt::Debug for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Theme")
            .field("scope", &self.scope)
            .field("style", &self.style)
            .field("scale", &self.scale)
            .field("has_app_base", &self.app_base.is_some())
            .finish()
    }
}

/// Captures the active [`Theme`] from the nearest [`super::ThemeScope`] or
/// [`super::provide_theme_scope`] context.
pub fn theme() -> Theme {
    Theme {
        scope: use_context::<ScopeContext>().map(|c| c.0),
        style: use_context::<StyleContext>().map(|c| c.0),
        scale: use_context::<ScaleContext>().map(|c| c.0),
        app_base: use_context::<AppBaseTokensContext>().map(|c| c.0),
    }
}

impl Theme {
    pub(crate) fn of_contexts(
        scope: Memo<Arc<Scoped>>,
        style: Memo<ThemeStyle>,
        scale: Option<Memo<f32>>,
    ) -> Self {
        Self {
            scope: Some(scope),
            style: Some(style),
            scale,
            app_base: use_context::<AppBaseTokensContext>().map(|c| c.0),
        }
    }

    fn app_tokens(&self) -> Arc<Tokens> {
        self.app_base
            .and_then(|b| b.try_with(|t| t.clone()))
            .unwrap_or_else(tokens)
    }

    fn scoped(&self) -> Option<Arc<Scoped>> {
        self.scope.and_then(|s| s.try_get())
    }

    /// Active spring-animated global density scale factor (`1.0` by default).
    pub fn scale_factor(&self) -> f32 {
        self.scale
            .and_then(|s| s.try_get())
            .unwrap_or(1.0)
            .clamp(0.5, 2.0)
    }

    /// Applies the enclosing scope's forced light/dark appearance (if any) to `color`.
    pub fn force_color(&self, color: AdaptiveColor) -> AdaptiveColor {
        force(color, self.forced_appearance())
    }

    /// Resolves a color token reactively.
    pub fn color(&self, token: Token<kind::Color>) -> AdaptiveColor {
        let scoped = self.scoped();
        let app = self.app_tokens();
        let cx = Cx::new(scoped.as_deref(), &app, is_desktop());
        let color = cx.color(token.name(), token.default_fn());
        force(color, scoped.as_ref().and_then(|s| s.appearance))
    }

    /// Resolves a length token in points reactively, multiplied by [`Self::scale_factor`].
    pub fn length(&self, token: Token<kind::Length>) -> Points {
        px(self.num(token.name(), token.default_fn()) * self.scale_factor())
    }

    /// Resolves a unitless number token reactively.
    pub fn number(&self, token: Token<kind::Number>) -> f32 {
        self.num(token.name(), token.default_fn())
    }

    /// The forced appearance of the enclosing scope, if any.
    pub fn forced_appearance(&self) -> Option<ThemeAppearance> {
        self.scoped().and_then(|s| s.appearance)
    }

    /// Resolves whether dark appearance is active in this scope (`ThemeScope::appearance`
    /// overrides host `nsh_core::prelude::dark()`).
    pub fn is_dark(&self) -> bool {
        match self.forced_appearance() {
            Some(ThemeAppearance::Dark) => true,
            Some(ThemeAppearance::Light) => false,
            None => nsh_core::prelude::dark(),
        }
    }

    /// Active visual generation (`ThemeStyle::Os4` by default, or `ThemeStyle::Os3`).
    /// Subscribes ONLY to [`StyleContext`] so Monet / token / scale edits never retrigger callers.
    pub fn style(&self) -> ThemeStyle {
        if let Some(st) = self.style {
            return st.try_get().unwrap_or(ThemeStyle::Os4);
        }
        self.scoped()
            .and_then(|s| s.style)
            .unwrap_or(ThemeStyle::Os4)
    }

    /// Convenience predicate for HyperOS 4 glass popups (`true` when `style() == Os4`).
    pub fn is_os4(&self) -> bool {
        self.style() == ThemeStyle::Os4
    }

    /// Whether Monet dynamic color (`ThemeScope::monet_enabled`) is active in this scope.
    pub fn is_monet(&self) -> bool {
        self.scoped().is_some_and(|s| s.monet_enabled)
    }

    /// Evaluates a derived color expression in this theme context.
    pub fn eval_color(&self, expr: &ColorExpr) -> AdaptiveColor {
        let scoped = self.scoped();
        let app = self.app_tokens();
        let cx = Cx::new(scoped.as_deref(), &app, is_desktop());
        force(
            cx.eval_color(expr),
            scoped.as_ref().and_then(|s| s.appearance),
        )
    }

    fn num(&self, name: &'static str, default: Option<DefaultFn<NumExpr>>) -> f32 {
        let scoped = self.scoped();
        let app = self.app_tokens();
        Cx::new(scoped.as_deref(), &app, is_desktop()).number(name, default)
    }
}

fn force(color: AdaptiveColor, appearance: Option<ThemeAppearance>) -> AdaptiveColor {
    match appearance {
        Some(ThemeAppearance::Dark) => AdaptiveColor::new(color.dark, color.dark),
        Some(ThemeAppearance::Light) => AdaptiveColor::new(color.light, color.light),
        None => color,
    }
}

const MAX_DEPTH: u32 = 32;

/// Pure resolution context usable both in live bindings and offline tools/tests.
pub(crate) struct Cx<'a> {
    scoped: Option<&'a Scoped>,
    app: &'a Tokens,
    pointer: bool,
    depth: Cell<u32>,
}

impl<'a> Cx<'a> {
    pub(crate) fn new(scoped: Option<&'a Scoped>, app: &'a Tokens, pointer: bool) -> Self {
        Self {
            scoped,
            app,
            pointer,
            depth: Cell::new(0),
        }
    }

    fn unscoped(&self) -> Cx<'a> {
        Cx::new(None, self.app, self.pointer)
    }

    fn enter(&self, name: &str) -> bool {
        let depth = self.depth.get() + 1;
        self.depth.set(depth);
        if depth > MAX_DEPTH {
            log::warn!("nsh-miuix: token `{name}` refers to itself through its defaults");
            false
        } else {
            true
        }
    }

    fn leave(&self) {
        self.depth.set(self.depth.get() - 1);
    }

    pub(crate) fn color(
        &self,
        name: &'static str,
        default: Option<DefaultFn<ColorExpr>>,
    ) -> AdaptiveColor {
        if let Some(c) = self.scoped.and_then(|s| s.color(name)) {
            return c;
        }
        if !self.enter(name) {
            return AdaptiveColor::TRANSPARENT;
        }
        let derived = |cx: &Cx<'_>| default.map(|d| cx.eval_color(&d(&super::token::Derive(()))));
        let out = match self.app.color(name) {
            // If the app token is still `nsh-base`'s unmodified neutral default,
            // prefer Miuix's own default so Rust apps and headless tests get the
            // Miuix palette without needing a theme file.
            Some(app)
                if default.is_some() && base_color(name).is_some_and(|base| same(base, app)) =>
            {
                derived(self).unwrap_or(app)
            }
            // If the app copied `themes/default.json`, its resolved value equals
            // the unscoped Miuix default; let an enclosing scope's overrides flow through.
            Some(app)
                if self.scoped.is_some_and(|s| !s.is_empty())
                    && derived(&self.unscoped()).is_some_and(|d| same(d, app)) =>
            {
                derived(self).unwrap_or(app)
            }
            Some(app) => app,
            None => derived(self)
                .or_else(|| base_color(name))
                .unwrap_or_else(|| {
                    log::warn!("nsh-miuix: no color token `{name}`");
                    AdaptiveColor::TRANSPARENT
                }),
        };
        self.leave();
        out
    }

    pub(crate) fn number(&self, name: &'static str, default: Option<DefaultFn<NumExpr>>) -> f32 {
        if !self.pointer {
            let touch = format!("{name}-touch");
            if let Some(n) = self
                .scoped
                .and_then(|s| s.number(&touch))
                .or_else(|| self.app.number(&touch))
            {
                return n;
            }
        }
        if let Some(n) = self.scoped.and_then(|s| s.number(name)) {
            return n;
        }
        if !self.enter(name) {
            return 0.0;
        }
        let derived = |cx: &Cx<'_>| default.map(|d| cx.eval_num(&d(&super::token::Derive(()))));
        let out = match self.app.number(name) {
            // Unmodified `nsh-base` default (e.g. radius = 10px): prefer Miuix's default (16px).
            Some(app)
                if default.is_some()
                    && base_number(name).is_some_and(|base| (base - app).abs() < 1e-3) =>
            {
                derived(self).unwrap_or(app)
            }
            Some(app)
                if self.scoped.is_some_and(|s| !s.is_empty())
                    && derived(&self.unscoped()).is_some_and(|d| (d - app).abs() < 1e-3) =>
            {
                derived(self).unwrap_or(app)
            }
            Some(app) => app,
            None => derived(self)
                .or_else(|| base_number(name))
                .unwrap_or_else(|| {
                    log::warn!("nsh-miuix: no number token `{name}`");
                    0.0
                }),
        };
        self.leave();
        out
    }

    pub(crate) fn eval_color(&self, expr: &ColorExpr) -> AdaptiveColor {
        match expr {
            ColorExpr::Token(t) => self.color(t.name(), t.default_fn()),
            ColorExpr::Css(css) => parse_color(css)
                .map(AdaptiveColor::from)
                .unwrap_or_else(|| {
                    log::warn!("nsh-miuix: `{css}` is not a valid CSS color");
                    AdaptiveColor::TRANSPARENT
                }),
            ColorExpr::Fixed(c) => *c,
            ColorExpr::Opacity(c, a) => self.eval_color(c).opacity(self.eval_num(a)),
            ColorExpr::LightDark(l, d) => {
                AdaptiveColor::new(self.eval_color(l).light, self.eval_color(d).dark)
            }
        }
    }

    pub(crate) fn eval_num(&self, expr: &NumExpr) -> f32 {
        match expr {
            NumExpr::Token { name, default, .. } => self.number(name, *default),
            NumExpr::Value { value, .. } => *value,
            NumExpr::Add(a, b) => self.eval_num(a) + b,
            NumExpr::Mul(a, b) => self.eval_num(a) * b,
            NumExpr::Div(a, b) => self.eval_num(a) / b,
            NumExpr::Diff(a, b) => self.eval_num(a) - self.eval_num(b),
            NumExpr::Sum(a, b) => self.eval_num(a) + self.eval_num(b),
            NumExpr::PointerTouch(p, t) => {
                if self.pointer {
                    self.eval_num(p)
                } else {
                    self.eval_num(t)
                }
            }
            NumExpr::Max(a, b) => self.eval_num(a).max(self.eval_num(b)),
            NumExpr::Min(a, b) => self.eval_num(a).min(self.eval_num(b)),
        }
    }
}

fn base_color(name: &str) -> Option<AdaptiveColor> {
    nsh_base::Theme::default().color(name)
}

fn base_number(name: &str) -> Option<f32> {
    nsh_base::Theme::default().number(name)
}

pub(crate) fn parse_color(css: &str) -> Option<Hsla> {
    Color::parse(css).map(Hsla::from)
}

pub(crate) fn same(a: AdaptiveColor, b: AdaptiveColor) -> bool {
    let q = |c: Hsla| Color::from(c).0;
    q(a.light) == q(b.light) && q(a.dark) == q(b.dark)
}

/// Offline color token resolver for unit tests and tools.
#[doc(hidden)]
pub fn resolve_color_in(
    app: &Tokens,
    scopes: &[(super::ScopeTokens, Option<ThemeAppearance>)],
    pointer: bool,
    token: Token<kind::Color>,
) -> AdaptiveColor {
    let scoped = scoped_chain(scopes);
    let cx = Cx::new(scoped.as_deref(), app, pointer);
    force(
        cx.color(token.name(), token.default_fn()),
        scoped.as_ref().and_then(|s| s.appearance),
    )
}

/// Offline numeric/length token resolver for unit tests and tools.
#[doc(hidden)]
pub fn resolve_number_in<K: super::Kind<Expr = NumExpr>>(
    app: &Tokens,
    scopes: &[(super::ScopeTokens, Option<ThemeAppearance>)],
    pointer: bool,
    token: Token<K>,
) -> f32 {
    let scoped = scoped_chain(scopes);
    Cx::new(scoped.as_deref(), app, pointer).number(token.name(), token.default_fn())
}

/// Projects all Tier-1 (`seeds`) and Tier-2 (`semantic`) Miuix tokens over `base_app`,
/// preserving any custom app-only tokens in `base_app`.
pub(crate) fn project_semantic_tokens(
    scoped: Option<&Scoped>,
    base_app: &Tokens,
    pointer: bool,
) -> Tokens {
    use super::token::DeclDefault;
    let cx = Cx::new(scoped, base_app, pointer);
    let appearance = scoped.and_then(|s| s.appearance);
    let mut projected = Tokens::default();
    for decl in super::seeds::TOKENS.iter().chain(super::semantic::TOKENS) {
        match decl.default {
            DeclDefault::Color(default) => {
                let color = force(cx.color(decl.name, default), appearance);
                projected.set_color(decl.name, color);
            }
            DeclDefault::Length(default) => {
                projected.set_number(decl.name, cx.number(decl.name, default));
            }
            DeclDefault::Number(default) => {
                projected.set_number(decl.name, cx.number(decl.name, default));
                projected.mark_unitless(decl.name);
            }
        }
    }
    projected.over(base_app)
}

fn scoped_chain(scopes: &[(super::ScopeTokens, Option<ThemeAppearance>)]) -> Option<Arc<Scoped>> {
    scopes.iter().fold(None, |parent, (tokens, appearance)| {
        Some(Scoped::over(parent, tokens, *appearance, None))
    })
}
