//! Entry point for `askr-pinentry` (passphrase dialog for `gpg-agent`).

use std::fs::File;
use std::io;
use std::os::fd::AsFd;
use std::process::ExitCode;

use askr::cli::PinentryCli;
use askr::config::{default_config_dir, discover_and_load};
use askr::error::FrontendError;
use askr::logger;
use askr::runner::WaylandPrompter;
use askr::settings::{BinaryOverrides, resolve};
use askr_app::{AppError, hardening, pinentry};
use clap::Parser;

fn main() -> ExitCode {
    if let Err(err) = hardening::forbid_dumps() {
        eprintln!("error: {err}");
        return ExitCode::from(1);
    }

    let cli = PinentryCli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            err.exit_code()
        }
    }
}

fn run(cli: PinentryCli) -> Result<(), FrontendError> {
    let default_dir = default_config_dir();
    let (file, cfg_dir) = discover_and_load(
        cli.common.config.as_deref(),
        cli.common.no_config,
        default_dir.as_deref(),
    )?;
    let settings = resolve(
        &cli.common,
        &BinaryOverrides::default(),
        file,
        cfg_dir.as_deref(),
    )?;
    logger::init(&settings)?;

    let ui = WaylandPrompter::new(settings.theme, settings.timeout);
    // `io::Stdout` would keep passphrases in its buffer; a `File` has none.
    let output = io::stdout()
        .as_fd()
        .try_clone_to_owned()
        .map(File::from)
        .map_err(AppError::Pinentry)?;
    pinentry::serve(io::stdin().lock(), output, &ui)?;
    Ok(())
}
