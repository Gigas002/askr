//! `skel-tui`: skel in a terminal. Hands over to [`app::run`] and turns the outcome into
//! an exit code; everything else is in modules.

mod app;
mod error;
mod screens;
#[cfg(test)]
mod testing;
mod ui;
mod widgets;

use std::process::ExitCode;

fn main() -> ExitCode {
    match app::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            e.exit_code().into()
        }
    }
}
