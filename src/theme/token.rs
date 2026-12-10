//! Token declarations (`tokens!`) and derivable expressions ([`ColorExpr`],
//! [`NumExpr`]).

use std::{
    fmt,
    marker::PhantomData,
    ops::{Add, Div, Mul, Neg, Sub},
};

use nsh_core::element::AdaptiveColor;

/// The value kinds a token can hold.
pub mod kind {
    /// A color with light and dark values.
    #[derive(Debug, Clone, Copy)]
    pub struct Color;
    /// A length in points (`px` in a theme file).
    #[derive(Debug, Clone, Copy)]
    pub struct Length;
    /// A unitless number (weight, opacity, scale, milliseconds).
    #[derive(Debug, Clone, Copy)]
    pub struct Number;
}

/// Associates a token kind with its default expression type.
pub trait Kind: 'static {
    /// The expression type used for derived defaults of this kind.
    type Expr;
}

impl Kind for kind::Color {
    type Expr = ColorExpr;
}

impl Kind for kind::Length {
    type Expr = NumExpr;
}

impl Kind for kind::Number {
    type Expr = NumExpr;
}

/// A function producing a derived default expression from a [`Derive`] helper.
pub type DefaultFn<E> = fn(&Derive) -> E;

/// A typed token handle created by `tokens!` and read via [`crate::theme::Theme`].
pub struct Token<K: Kind> {
    name: &'static str,
    default: Option<DefaultFn<K::Expr>>,
    kind: PhantomData<fn() -> K>,
}

impl<K: Kind> Clone for Token<K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K: Kind> Copy for Token<K> {}

impl<K: Kind> fmt::Debug for Token<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Token({})", self.name)
    }
}

impl<K: Kind> PartialEq for Token<K> {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl<K: Kind> Token<K> {
    /// Creates a token with kebab-case `name` (without `--`) and optional `default`.
    pub const fn new(name: &'static str, default: Option<DefaultFn<K::Expr>>) -> Self {
        Self {
            name,
            default,
            kind: PhantomData,
        }
    }

    /// The token's CSS variable name without leading `--`.
    pub const fn name(self) -> &'static str {
        self.name
    }

    /// Its derived default function, if any.
    pub const fn default_fn(self) -> Option<DefaultFn<K::Expr>> {
        self.default
    }
}

impl Token<kind::Color> {
    /// Builds a registry entry for this color token.
    pub const fn decl(self, doc: &'static str) -> TokenDecl {
        TokenDecl {
            name: self.name,
            doc,
            default: DeclDefault::Color(self.default),
        }
    }
}

impl Token<kind::Length> {
    /// Builds a registry entry for this length token.
    pub const fn decl(self, doc: &'static str) -> TokenDecl {
        TokenDecl {
            name: self.name,
            doc,
            default: DeclDefault::Length(self.default),
        }
    }
}

impl Token<kind::Number> {
    /// Builds a registry entry for this number token.
    pub const fn decl(self, doc: &'static str) -> TokenDecl {
        TokenDecl {
            name: self.name,
            doc,
            default: DeclDefault::Number(self.default),
        }
    }
}

/// Registry metadata for a declared token.
#[derive(Debug, Clone, Copy)]
pub struct TokenDecl {
    /// Kebab-case token name.
    pub name: &'static str,
    /// Doc comment text.
    pub doc: &'static str,
    /// Kind and derived default.
    pub default: DeclDefault,
}

/// Kind-erased default expression for [`TokenDecl`].
#[derive(Debug, Clone, Copy)]
pub enum DeclDefault {
    /// A color token.
    Color(Option<DefaultFn<ColorExpr>>),
    /// A length token in points.
    Length(Option<DefaultFn<NumExpr>>),
    /// A unitless number token.
    Number(Option<DefaultFn<NumExpr>>),
}

/// Builder passed to token default closures to construct expressions over other tokens.
#[derive(Debug)]
pub struct Derive(pub(crate) ());

impl Derive {
    /// References another color token.
    pub fn color(&self, token: Token<kind::Color>) -> ColorExpr {
        ColorExpr::Token(token)
    }

    /// References another length token.
    pub fn length(&self, token: Token<kind::Length>) -> NumExpr {
        NumExpr::Token {
            name: token.name,
            default: token.default,
            px: true,
        }
    }

    /// References another number token.
    pub fn number(&self, token: Token<kind::Number>) -> NumExpr {
        NumExpr::Token {
            name: token.name,
            default: token.default,
            px: false,
        }
    }

    /// A CSS color string shared by light and dark appearances (e.g. `"#ffffff"`, `"rgba(0, 0, 0, 0.3)"`).
    pub fn css(&self, color: &'static str) -> ColorExpr {
        ColorExpr::Css(color)
    }

    /// Distinct color expressions for light and dark appearances.
    pub fn light_dark(&self, light: ColorExpr, dark: ColorExpr) -> ColorExpr {
        ColorExpr::LightDark(Box::new(light), Box::new(dark))
    }

    /// Shorthand for distinct CSS color strings in light and dark appearances.
    pub fn light_dark_css(&self, light: &'static str, dark: &'static str) -> ColorExpr {
        self.light_dark(self.css(light), self.css(dark))
    }

    /// A length literal in points.
    pub fn px(&self, points: f32) -> NumExpr {
        NumExpr::Value {
            value: points,
            px: true,
        }
    }

