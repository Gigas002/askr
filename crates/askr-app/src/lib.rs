//! Use cases and service ports for `askr`: clock, safe process hardening, UI prompter
//! traits, `org.gnome.keyring.SystemPrompter` D-Bus service (`keyring` feature), PolicyKit1
//! authentication agent (`polkit` feature), and pinentry server (`pinentry` feature).

pub mod clock;
pub mod error;
pub mod hardening;
#[cfg(feature = "keyring")]
pub mod keyring;
#[cfg(feature = "pinentry")]
pub mod pinentry;
#[cfg(feature = "polkit")]
pub mod polkit;
pub mod prompter;

pub use clock::{Clock, ManualClock, SystemClock};
pub use error::AppError;
pub use prompter::{
    CancelToken, ConversationChannel, ConversationReply, ConversationUi, ConversationUpdate,
    PromptUi,
};
