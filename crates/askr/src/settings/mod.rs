//! Settings resolution pipeline: CLI > TOML config file > built-in defaults.

use std::path::{Path, PathBuf};
use std::time::Duration;

use askr_core::{CallerPolicy, Theme, ThemeOverrides};

use crate::cli::CommonArgs;
use crate::config::{FileConfig, load_theme_file};
use crate::error::FrontendError;

#[cfg(test)]
mod tests;

/// Default watchdog timeout in seconds.
pub const DEFAULT_TIMEOUT_SECS: u64 = 120;
/// Default polkit retry count.
pub const DEFAULT_POLKIT_MAX_RETRIES: u8 = 3;
/// Default polkit authentication agent object path.
pub const DEFAULT_POLKIT_OBJECT_PATH: &str = "/org/askr/PolicyKit1/AuthenticationAgent";

/// Resolved logging verbosity level.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LogLevel {
    /// Only errors.
    Error,
    /// Warnings and errors.
    Warn,
    /// Informational lifecycle events (default).
    #[default]
    Info,
    /// Detailed debug traces.
    Debug,
    /// Full trace output.
    Trace,
}

impl LogLevel {
    /// Parse a case-insensitive log level string.
    ///
    /// # Errors
    ///
    /// Returns [`FrontendError::InvalidSetting`] for unrecognized values.
    pub fn parse(raw: &str) -> Result<Self, FrontendError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "error" => Ok(Self::Error),
            "warn" | "warning" => Ok(Self::Warn),
            "info" => Ok(Self::Info),
            "debug" => Ok(Self::Debug),
            "trace" => Ok(Self::Trace),
            other => Err(FrontendError::InvalidSetting {
                key: "log_level",
                reason: format!(
                    "unknown level {other:?} (expected error, warn, info, debug, trace)"
                ),
            }),
        }
    }

    /// Convert to a [`tracing::Level`].
    #[must_use]
    pub fn as_tracing_level(self) -> tracing::Level {
        match self {
            Self::Error => tracing::Level::ERROR,
            Self::Warn => tracing::Level::WARN,
            Self::Info => tracing::Level::INFO,
            Self::Debug => tracing::Level::DEBUG,
            Self::Trace => tracing::Level::TRACE,
        }
    }
}

/// Optional per-binary CLI overrides merged in [`resolve`].
#[derive(Debug, Clone, Default)]
pub struct BinaryOverrides {
    /// Override `keyring.allow_any_caller`.
    pub allow_any_caller: Option<bool>,
    /// Override `polkit.max_retries`.
    pub polkit_max_retries: Option<u8>,
    /// Override `polkit.object_path`.
    pub polkit_object_path: Option<String>,
}

/// Fully resolved runtime settings passed below the resolver.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// Resolved visual theme.
    pub theme: Theme,
    /// Watchdog timeout releasing exclusive keyboard grab.
    pub timeout: Duration,
    /// Log verbosity level.
    pub log_level: LogLevel,
    /// Optional log file path (`None` writes to stderr).
    pub log_file: Option<PathBuf>,
    /// Keyring D-Bus caller authorization policy.
    pub caller_policy: CallerPolicy,
    /// Maximum polkit PAM retries.
    pub polkit_max_retries: u8,
    /// Polkit agent D-Bus object path.
    pub polkit_object_path: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            timeout: Duration::from_secs(DEFAULT_TIMEOUT_SECS),
            log_level: LogLevel::Info,
            log_file: None,
            caller_policy: CallerPolicy::default(),
            polkit_max_retries: DEFAULT_POLKIT_MAX_RETRIES,
            polkit_object_path: DEFAULT_POLKIT_OBJECT_PATH.to_owned(),
        }
    }
}

/// Merge CLI arguments, optional `FileConfig`, and optional `theme.toml` over
/// [`Settings::default()`].
///
/// # Errors
///
/// Returns [`FrontendError`] on invalid ranges, invalid log levels, unreadable/invalid theme
/// files, or malformed object paths.
pub fn resolve(
    common: &CommonArgs,
    overrides: &BinaryOverrides,
    file: Option<FileConfig>,
    config_dir: Option<&Path>,
) -> Result<Settings, FrontendError> {
    let mut settings = Settings::default();
    let file = file.unwrap_or_default();

    let timeout_secs = common
        .timeout
        .or(file.timeout_secs)
        .unwrap_or(DEFAULT_TIMEOUT_SECS);
    if !(1..=3600).contains(&timeout_secs) {
        return Err(FrontendError::InvalidSetting {
            key: "timeout_secs",
            reason: format!("value {timeout_secs} must be between 1 and 3600"),
        });
    }
    settings.timeout = Duration::from_secs(timeout_secs);

    if let Some(level) = common.log_level.as_deref().or(file.log_level.as_deref()) {
        settings.log_level = LogLevel::parse(level)?;
    }

    settings.log_file = common.log_file.clone().or(file.log_file);

    // Resolve theme path: explicit --theme > config.theme > optional default theme.toml if present.
    let theme_path = if let Some(ref cli_theme) = common.theme {
        Some((cli_theme.clone(), true))
    } else if let Some(ref cfg_theme) = file.theme {
        let resolved = if cfg_theme.is_relative()
            && let Some(dir) = config_dir
        {
            dir.join(cfg_theme)
        } else {
            cfg_theme.clone()
        };
        Some((resolved, true))
    } else if !common.no_config
        && let Some(dir) = config_dir
    {
        let candidate = dir.join("theme.toml");
        candidate.exists().then_some((candidate, false))
    } else {
        None
    };

    if let Some((path, required)) = theme_path
        && (required || path.exists())
    {
        let parsed: ThemeOverrides = load_theme_file(&path)?;
        settings.theme = settings.theme.apply_overrides(parsed)?;
    }

    if let Some(kr) = file.keyring {
        if let Some(callers) = kr.allowed_callers {
            settings.caller_policy.allowed_callers = callers;
        }
        if let Some(allow_any) = kr.allow_any_caller {
            settings.caller_policy.allow_any_caller = allow_any;
        }
    }
    if let Some(allow_any) = overrides.allow_any_caller {
        settings.caller_policy.allow_any_caller = allow_any;
    }

    let file_polkit = file.polkit.unwrap_or_default();
    let max_retries = overrides
        .polkit_max_retries
        .or(file_polkit.max_retries)
        .unwrap_or(DEFAULT_POLKIT_MAX_RETRIES);
    if !(1..=10).contains(&max_retries) {
        return Err(FrontendError::InvalidSetting {
            key: "polkit.max_retries",
            reason: format!("value {max_retries} must be between 1 and 10"),
        });
    }
    settings.polkit_max_retries = max_retries;

    let object_path = overrides
        .polkit_object_path
        .clone()
        .or(file_polkit.object_path)
        .unwrap_or_else(|| DEFAULT_POLKIT_OBJECT_PATH.to_owned());
    if !object_path.starts_with('/') || object_path.len() < 2 {
        return Err(FrontendError::InvalidSetting {
            key: "polkit.object_path",
            reason: format!("D-Bus object path {object_path:?} must start with '/'"),
        });
    }
    settings.polkit_object_path = object_path;

    Ok(settings)
}
