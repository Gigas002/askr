//! Rendering error types for `askr-gui-ui`.

use thiserror::Error;

#[cfg(test)]
mod tests;

/// Errors produced while sizing or rendering a frame.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum RenderError {
    /// Requested surface dimensions cannot fit inside `vello_cpu`'s `u16` pixel bounds or are zero.
    #[error("invalid surface size {width}x{height} at scale {scale}")]
    InvalidSurfaceSize {
        /// Logical width.
        width: u32,
        /// Logical height.
        height: u32,
        /// Scale description.
        scale: String,
    },
}
