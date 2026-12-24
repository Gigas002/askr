//! Design system for `askr`: pure-Rust CPU-rendered prompt widgets drawn with `vello_cpu`
//! and `parley` onto an in-memory premultiplied BGRA pixel canvas.
//!
//! Takes plain values only and knows nothing about domain logic, D-Bus, or Wayland.

pub mod atoms;
pub mod error;
pub mod molecules;
pub mod tokens;
