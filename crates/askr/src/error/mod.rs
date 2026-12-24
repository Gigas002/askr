//! Frontend error types and exit-code mapping.

use std::path::PathBuf;
use std::process::ExitCode;

use askr_app::AppError;
use askr_core::CoreError;
use askr_gui_ui::error::RenderError;
use askr_wayland::WaylandError;
use thiserror::Error;

#[cfg(test)]
mod tests;

/// Exit code for bad CLI usage or invalid configuration/theme files.
pub const EXIT_USAGE: u8 = 2;
/// Exit code for runtime failures (D-Bus, Wayland, IO).
pub const EXIT_RUNTIME: u8 = 1;

/// Errors surfaced by `askr` binaries.
#[derive(Debug, Error)]
pub enum FrontendError {
    /// Failed to read a configuration or theme file.
    #[error("cannot read {path}: {source}")]
    ReadFile {
        /// File path.
        path: PathBuf,
        /// Underlying IO error.
        source: std::io::Error,
    },
    /// Failed to parse a TOML config or theme file.
    #[error("invalid TOML in {path}: {source}")]
    ParseToml {
        /// File path.
        path: PathBuf,
        /// TOML parser error.
        source: toml::de::Error,
    },
    /// Invalid setting value after merging CLI and config.
    #[error("invalid setting {key}: {reason}")]
    InvalidSetting {
        /// Setting key name.
        key: &'static str,
        /// Explanation.
        reason: String,
    },
    /// Failed to initialize logging output.
    #[error("cannot open log file {path}: {source}")]
    LogFile {
        /// Log file path.
        path: PathBuf,
        /// Underlying IO error.
        source: std::io::Error,
    },
    /// Domain validation error (e.g., invalid theme token).
    #[error(transparent)]
    Core(#[from] CoreError),
    /// Rendering error.
    #[error(transparent)]
    Render(#[from] RenderError),
    /// Wayland platform error.
    #[error(transparent)]
    Wayland(#[from] WaylandError),
    /// Application / D-Bus / hardening error.
    #[error(transparent)]
    App(#[from] AppError),
}

impl FrontendError {
    /// Map this error to a documented process [`ExitCode`].
    pub fn exit_code(&self) -> ExitCode {
        match self {
            Self::ReadFile { .. }
            | Self::ParseToml { .. }
            | Self::InvalidSetting { .. }
            | Self::Core(_) => ExitCode::from(EXIT_USAGE),
            Self::LogFile { .. } | Self::Render(_) | Self::Wayland(_) | Self::App(_) => {
                ExitCode::from(EXIT_RUNTIME)
            }
        }
    }
}
