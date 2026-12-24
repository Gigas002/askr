//! A count from zero up to a maximum: the template's placeholder state, shown by the
//! frontends. A change that would leave the range is refused and changes nothing.

#[cfg(test)]
mod tests;

/// A count from 0 up to `max`, both included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counter {
    value: u32,
    max: u32,
}

impl Counter {
    /// A counter at 0 that goes up to `max`.
    pub const fn new(max: u32) -> Self {
        Self { value: 0, max }
    }

    /// The count.
    pub const fn value(self) -> u32 {
        self.value
    }

    /// The highest count.
    pub const fn max(self) -> u32 {
        self.max
    }

    /// Counts one up; returns whether it did (not at the maximum).
    pub fn increment(&mut self) -> bool {
        if self.value < self.max {
            self.value += 1;
            true
        } else {
            false
        }
    }

    /// Counts one down; returns whether it did (not at 0).
    pub fn decrement(&mut self) -> bool {
        if self.value > 0 {
            self.value -= 1;
            true
        } else {
            false
        }
    }

    /// Back to 0.
    pub fn reset(&mut self) {
        self.value = 0;
    }
}
