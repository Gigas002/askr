//! Fakes for the ports, shared by the unit tests (docs/ARCHITECTURE.md §7.7).

use std::collections::VecDeque;
use std::io;
use std::time::Duration;

use skel_app::ManualClock;

use crate::ui::input::{Events, Key};

/// One step of a script.
#[derive(Debug, Clone, Copy)]
pub enum Step {
    /// A key comes.
    Key(Key),
    /// No key comes: the clock moves on by the wait's timeout.
    Wait,
}

/// Keys from a script, moving a [`ManualClock`] when the loop waits.
pub struct Scripted<'a> {
    steps: VecDeque<Step>,
    clock: &'a ManualClock,
}

impl<'a> Scripted<'a> {
    /// Plays `steps` in order, against `clock`.
    pub fn new(clock: &'a ManualClock, steps: impl IntoIterator<Item = Step>) -> Self {
        Self {
            steps: steps.into_iter().collect(),
            clock,
        }
    }
}

impl Events for Scripted<'_> {
    /// The next step; once the script has ended, an error, so a screen that never quits
    /// fails its test instead of hanging it.
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Key>> {
        match self.steps.pop_front() {
            Some(Step::Key(key)) => Ok(Some(key)),
            Some(Step::Wait) => {
                self.clock.advance(timeout);
                Ok(None)
            }
            None => Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the script ended before the screen quit",
            )),
        }
    }
}
