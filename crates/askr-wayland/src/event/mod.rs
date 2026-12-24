//! Plain Wayland input and lifecycle events decoupled from domain and rendering crates.

use smithay_client_toolkit::seat::keyboard::Keysym;

#[cfg(test)]
mod tests;

/// Keyboard modifier flags.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyModifiers {
    /// Control key held.
    pub ctrl: bool,
    /// Shift key held.
    pub shift: bool,
    /// Alt key held.
    pub alt: bool,
}

/// Logical key action translated from XKB keysym + UTF-8 text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    /// Printable character.
    Char(char),
    /// Backspace.
    Backspace,
    /// Delete.
    Delete,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Home.
    Home,
    /// End.
    End,
    /// Tab (Shift+Tab distinguished via [`KeyModifiers::shift`]).
    Tab,
    /// Enter / Return.
    Enter,
    /// Escape.
    Escape,
    /// Space.
    Space,
}

/// Desired pointer cursor shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorKind {
    /// Standard arrow pointer.
    Default,
    /// Text I-beam cursor over input fields.
    Text,
    /// Hand/pointer cursor over clickable controls.
    Pointer,
}

/// Event delivered by a [`crate::port::DisplayPort`].
#[derive(Debug, Clone, PartialEq)]
pub enum PlatformEvent {
    /// Surface logical dimensions and scale factor are ready or changed.
    Configure {
        /// Logical width in pixels.
        width: u32,
        /// Logical height in pixels.
        height: u32,
        /// Fractional or integer buffer scale factor.
        scale: f64,
    },
    /// Key pressed or repeated.
    Key {
        /// Translated key action.
        action: KeyAction,
        /// Active modifiers.
        modifiers: KeyModifiers,
    },
    /// Clipboard text pasted via Ctrl+V.
    Paste(String),
    /// Pointer moved to logical `(x, y)` on the overlay surface.
    PointerMove {
        /// Logical X coordinate.
        x: f64,
        /// Logical Y coordinate.
        y: f64,
    },
    /// Pointer button pressed or released.
    PointerButton {
        /// `true` on press, `false` on release.
        pressed: bool,
        /// `true` for primary (left) mouse button.
        left: bool,
    },
    /// External wakeup triggered via [`crate::port::Waker::wake`].
    Wake,
    /// The compositor closed the layer surface.
    Closed,
}

/// Translate an XKB [`Keysym`] and optional UTF-8 text into a [`KeyAction`].
///
/// Handles control chords (`Ctrl+A`, `Ctrl+U`, `Ctrl+W`, `Ctrl+V`) even when XKB produces a
/// control character in `utf8`.
#[must_use]
pub fn translate_keysym(keysym: Keysym, utf8: Option<&str>, ctrl: bool) -> Option<KeyAction> {
    match keysym {
        Keysym::Escape => Some(KeyAction::Escape),
        Keysym::Return | Keysym::KP_Enter => Some(KeyAction::Enter),
        Keysym::Tab | Keysym::ISO_Left_Tab | Keysym::KP_Tab => Some(KeyAction::Tab),
        Keysym::BackSpace => Some(KeyAction::Backspace),
        Keysym::Delete | Keysym::KP_Delete => Some(KeyAction::Delete),
        Keysym::Left | Keysym::KP_Left => Some(KeyAction::Left),
        Keysym::Right | Keysym::KP_Right => Some(KeyAction::Right),
        Keysym::Home | Keysym::KP_Home => Some(KeyAction::Home),
        Keysym::End | Keysym::KP_End => Some(KeyAction::End),
        Keysym::space | Keysym::KP_Space => Some(KeyAction::Space),
        _ => {
            if ctrl {
                return keysym.key_char().map(KeyAction::Char);
            }
            if let Some(text) = utf8
                && let Some(ch) = text.chars().next()
                && !ch.is_control()
            {
                return Some(KeyAction::Char(ch));
            }
            keysym
                .key_char()
                .filter(|c| !c.is_control())
                .map(KeyAction::Char)
        }
    }
}
