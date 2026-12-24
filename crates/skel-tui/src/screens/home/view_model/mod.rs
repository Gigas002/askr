//! The home screen as plain values, read from its state; drawn by [`super::view`].

use skel_tui_ui::atoms::hint::Hint;

use super::Home;
use crate::widgets::counter_panel;

#[cfg(test)]
mod tests;

/// What the home screen shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeVm {
    /// The screen's title.
    pub title: String,
    /// The greeting.
    pub greeting: String,
    /// The counter's panel.
    pub counter: counter_panel::Props,
    /// How long the session has been open.
    pub open_for: String,
    /// What the keys do; those that would change nothing are greyed out.
    pub hints: Vec<Hint>,
}

/// The home screen's view of `home`.
pub fn build(home: &Home) -> HomeVm {
    let session = home.session();
    let counter = session.counter();
    HomeVm {
        title: "skel".into(),
        greeting: session.greeting(),
        counter: counter_panel::props(counter),
        open_for: format!("Open for {} s", session.elapsed(home.now()).as_secs()),
        hints: vec![
            Hint::new("↑", "more").enabled(counter.value() < counter.max()),
            Hint::new("↓", "less").enabled(counter.value() > 0),
            Hint::new("r", "reset").enabled(counter.value() > 0),
            Hint::new("q", "quit"),
        ],
    }
}
