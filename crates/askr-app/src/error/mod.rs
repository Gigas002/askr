//! Application error types for `askr-app`.

use thiserror::Error;

#[cfg(test)]
mod tests;

/// Errors returned by `askr-app` services and hardening utilities.
#[derive(Debug, Error)]
pub enum AppError {
    /// Failed to disable core dumps or process tracing.
    #[error("failed to harden process ({step}): {source}")]
    Hardening {
        /// Which hardening operation failed.
        step: &'static str,
        /// Underlying OS error.
        source: std::io::Error,
    },
    /// Keyring D-Bus service setup or bus registration failed.
    #[cfg(feature = "keyring")]
    #[error("keyring prompter D-Bus error: {0}")]
    KeyringDbus(String),
    /// Polkit authentication agent registration failed.
    #[cfg(feature = "polkit")]
    #[error("polkit agent error: {0}")]
    Polkit(String),
    /// The connection to the pinentry client broke.
    #[cfg(feature = "pinentry")]
    #[error("pinentry connection failed: {0}")]
    Pinentry(std::io::Error),
}
