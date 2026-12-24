//! One key hint: a key's name and what it does (`q quit`), greyed out when it can't be
//! used now. A line of them is the [`crate::molecules::hints`] molecule.

use ratatui::style::Style;
use ratatui::text::Span;

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// One hint: a key's name and what it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hint {
    /// The key as shown (`Space`, `q`, `↑`).
    pub key: String,
    /// What it does.
    pub label: String,
    /// Whether it can be used now.
    pub enabled: bool,
}

impl Hint {
    /// A usable hint.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            enabled: true,
        }
    }

    /// The hint, greyed out unless `enabled`.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Its width in cells: the key, a space, the label.
    pub fn width(&self) -> usize {
        self.key.chars().count() + 1 + self.label.chars().count()
    }

    /// Its spans: the key in the key style (dim when disabled), then the label.
    pub fn spans(&self) -> [Span<'static>; 2] {
        let (key, label) = if self.enabled {
            (theme::key(), Style::new())
        } else {
            (theme::dim(), theme::dim())
        };
        [
            Span::styled(self.key.clone(), key),
            Span::styled(format!(" {}", self.label), label),
        ]
    }
}
