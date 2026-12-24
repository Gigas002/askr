//! Wayland layer-shell platform crate for `askr`.
//!
//! Owns the Wayland connection, `wlr-layer-shell` overlay surface, SHM double-buffered
//! pixel presentation, HiDPI fractional/integer scaling, XKB keyboard + repeat, pointer +
//! cursor shapes, clipboard paste, and external event-loop wakeup via [`port::DisplayPort`].

pub mod error;
pub mod event;
pub mod overlay;
pub mod port;

pub use error::WaylandError;
pub use event::{CursorKind, KeyAction, KeyModifiers, PlatformEvent};
pub use overlay::LayerOverlay;
pub use port::{DisplayPort, FrameSlice, ScriptedDisplay, Waker};
