//! The terminal's loop: a [`Screen`] takes the time and keys; [`run`] drives it from a
//! clock and a key source ([`input`]), both injected, and draws through a function it is
//! given, so the loop is tested without a terminal or waiting.

pub mod input;

use std::io;
use std::time::Duration;

use skel_app::Clock;

use input::{Events, Key};

#[cfg(test)]
mod tests;

/// How long the loop waits for a key before it updates and draws again: about 30 frames
/// a second, smooth enough for anything that moves with time.
pub const FRAME: Duration = Duration::from_millis(33);

/// Whether to keep going.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    /// Go on.
    Continue,
    /// Stop: the user quit.
    Quit,
}

/// What the loop drives.
pub trait Screen {
    /// Brings the screen up to clock time `now`.
    fn update(&mut self, now: Duration);
    /// Handles a key pressed at `now`.
    fn key(&mut self, key: Key, now: Duration) -> Flow;
}

/// Runs until the screen quits: each round updates to the clock, draws, and waits up to a
/// [`FRAME`] for a key, which is handled after updating to its moment.
///
/// # Errors
///
/// The key source's or `draw`'s.
pub fn run<S: Screen>(
    screen: &mut S,
    events: &mut dyn Events,
    clock: &dyn Clock,
    draw: &mut dyn FnMut(&S) -> io::Result<()>,
) -> io::Result<()> {
    loop {
        screen.update(clock.now());
        draw(screen)?;
        if let Some(key) = events.next(FRAME)? {
            let now = clock.now();
            screen.update(now);
            if screen.key(key, now) == Flow::Quit {
                return Ok(());
            }
        }
    }
}
