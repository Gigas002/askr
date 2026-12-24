//! The screens: each fills the terminal for one state of the application, composing
//! widgets. Each is three parts: `mod.rs` (state, what keys do), `view_model/` (pure:
//! state to a plain struct) and `view/` (pure: that struct to the frame).
//!
//! - [`home`]: the greeting and the counter.

pub mod home;
