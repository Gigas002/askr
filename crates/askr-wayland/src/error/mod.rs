//! Platform error types for `askr-wayland`.

use thiserror::Error;

#[cfg(test)]
mod tests;

/// Errors raised while connecting to Wayland, creating a layer surface, or presenting frames.
#[derive(Debug, Error)]
pub enum WaylandError {
    /// Failed to connect to the Wayland display server (`WAYLAND_DISPLAY`).
    #[error("cannot connect to Wayland compositor: {0}")]
    Connect(String),
    /// A required Wayland protocol global (`wl_compositor`, `wl_shm`, `zwlr_layer_shell_v1`)
    /// is missing or unsupported.
    #[error("required Wayland protocol global missing ({global}): {detail}")]
    MissingGlobal {
        /// Name of the missing protocol global.
        global: &'static str,
        /// Underlying bind error detail.
        detail: String,
    },
    /// Shared memory buffer pool creation or allocation failed.
    #[error("Wayland SHM buffer error: {0}")]
    Buffer(String),
    /// Event loop initialization or dispatch failed.
    #[error("Wayland event loop failed: {0}")]
    EventLoop(String),
}