    /// A unitless number literal.
    pub fn value(&self, value: f32) -> NumExpr {
        NumExpr::Value { value, px: false }
    }

    /// Maximum of two numeric expressions.
    pub fn max(&self, a: NumExpr, b: NumExpr) -> NumExpr {
        NumExpr::Max(Box::new(a), Box::new(b))
    }

    /// Minimum of two numeric expressions.
    pub fn min(&self, a: NumExpr, b: NumExpr) -> NumExpr {
        NumExpr::Min(Box::new(a), Box::new(b))
    }

    /// Distinct values for pointer (desktop) vs touch devices.
    pub fn pointer_touch(&self, pointer: NumExpr, touch: NumExpr) -> NumExpr {
        NumExpr::PointerTouch(Box::new(pointer), Box::new(touch))
    }
}

/// A derivable color expression.
#[derive(Debug, Clone)]
pub enum ColorExpr {
    /// References another color token.
    Token(Token<kind::Color>),
    /// A CSS color string.
    Css(&'static str),
    /// A pre-resolved adaptive color.
    Fixed(AdaptiveColor),
    /// Multiplies alpha by an expression.
    Opacity(Box<ColorExpr>, Box<NumExpr>),
    /// Different color expressions in light and dark appearances.
    LightDark(Box<ColorExpr>, Box<ColorExpr>),
}

impl ColorExpr {
    /// Multiplies this color's alpha by `alpha`.
    pub fn opacity(self, alpha: impl Into<NumExpr>) -> ColorExpr {
        ColorExpr::Opacity(Box::new(self), Box::new(alpha.into()))
    }
}

/// A derivable length or number expression.
#[derive(Debug, Clone)]
pub enum NumExpr {
    /// References another length/number token.
    Token {
        /// Token name.
        name: &'static str,
        /// Token default function.
        default: Option<DefaultFn<NumExpr>>,
        /// Whether the value is in points (`px`).
        px: bool,
    },
    /// A numeric literal.
    Value {
        /// Numeric value.
        value: f32,
        /// Whether the value is in points (`px`).
        px: bool,
    },
    /// Adds a scalar.
    Add(Box<NumExpr>, f32),
    /// Multiplies by a scalar.
    Mul(Box<NumExpr>, f32),
    /// Divides by a scalar.
    Div(Box<NumExpr>, f32),
    /// Subtracts two expressions.
    Diff(Box<NumExpr>, Box<NumExpr>),
    /// Sums two expressions.
    Sum(Box<NumExpr>, Box<NumExpr>),
    /// Distinct values on pointer vs touch screens.
    PointerTouch(Box<NumExpr>, Box<NumExpr>),
    /// Maximum of two expressions.
    Max(Box<NumExpr>, Box<NumExpr>),
    /// Minimum of two expressions.
    Min(Box<NumExpr>, Box<NumExpr>),
}

impl From<f32> for NumExpr {
    fn from(value: f32) -> Self {
        NumExpr::Value { value, px: false }
    }
}

impl Add<f32> for NumExpr {
    type Output = NumExpr;

    fn add(self, rhs: f32) -> NumExpr {
        NumExpr::Add(Box::new(self), rhs)
    }
}

impl Sub<f32> for NumExpr {
    type Output = NumExpr;

    fn sub(self, rhs: f32) -> NumExpr {
        NumExpr::Add(Box::new(self), -rhs)
    }
}

impl Sub for NumExpr {
    type Output = NumExpr;

    fn sub(self, rhs: NumExpr) -> NumExpr {
        NumExpr::Diff(Box::new(self), Box::new(rhs))
    }
}

impl Add for NumExpr {
    type Output = NumExpr;

    fn add(self, rhs: NumExpr) -> NumExpr {
        NumExpr::Sum(Box::new(self), Box::new(rhs))
    }
}

impl Neg for NumExpr {
    type Output = NumExpr;

    fn neg(self) -> NumExpr {
        NumExpr::Mul(Box::new(self), -1.0)
    }
}

impl Mul<f32> for NumExpr {
    type Output = NumExpr;

    fn mul(self, rhs: f32) -> NumExpr {
        NumExpr::Mul(Box::new(self), rhs)
    }
}

impl Div<f32> for NumExpr {
    type Output = NumExpr;

    fn div(self, rhs: f32) -> NumExpr {
        NumExpr::Div(Box::new(self), rhs)
    }
}

/// Declares typed token constants and a module-level `TOKENS` slice for the registry.
#[macro_export]
macro_rules! tokens {
    ($( $(#[doc = $doc:literal])* $name:ident : $kind:ident = $key:literal $(=> $default:expr)? ),* $(,)?) => {
        $(
            $(#[doc = $doc])*
            #[doc = concat!("\n\nToken `", $key, "`.")]
            pub const $name: $crate::theme::Token<$crate::theme::kind::$kind> =
                $crate::theme::Token::new($key, $crate::tokens!(@default $($default)?));
        )*
        /// The tokens declared in this module, in registry order.
        pub const TOKENS: &[$crate::theme::TokenDecl] = &[
            $( $name.decl(concat!($($doc, "\n",)*)) ),*
        ];
    };
    (@default) => { None };
    (@default $default:expr) => { Some($default) };
}

/// Transparent CSS color expression.
pub const TRANSPARENT: ColorExpr = ColorExpr::Css("transparent");
