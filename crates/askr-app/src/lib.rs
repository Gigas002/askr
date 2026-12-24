//! Use cases and service ports for `askr`: clock, safe process hardening, UI prompter
//! traits, `org.gnome.keyring.SystemPrompter` D-Bus service (`keyring` feature), and
//! PolicyKit1 authentication agent (`polkit` feature).

pub mod clock;
pub mod error;
pub mod hardening;
#[cfg(feature = "keyring")]
pub mod keyring;
#[cfg(feature = "polkit")]
pub mod polkit;
pub mod prompter;

pub use clock::{Clock, ManualClock, SystemClock};
pub use error::AppError;
pub use prompter::{
    CancelToken, ConversationChannel, ConversationReply, ConversationUi, ConversationUpdate,
    PromptUi,
};
