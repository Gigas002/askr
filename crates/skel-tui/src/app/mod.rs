//! The application: checks for a terminal, sets it up, runs the home screen in the
//! [`ui`] loop until the user quits, and restores the terminal.

use std::io::{self, IsTerminal};

use skel_app::{Clock, Session, SystemClock};

use crate::error::Error;
use crate::screens::home::Home;
use crate::ui::{self, input};

#[cfg(test)]
mod tests;

/// The counter's maximum.
const MAX: u32 = 10;

/// Runs until the user quits.
///
/// # Errors
///
/// [`Error::NoTerminal`] when standard input or output isn't a terminal (checked before
/// anything is drawn); [`Error::Terminal`] when the terminal fails.
pub fn run() -> Result<(), Error> {
    if !(io::stdin().is_terminal() && io::stdout().is_terminal()) {
        return Err(Error::NoTerminal);
    }
    let clock = SystemClock::start();
    let mut home = home(&clock);
    let mut terminal = ratatui::init();
    let result = ui::run(&mut home, &mut input::Terminal, &clock, &mut |h: &Home| {
        terminal.draw(|frame| h.draw(frame)).map(|_| ())
    });
    ratatui::restore();
    Ok(result?)
}

/// The screen the application starts on, its session opened now by `clock`.
fn home(clock: &dyn Clock) -> Home {
    Home::new(Session::new("world", MAX, clock.now()))
}
