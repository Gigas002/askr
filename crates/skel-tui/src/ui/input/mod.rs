//! Keys: the terminal's key events into the few keys the screens read, and [`Events`],
//! the port they come through.
//!
//! Only presses count: some terminals also report releases and repeats, and holding a key
//! must not act twice per press.

use std::io;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

#[cfg(test)]
mod tests;

/// A key the screens read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// A printable character (Space is `' '`).
    Char(char),
    /// Enter.
    Enter,
    /// Escape.
    Esc,
    /// An arrow key.
    Up,
    /// An arrow key.
    Down,
    /// Ctrl-C: stop now.
    Interrupt,
}

/// The key a terminal key event means, if it is a press the screens read.
pub fn key(e: KeyEvent) -> Option<Key> {
    if e.kind != KeyEventKind::Press {
        return None;
    }
    if e.modifiers.contains(KeyModifiers::CONTROL) {
        return (e.code == KeyCode::Char('c')).then_some(Key::Interrupt);
    }
    Some(match e.code {
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Enter => Key::Enter,
        KeyCode::Esc => Key::Esc,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        _ => return None,
    })
}

/// Where keys come from.
pub trait Events {
    /// The next key, waiting at most `timeout`; none if none came.
    ///
    /// # Errors
    ///
    /// The terminal's.
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Key>>;
}

/// The real terminal's keys.
#[derive(Debug)]
pub struct Terminal;

impl Events for Terminal {
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Key>> {
        if !event::poll(timeout)? {
            return Ok(None);
        }
        Ok(match event::read()? {
            Event::Key(e) => key(e),
            _ => None,
        })
    }
}
