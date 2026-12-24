//! The application: greets `name` (default `world`) through the use cases and writes the
//! result to the `Write` it is given, so tests capture it without a process.

use std::io::{self, Write};
use std::time::Duration;

use skel_app::Session;

#[cfg(test)]
mod tests;

/// Writes the greeting for `name` (or `world`) to `out`. A closed output (`skel | head`)
/// isn't an error.
///
/// # Errors
///
/// Any other error writing to `out`.
pub fn run(name: Option<&str>, out: &mut impl Write) -> io::Result<()> {
    let session = Session::new(name.unwrap_or("world"), 0, Duration::ZERO);
    match write(&session, out) {
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        other => other,
    }
}

fn write(session: &Session, out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "{}", session.greeting())?;
    #[cfg(feature = "extra")]
    writeln!(out, "{}", session.extra_greeting())?;
    out.flush()
}
