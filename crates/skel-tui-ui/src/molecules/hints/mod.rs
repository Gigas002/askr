//! The key hints line: `↑ more  ↓ less  q quit`, a row of [`Hint`] atoms. Hints that
//! don't fit are dropped from the end, never cut.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;

use crate::atoms::hint::Hint;

#[cfg(test)]
mod tests;

/// A line of hints.
#[derive(Debug, Clone)]
pub struct Hints<'a> {
    hints: &'a [Hint],
}

impl<'a> Hints<'a> {
    /// The hints, in order.
    pub fn new(hints: &'a [Hint]) -> Self {
        Self { hints }
    }
}

impl Widget for Hints<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut spans = Vec::new();
        let mut used = 0;
        for h in self.hints {
            let gap = if spans.is_empty() { 0 } else { 2 };
            let width = gap + h.width();
            if used + width > usize::from(area.width) {
                break;
            }
            used += width;
            if gap > 0 {
                spans.push(Span::raw("  "));
            }
            spans.extend(h.spans());
        }
        Line::from(spans).render(area, buf);
    }
}
