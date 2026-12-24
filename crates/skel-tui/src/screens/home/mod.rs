//! The home screen: the greeting, the counter, how long the session has been open.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ skel ─────────────────────────────┐
//! │ Hello, world!                     │
//! │┌ Counter ────────────────────────┐│
//! ││Count ██████████░░░░░░░░░░░ 4/10 ││
//! │└─────────────────────────────────┘│
//! │Open for 12 s                      │
//! │                                   │
//! │↑ more  ↓ less  r reset  q quit    │
//! └───────────────────────────────────┘
//! ```

use std::time::Duration;

use ratatui::Frame;
use skel_app::Session;

use crate::ui::input::Key;
use crate::ui::{Flow, Screen};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// The home screen's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Home {
    session: Session,
    now: Duration,
}

impl Home {
    /// The screen over `session`.
    pub fn new(session: Session) -> Self {
        Self {
            session,
            now: Duration::ZERO,
        }
    }

    /// The session.
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// The clock time it was last brought up to.
    pub fn now(&self) -> Duration {
        self.now
    }

    /// Draws the screen: its view model, built now, through its view.
    pub fn draw(&self, frame: &mut Frame) {
        view::draw(&view_model::build(self), frame);
    }
}

impl Screen for Home {
    fn update(&mut self, now: Duration) {
        self.now = now;
    }

    fn key(&mut self, key: Key, _now: Duration) -> Flow {
        match key {
            Key::Up | Key::Char('k' | '+') => {
                self.session.increment();
            }
            Key::Down | Key::Char('j' | '-') => {
                self.session.decrement();
            }
            Key::Char('r') => self.session.reset(),
            Key::Char('q') | Key::Esc | Key::Interrupt => return Flow::Quit,
            _ => {}
        }
        Flow::Continue
    }
}
