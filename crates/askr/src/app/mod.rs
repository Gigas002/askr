//! Temporary entry point placeholder replaced in Milestone 5.

use std::io::{self, Write};

#[cfg(test)]
mod tests;

/// Placeholder entry point until Milestone 5 wires the three binaries.
///
/// # Errors
///
/// Any error writing to `out` other than broken pipe.
pub fn run(name: Option<&str>, out: &mut impl Write) -> io::Result<()> {
    let target = name.unwrap_or("askr");
    match writeln!(out, "{target}").and_then(|()| out.flush()) {
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        other => other,
    }
}
