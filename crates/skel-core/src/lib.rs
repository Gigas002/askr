//! skel's domain: rules, types and state, with no IO and no UI.
//!
//! The template's placeholders, [`counter`] and [`greeting`], are replaced by the
//! project's own modules.

pub mod counter;
pub mod greeting;

pub use counter::Counter;
#[cfg(feature = "extra")]
pub use greeting::extra_greet;
pub use greeting::greet;
