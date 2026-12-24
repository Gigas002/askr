//! skel's use cases, shared by every frontend: what they do with the domain apart from
//! drawing it and reading input, and the ports they inject ([`Clock`]).

pub mod clock;
pub mod session;

pub use clock::{Clock, ManualClock, SystemClock};
pub use session::Session;
