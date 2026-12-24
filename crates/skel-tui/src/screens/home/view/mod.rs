//! Draws the home screen from its [`HomeVm`]: a bordered screen with the greeting, the
//! counter's panel, how long it has been open, and the hints at the bottom.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use skel_tui_ui::molecules::hints::Hints;
use skel_tui_ui::tokens::theme;

use super::view_model::HomeVm;
use crate::widgets::counter_panel;

#[cfg(test)]
mod tests;

/// Draws `vm` over the whole frame.
pub fn draw(vm: &HomeVm, frame: &mut Frame) {
    let block = Block::bordered()
        .border_style(theme::border())
        .title(Span::styled(format!(" {} ", vm.title), theme::title()));
    let inside = block.inner(frame.area());
    frame.render_widget(block, frame.area());
    let [greeting, counter, open_for, _, hints] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(inside);
    frame.render_widget(Paragraph::new(vm.greeting.as_str()), greeting);
    counter_panel::render(&vm.counter, frame, counter);
    frame.render_widget(Line::styled(vm.open_for.as_str(), theme::dim()), open_for);
    frame.render_widget(Hints::new(&vm.hints), hints);
}
