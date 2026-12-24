//! The counter's panel: a bordered box with the count as a meter.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Span;
use ratatui::widgets::Block;
use skel_core::Counter;
use skel_tui_ui::atoms::meter::Meter;
use skel_tui_ui::tokens::theme;

#[cfg(test)]
mod tests;

/// What the panel shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The panel's title.
    pub title: String,
    /// The count.
    pub meter: Meter,
}

/// The panel's view of `counter`: at its limit when it is full.
pub fn props(counter: Counter) -> Props {
    Props {
        title: "Counter".into(),
        meter: Meter {
            label: "Count".into(),
            value: counter.value(),
            max: counter.max(),
            at_limit: counter.max() > 0 && counter.value() == counter.max(),
        },
    }
}

/// Draws the panel in `area`.
pub fn render(props: &Props, frame: &mut Frame, area: Rect) {
    let block = Block::bordered()
        .border_style(theme::border())
        .title(Span::styled(format!(" {} ", props.title), theme::title()));
    let inside = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(&props.meter, inside);
}
