//! A labelled bar in a range: `Count ███████░░░ 7/10`. The bar takes the room left after
//! the label and the numbers; with no room for it, only the label and numbers show.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// A labelled value out of a maximum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meter {
    /// What it measures.
    pub label: String,
    /// The value, shown clamped to `max`.
    pub value: u32,
    /// The maximum.
    pub max: u32,
    /// Whether to show the value as being at a limit.
    pub at_limit: bool,
}

impl Meter {
    /// How many of `width` cells are filled: the share `value/max`, rounded down, so the
    /// bar is full only at the maximum. A zero maximum is an empty bar.
    pub fn filled(&self, width: u16) -> u16 {
        if self.max == 0 {
            return 0;
        }
        let value = u64::from(self.value.min(self.max));
        let cells = u64::from(width) * value / u64::from(self.max);
        u16::try_from(cells).unwrap_or(width)
    }
}

impl Widget for &Meter {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let numbers = format!(" {}/{}", self.value.min(self.max), self.max);
        let style = if self.at_limit {
            theme::limit()
        } else {
            Style::new()
        };
        let fixed = self.label.chars().count() + 1 + numbers.chars().count();
        let room = u16::try_from(usize::from(area.width).saturating_sub(fixed)).unwrap_or(0);
        let mut spans = vec![Span::styled(self.label.clone(), theme::dim())];
        if room > 0 {
            let filled = self.filled(room);
            spans.push(Span::raw(" "));
            spans.push(Span::styled("█".repeat(usize::from(filled)), theme::bar()));
            spans.push(Span::styled(
                "░".repeat(usize::from(room - filled)),
                theme::dim(),
            ));
        }
        spans.push(Span::styled(numbers, style));
        Line::from(spans).render(area, buf);
    }
}
