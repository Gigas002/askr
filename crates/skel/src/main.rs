//! `skel`: the command line. Reads its argument, runs [`app::run`] on stdout and turns
//! the outcome into an exit code; everything else is in modules.

mod app;

use std::process::ExitCode;

fn main() -> ExitCode {
    let name = std::env::args().nth(1);
    match app::run(name.as_deref(), &mut std::io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: cannot write the output: {e}");
            ExitCode::FAILURE
        }
    }
}
