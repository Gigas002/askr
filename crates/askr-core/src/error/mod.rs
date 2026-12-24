//! Domain error types for `askr-core`.

use thiserror::Error;

#[cfg(test)]
mod tests;

/// Errors returned by pure domain parsing, validation, and cryptography.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CoreError {
    /// A hex color string could not be parsed.
    #[error("invalid color {input:?}: {reason}")]
    InvalidColor {
        /// The raw color string.
        input: String,
        /// Why parsing failed.
        reason: &'static str,
    },
    /// A theme numeric token was out of its permitted range.
    #[error("invalid theme value for {field}: {reason}")]
    InvalidThemeValue {
        /// The offending theme field name.
        field: &'static str,
        /// Why the value is invalid.
        reason: String,
    },
    /// A `[sx-aes-1]` secret exchange message was malformed or invalid.
    #[error("invalid secret exchange message: {reason}")]
    InvalidExchange {
        /// Why the exchange failed.
        reason: &'static str,
    },
    /// AES-128-CBC encryption or decryption failed.
    #[error("secret exchange cipher failed: {reason}")]
    CipherFailed {
        /// Why the cipher operation failed.
        reason: &'static str,
    },
}
