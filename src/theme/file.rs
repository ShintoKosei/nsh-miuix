//! Token registry and `themes/default.json` generator.

use std::fmt::Write as _;

use nsh_core::{Color, color::Hsla, element::Tokens};

use super::{
    resolve::Cx,
    token::{ColorExpr, DeclDefault, Derive, NumExpr, TokenDecl},
};

/// All tokens declared by `nsh-miuix`: seeds, semantic tokens, and component tokens.
pub fn registry() -> Vec<TokenDecl> {
    [
        super::seeds::TOKENS,
        super::semantic::TOKENS,
        crate::components::surface::TOKENS,
        crate::components::card::TOKENS,
        crate::components::small_title::TOKENS,
        crate::components::divider::TOKENS,
        crate::components::button::TOKENS,
        crate::components::icon_button::TOKENS,
        crate::components::switch::TOKENS,
        crate::components::checkbox::TOKENS,
        crate::components::radio_group::TOKENS,
        crate::components::text_field::TOKENS,
        crate::components::slider::TOKENS,
        crate::components::progress::TOKENS,
        crate::components::badge::TOKENS,
        crate::components::tab_row::TOKENS,
        crate::components::basic_component::TOKENS,
        crate::components::dialog::TOKENS,
        crate::components::bottom_sheet::TOKENS,
        crate::components::dropdown_menu::TOKENS,
        crate::components::snackbar::TOKENS,
    ]
    .concat()
}

fn default_app_tokens() -> Tokens {
    nsh_base::Theme::default().into_tokens()
}

fn default_css(decl: &TokenDecl, dark: bool) -> Option<String> {
    let app = default_app_tokens();
    let cx = Cx::new(None, &app, true);
    match decl.default {
        DeclDefault::Color(Some(f)) => Some(color_css(&f(&Derive(())), dark, &cx)),
        DeclDefault::Length(Some(f)) | DeclDefault::Number(Some(f)) => {
            Some(num_css_top(&f(&Derive(())), true, &cx))
        }
        DeclDefault::Color(None) | DeclDefault::Length(None) | DeclDefault::Number(None) => None,
    }
}

fn color_css(expr: &ColorExpr, dark: bool, cx: &Cx<'_>) -> String {
    match expr {
        ColorExpr::Token(t) => format!("var(--{})", t.name()),
        ColorExpr::Css(css) => (*css).to_owned(),
        ColorExpr::Fixed(c) => rgba_css(if dark { c.dark } else { c.light }),
        ColorExpr::Opacity(c, alpha) => {
            let alpha = cx.eval_num(alpha);
            format!(
                "color-mix(in oklab, {} {}%, transparent)",
                color_css(c, dark, cx),
                number(alpha * 100.0)
            )
        }
        ColorExpr::LightDark(l, d) => color_css(if dark { d } else { l }, dark, cx),
    }
}

fn uses_unsupported_nsh_calc(expr: &NumExpr) -> bool {
    match expr {
        // `nsh-base 0.10.0+` (verified on `0.12.0`) natively supports `min()`/`max()`/`clamp()` and
        // parses `font-weight-*` as numeric tokens, while still reserving other `font-*` keys (such
        // as `font-size`) as font-family tokens so `calc(var(--font-size) ...)` must still be
        // evaluated statically.
        NumExpr::Token { name, .. } => {
            name.starts_with("font-") && !name.starts_with("font-weight-")
        }
        NumExpr::Value { .. } => false,
        NumExpr::Add(a, _) | NumExpr::Mul(a, _) | NumExpr::Div(a, _) => {
            uses_unsupported_nsh_calc(a)
        }
        NumExpr::Max(a, b) | NumExpr::Min(a, b) | NumExpr::Diff(a, b) | NumExpr::Sum(a, b) => {
            uses_unsupported_nsh_calc(a) || uses_unsupported_nsh_calc(b)
        }
        NumExpr::PointerTouch(p, _) => uses_unsupported_nsh_calc(p),
    }
}

fn num_css_top(expr: &NumExpr, pointer: bool, cx: &Cx<'_>) -> String {
    match expr {
        NumExpr::Value { .. } => num_css(expr, pointer),
        _ if uses_unsupported_nsh_calc(expr) => unit(cx.eval_num(expr), is_px(expr)),
        _ => format!("calc({})", num_css(expr, pointer)),
    }
}

