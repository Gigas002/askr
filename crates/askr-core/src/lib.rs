//! Core domain library for `askr`.
//!
//! Holds all pure domain types, zeroized secret buffers, `[sx-aes-1]` secret exchange
//! cryptography, password strength estimation, theme configuration model, caller
//! authorization policy, the Assuan wire format of pinentries, and the Elm-style dialog state
//! machine. Performs no IO.

pub mod assuan;
pub mod caller;
pub mod dialog;
pub mod error;
pub mod prompt;
pub mod secret;
pub mod secret_exchange;
pub mod theme;

pub use caller::CallerPolicy;
pub use dialog::{
    DialogCommand, DialogEvent, DialogState, DialogViewModel, FocusTarget, HitTarget, KeyCode,
    Modifiers,
};
pub use error::CoreError;
pub use prompt::{
    IdentityOption, PromptMode, PromptOutcome, PromptSpec, sanitize_single_line, sanitize_text,
};
pub use secret::{PasswordStrength, SecretString};
pub use secret_exchange::GcrSecretExchange;
pub use theme::{Color, Theme, ThemeOverrides};
