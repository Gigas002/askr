//! Entry point for `askr-polkit` (PolicyKit1 authentication agent daemon).

use std::process::ExitCode;
use std::sync::Arc;

use askr::cli::PolkitCli;
use askr::config::{default_config_dir, discover_and_load};
use askr::error::FrontendError;
use askr::logger;
use askr::runner::WaylandPrompter;
use askr::settings::{BinaryOverrides, resolve};
use askr_app::hardening;
use askr_app::polkit::{PolkitConfig, serve};
use clap::Parser;

fn main() -> ExitCode {
    if let Err(err) = hardening::forbid_dumps() {
        eprintln!("error: {err}");
        return ExitCode::from(1);
    }

    let cli = PolkitCli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            err.exit_code()
        }
    }
}

fn run(cli: PolkitCli) -> Result<(), FrontendError> {
    let default_dir = default_config_dir();
    let (file, cfg_dir) = discover_and_load(
        cli.common.config.as_deref(),
        cli.common.no_config,
        default_dir.as_deref(),
    )?;
    let overrides = BinaryOverrides {
        polkit_max_retries: cli.max_retries,
        polkit_object_path: cli.object_path,
        ..BinaryOverrides::default()
    };
    let settings = resolve(&cli.common, &overrides, file, cfg_dir.as_deref())?;
    logger::init(&settings)?;

    let ui = Arc::new(WaylandPrompter::new(settings.theme, settings.timeout));
    let config = PolkitConfig {
        object_path: settings.polkit_object_path,
        max_retries: settings.polkit_max_retries,
    };

    let rt = tokio::runtime::Runtime::new().map_err(|e| {
        FrontendError::App(askr_app::AppError::Polkit(format!(
            "cannot start async runtime: {e}"
        )))
    })?;
    rt.block_on(serve(ui, config))?;
    Ok(())
}
