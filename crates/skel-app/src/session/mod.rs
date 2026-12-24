//! A session in use: the template's placeholder use case. It holds the domain's state
//! ([`skel_core::Counter`]) and says what a frontend shows of it; the frontend only draws
//! and reads input.

use std::time::Duration;

use skel_core::Counter;

#[cfg(test)]
mod tests;

/// A session: who it greets, the counter, and when it was opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    name: String,
    counter: Counter,
    opened: Duration,
}

impl Session {
    /// A session greeting `name`, its counter going up to `max`, opened at clock time
    /// `now`.
    pub fn new(name: impl Into<String>, max: u32, now: Duration) -> Self {
        Self {
            name: name.into(),
            counter: Counter::new(max),
            opened: now,
        }
    }

    /// The greeting.
    pub fn greeting(&self) -> String {
        skel_core::greet(&self.name)
    }

    /// The second greeting, with the `extra` feature.
    #[cfg(feature = "extra")]
    pub fn extra_greeting(&self) -> String {
        skel_core::extra_greet(&self.name)
    }

    /// The counter.
    pub fn counter(&self) -> Counter {
        self.counter
    }

    /// Counts one up; returns whether it did.
    pub fn increment(&mut self) -> bool {
        self.counter.increment()
    }

    /// Counts one down; returns whether it did.
    pub fn decrement(&mut self) -> bool {
        self.counter.decrement()
    }

    /// Resets the counter.
    pub fn reset(&mut self) {
        self.counter.reset();
    }

    /// How long the session has been open at clock time `now` (zero for a time before it
    /// was opened).
    pub fn elapsed(&self, now: Duration) -> Duration {
        now.saturating_sub(self.opened)
    }
}
