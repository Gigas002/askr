//! Minimalist design system for `askr`: pure-Rust CPU-rendered text prompt drawn with
//! `vello_cpu` and `parley` onto an in-memory premultiplied BGRA pixel canvas.
//!
//! No icons, no images, no shadows — just a bordered box and crisp typography.
//! Takes plain values only and knows nothing about domain logic, D-Bus, or Wayland.

pub mod atoms;
pub mod error;
pub mod molecules;
pub mod tokens;