fn num_css(expr: &NumExpr, pointer: bool) -> String {
    match expr {
        NumExpr::Token { name, .. } => format!("var(--{name})"),
        NumExpr::Value { value, px } => unit(*value, *px),
        NumExpr::Add(a, b) => {
            let sign = if *b < 0.0 { '-' } else { '+' };
            format!("{} {sign} {}", num_css(a, pointer), unit(b.abs(), is_px(a)))
        }
        NumExpr::Mul(a, k) => match **a {
            NumExpr::Add(..) | NumExpr::Diff(..) | NumExpr::Sum(..) => {
                format!("({}) * {}", num_css(a, pointer), number(*k))
            }
            _ => format!("{} * {}", num_css(a, pointer), number(*k)),
        },
        NumExpr::Div(a, k) => match **a {
            NumExpr::Add(..) | NumExpr::Diff(..) | NumExpr::Sum(..) => {
                format!("({}) / {}", num_css(a, pointer), number(*k))
            }
            _ => format!("{} / {}", num_css(a, pointer), number(*k)),
        },
        NumExpr::Diff(a, b) => format!("{} - {}", num_css(a, pointer), num_css_operand(b, pointer)),
        NumExpr::Sum(a, b) => format!("{} + {}", num_css(a, pointer), num_css_operand(b, pointer)),
        NumExpr::PointerTouch(p, t) => num_css(if pointer { p } else { t }, pointer),
        NumExpr::Max(a, b) => format!("max({}, {})", num_css(a, pointer), num_css(b, pointer)),
        NumExpr::Min(a, b) => format!("min({}, {})", num_css(a, pointer), num_css(b, pointer)),
    }
}

fn num_css_operand(expr: &NumExpr, pointer: bool) -> String {
    match expr {
        NumExpr::Add(..) | NumExpr::Diff(..) | NumExpr::Sum(..) => {
            format!("({})", num_css(expr, pointer))
        }
        _ => num_css(expr, pointer),
    }
}

fn is_px(expr: &NumExpr) -> bool {
    match expr {
        NumExpr::Token { px, .. } | NumExpr::Value { px, .. } => *px,
        NumExpr::Add(a, _)
        | NumExpr::Mul(a, _)
        | NumExpr::Div(a, _)
        | NumExpr::PointerTouch(a, _)
        | NumExpr::Max(a, _)
        | NumExpr::Min(a, _)
        | NumExpr::Diff(a, _)
        | NumExpr::Sum(a, _) => is_px(a),
    }
}

fn unit(value: f32, px: bool) -> String {
    if px {
        format!("{}px", number(value))
    } else {
        number(value)
    }
}

fn number(value: f32) -> String {
    let s = format!("{:.4}", value);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

fn rgba_css(c: Hsla) -> String {
    let [r, g, b, a] = Color::from(c).0.to_be_bytes();
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("rgba({r}, {g}, {b}, {})", number(a as f32 / 255.0))
    }
}

fn is_color(decl: &TokenDecl) -> bool {
    matches!(decl.default, DeclDefault::Color(_))
}

/// Tier-1 seed and Tier-2 semantic tokens declared by `nsh-miuix`.
/// Used for `themes/default.json` so copied theme files do not shadow Tier-3 component defaults.
pub(crate) fn semantic_registry() -> Vec<TokenDecl> {
    [super::seeds::TOKENS, super::semantic::TOKENS].concat()
}

/// Generates `themes/default.json` in NSH's `cssVars` format from [`semantic_registry()`].
pub fn default_theme_json() -> String {
    let decls = semantic_registry();
    let mut out = String::from("{\n  \"name\": \"nsh-miuix default\",\n  \"cssVars\": {\n");
    let section = |out: &mut String, name: &str, entries: Vec<(&str, String)>, last: bool| {
        let _ = writeln!(out, "    \"{name}\": {{");
        let n = entries.len();
        for (i, (key, value)) in entries.into_iter().enumerate() {
            let comma = if i + 1 < n { "," } else { "" };
            let _ = writeln!(
                out,
                "      \"{key}\": \"{}\"{comma}",
                value.replace('"', "\\\"")
            );
        }
        let _ = writeln!(out, "    }}{}", if last { "" } else { "," });
    };
    let numbers = decls
        .iter()
        .filter(|d| !is_color(d))
        .filter_map(|d| default_css(d, false).map(|v| (d.name, v)))
        .collect();
    let colors = |dark: bool| {
        decls
            .iter()
            .filter(|d| is_color(d))
            .filter_map(|d| default_css(d, dark).map(|v| (d.name, v)))
            .collect()
    };
    section(&mut out, "theme", numbers, false);
    section(&mut out, "light", colors(false), false);
    section(&mut out, "dark", colors(true), true);
    out.push_str("  }\n}\n");
    out
}
