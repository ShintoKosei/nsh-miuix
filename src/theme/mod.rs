//! Design tokens for `nsh-miuix`: three tiers (seeds, semantic, component),
//! reactive resolution (`ThemeScope` -> app theme -> derived default), and
//! `themes/default.json` generation.

mod file;
mod monet;
mod resolve;
mod scope;
pub mod seeds;
pub mod semantic;
mod token;

pub use file::{default_theme_json, registry};
pub use monet::{KEY_COLOR_SEEDS, MonetConfig};
pub use resolve::{Theme, resolve_color_in, resolve_number_in, theme};
pub(crate) use scope::{CapturedScope, capture_scope, provide_gated_scale};
pub use scope::{
    ScopeTokens, ThemeAppearance, ThemeScope, ThemeScopeElement, ThemeScopeEvent, ThemeScopeProps,
    ThemeStyle, provide_theme_scope, provide_theme_scope_full, provide_theme_scope_with,
    theme_scope,
};
pub use token::{
    ColorExpr, DeclDefault, DefaultFn, Derive, Kind, NumExpr, TRANSPARENT, Token, TokenDecl, kind,
};
