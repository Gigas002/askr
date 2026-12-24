//! `tracing` subscriber initialization from resolved [`Settings`].

use std::fs::OpenOptions;
use std::path::Path;
use std::sync::Mutex;

use tracing_subscriber::fmt;

use crate::error::FrontendError;
use crate::settings::Settings;

#[cfg(test)]
mod tests;

/// Install the global `tracing` subscriber once using `settings.log_level` and
/// `settings.log_file` (or stderr when `log_file` is `None`).
///
/// # Errors
///
/// Returns [`FrontendError::LogFile`] if `log_file` cannot be created or opened for appending.
pub fn init(settings: &Settings) -> Result<(), FrontendError> {
    let max_level = settings.log_level.as_tracing_level();
    if let Some(ref path) = settings.log_file {
        let file = open_log_file(path)?;
        let _ = fmt()
            .with_max_level(max_level)
            .with_ansi(false)
            .with_writer(Mutex::new(file))
            .try_init();
    } else {
        let _ = fmt()
            .with_max_level(max_level)
            .with_writer(std::io::stderr)
            .try_init();
    }
    Ok(())
}

pub(crate) fn open_log_file(path: &Path) -> Result<std::fs::File, FrontendError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|source| FrontendError::LogFile {
            path: path.to_path_buf(),
            source,
        })?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|source| FrontendError::LogFile {
            path: path.to_path_buf(),
            source,
        })
}
