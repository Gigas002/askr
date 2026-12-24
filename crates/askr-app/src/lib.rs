//! askr's use cases and ports: clock, process hardening, keyring prompter, and polkit agent.

pub mod clock;

pub use clock::{Clock, ManualClock, SystemClock};
