//! TOML configuration and theme file discovery and deserialization.

use std::path::{Path, PathBuf};

use askr_core::ThemeOverrides;
use serde::Deserialize;

use crate::error::FrontendError;

#[cfg(test)]
mod tests;

/// Maximum config/theme file size read from disk (256 KiB).
const MAX_CONFIG_BYTES: u64 = 256 * 1024;

/// Optional `[keyring]` section in `config.toml`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileKeyringConfig {
    /// Permitted D-Bus caller executable basenames.
    pub allowed_callers: Option<Vec<String>>,
    /// Bypass caller executable verification (testing only).
    pub allow_any_caller: Option<bool>,
}

/// Optional `[polkit]` section in `config.toml`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilePolkitConfig {
    /// Maximum PAM retries (`1..=10`).
    pub max_retries: Option<u8>,
    /// D-Bus object path exported for the authentication agent.
    pub object_path: Option<String>,
}

/// Raw configuration deserialized from `~/.config/askr/config.toml`.
///
/// Uses `#[serde(deny_unknown_fields)]` so typos are reported loudly.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileConfig {
    /// Optional path to a `theme.toml` file (absolute or relative to the config directory).
    pub theme: Option<PathBuf>,
    /// Watchdog timeout in seconds (`1..=3600`).
    pub timeout_secs: Option<u64>,
    /// Log level (`error`, `warn`, `info`, `debug`, `trace`).
    pub log_level: Option<String>,
    /// Optional log file path.
    pub log_file: Option<PathBuf>,
    /// Keyring prompter settings.
    pub keyring: Option<FileKeyringConfig>,
    /// Polkit agent settings.
    pub polkit: Option<FilePolkitConfig>,
}

/// Return the default `askr` config directory (`$XDG_CONFIG_HOME/askr` or `~/.config/askr`).
#[must_use]
pub fn default_config_dir() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("askr"))
}

/// Discover and load `config.toml`, returning `(Option<FileConfig>, Option<PathBuf>)` where the
/// second element is the directory containing the loaded config (for resolving relative theme
/// paths).
///
/// # Errors
///
/// Returns [`FrontendError::ReadFile`] if an explicit `--config` path is missing or unreadable,
/// or [`FrontendError::ParseToml`] on invalid TOML or unknown keys.
pub fn discover_and_load(
    explicit: Option<&Path>,
    no_config: bool,
    default_dir: Option<&Path>,
) -> Result<(Option<FileConfig>, Option<PathBuf>), FrontendError> {
    if no_config {
        return Ok((None, None));
    }
    if let Some(path) = explicit {
        let cfg = load_config_file(path)?;
        return Ok((Some(cfg), path.parent().map(Path::to_path_buf)));
    }
    let Some(dir) = default_dir else {
        return Ok((None, None));
    };
    let default_path = dir.join("config.toml");
    if !default_path.exists() {
        return Ok((None, Some(dir.to_path_buf())));
    }
    let cfg = load_config_file(&default_path)?;
    Ok((Some(cfg), Some(dir.to_path_buf())))
}

/// Read and parse a `config.toml` file at `path`.
///
/// # Errors
///
/// Returns [`FrontendError::ReadFile`] or [`FrontendError::ParseToml`].
pub fn load_config_file(path: &Path) -> Result<FileConfig, FrontendError> {
    let text = read_bounded_utf8(path)?;
    toml::from_str(&text).map_err(|source| FrontendError::ParseToml {
        path: path.to_path_buf(),
        source,
    })
}

/// Read and parse a `theme.toml` file at `path`.
///
/// # Errors
///
/// Returns [`FrontendError::ReadFile`] or [`FrontendError::ParseToml`].
pub fn load_theme_file(path: &Path) -> Result<ThemeOverrides, FrontendError> {
    let text = read_bounded_utf8(path)?;
    toml::from_str(&text).map_err(|source| FrontendError::ParseToml {
        path: path.to_path_buf(),
        source,
    })
}

fn read_bounded_utf8(path: &Path) -> Result<String, FrontendError> {
    let meta = std::fs::metadata(path).map_err(|source| FrontendError::ReadFile {
        path: path.to_path_buf(),
        source,
    })?;
    if !meta.is_file() {
        return Err(FrontendError::ReadFile {
            path: path.to_path_buf(),
            source: std::io::Error::other("not a regular file"),
        });
    }
    if meta.len() > MAX_CONFIG_BYTES {
        return Err(FrontendError::ReadFile {
            path: path.to_path_buf(),
            source: std::io::Error::other(format!(
                "file exceeds maximum size of {MAX_CONFIG_BYTES} bytes"
            )),
        });
    }
    std::fs::read_to_string(path).map_err(|source| FrontendError::ReadFile {
        path: path.to_path_buf(),
        source,
    })
}
