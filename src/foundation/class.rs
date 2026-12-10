//! Token-driven Tailwind class builder so app-supplied classes placed last
//! can cleanly override library defaults.

use nsh_core::{geometry::Points, prelude::*};

/// Builds a space-delimited utility class list from resolved theme tokens.
#[derive(Debug, Default, Clone)]
pub struct Classes(String);

impl Classes {
    /// Creates an empty class list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends raw utility classes.
    pub fn push(mut self, classes: &str) -> Self {
        if !classes.is_empty() {
            if !self.0.is_empty() {
                self.0.push(' ');
            }
            self.0.push_str(classes);
        }
        self
    }

    /// Conditionally appends utility classes.
    pub fn push_if(self, on: bool, classes: &str) -> Self {
        if on { self.push(classes) } else { self }
    }

    /// Appends a color utility for the active appearance (without `dark:` prefix so
    /// app classes appended later retain higher specificity in both appearances).
    pub fn color(self, variant: &str, utility: &str, color: AdaptiveColor) -> Self {
        let shown = if crate::theme::theme().is_dark() {
            color.dark
        } else {
            color.light
        };
        let prefix = if variant.is_empty() {
            String::new()
        } else {
            format!("{variant}:")
        };
        self.push(&format!("{prefix}{utility}-[{}]", shown.to_hex()))
    }

    /// Appends a length utility in pixels.
    pub fn length(self, variant: &str, utility: &str, length: Points) -> Self {
        let prefix = if variant.is_empty() {
            String::new()
        } else {
            format!("{variant}:")
        };
        self.push(&format!("{prefix}{utility}-[{}px]", number(length.0)))
    }

    /// Appends a unitless numeric utility.
    pub fn number(self, variant: &str, utility: &str, value: f32) -> Self {
        let prefix = if variant.is_empty() {
            String::new()
        } else {
            format!("{variant}:")
        };
        self.push(&format!("{prefix}{utility}-[{}]", number(value)))
    }

    /// Appends optional app-provided classes last so they win.
    pub fn then(self, app: Option<SharedString>) -> SharedString {
        match app {
            Some(app) => self.push(&app).build(),
            None => self.build(),
        }
    }

    /// Finalizes the class list.
    pub fn build(self) -> SharedString {
        self.0.into()
    }
}

fn number(n: f32) -> String {
    let rounded = (n * 1000.0).round() / 1000.0;
    format!("{rounded}")
}
