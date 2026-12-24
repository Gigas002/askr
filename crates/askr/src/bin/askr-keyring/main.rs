//! Entry point for `askr-keyring` (`org.gnome.keyring.SystemPrompter` daemon).

use std::process::ExitCode;
use std::sync::Arc;

use askr::cli::KeyringCli;
use askr::config::{default_config_dir, discover_and_load};
use askr::error::FrontendError;
use askr::logger;
use askr::runner::WaylandPrompter;
use askr::settings::{BinaryOverrides, resolve};
use askr_app::hardening;
use askr_app::keyring::{KeyringConfig, serve};
use clap::Parser;

fn main() -> ExitCode {
    if let Err(err) = hardening::forbid_dumps() {
        eprintln!("error: {err}");
        return ExitCode::from(1);
    }

    let cli = KeyringCli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            err.exit_code()
        }
    }
}

fn run(cli: KeyringCli) -> Result<(), FrontendError> {
    let default_dir = default_config_dir();
    let (file, cfg_dir) = discover_and_load(
        cli.common.config.as_deref(),
        cli.common.no_config,
        default_dir.as_deref(),
    )?;
    let overrides = BinaryOverrides {
        allow_any_caller: cli.allow_any_caller.then_some(true),
        ..BinaryOverrides::default()
    };
    let settings = resolve(&cli.common, &overrides, file, cfg_dir.as_deref())?;
    logger::init(&settings)?;

    let ui = Arc::new(WaylandPrompter::new(settings.theme, settings.timeout));
    let config = KeyringConfig {
        caller_policy: settings.caller_policy,
    };

    let rt = tokio::runtime::Runtime::new().map_err(|e| {
        FrontendError::App(askr_app::AppError::KeyringDbus(format!(
            "cannot start async runtime: {e}"
        )))
    })?;
    rt.block_on(serve(ui, config))?;
    Ok(())
}
