//! The frontend's errors and their exit codes.

use std::io;

#[cfg(test)]
mod tests;

/// What can go wrong.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Standard input or output isn't a terminal.
    #[error("skel-tui needs a terminal")]
    NoTerminal,
    /// The terminal failed.
    #[error("the terminal failed: {0}")]
    Terminal(#[from] io::Error),
}

impl Error {
    /// The exit code: 2 for no terminal (bad usage), 1 for a failure.
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::NoTerminal => 2,
            Self::Terminal(_) => 1,
        }
    }
}
