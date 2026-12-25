//! Entry point for `askr-demo` (interactive Wayland overlay preview tool).

use std::io::{self, Write};
use std::process::ExitCode;

use askr::cli::{DemoCli, DemoMode};
use askr::config::{default_config_dir, discover_and_load};
use askr::error::FrontendError;
use askr::logger;
use askr::runner::WaylandPrompter;
use askr::settings::{BinaryOverrides, resolve};
use askr_app::{CancelToken, hardening};
use askr_core::{IdentityOption, PromptMode, PromptOutcome, PromptSpec};
use clap::Parser;

fn main() -> ExitCode {
    if let Err(err) = hardening::forbid_dumps() {
        eprintln!("error: {err}");
        return ExitCode::from(1);
    }

    let cli = DemoCli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            err.exit_code()
        }
    }
}

fn run(cli: DemoCli) -> Result<(), FrontendError> {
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

    let spec = build_demo_spec(cli.mode);
    let prompter = WaylandPrompter::new(settings.theme, settings.timeout);
    let outcome = prompter.prompt_checked(spec, &CancelToken::new())?;

    let summary = match outcome {
        PromptOutcome::Submitted {
            secret: Some(secret),
            choice,
        } => format!("submitted secret (len={}, choice={choice})", secret.len()),
        PromptOutcome::Submitted {
            secret: None,
            choice,
        } => format!("confirmed (choice={choice})"),
        PromptOutcome::Rejected => "rejected".to_owned(),
        PromptOutcome::Cancelled => "cancelled".to_owned(),
        PromptOutcome::SwitchIdentity(idx) => format!("switch-identity ({idx})"),
    };
    let mut out = io::stdout().lock();
    if let Err(err) = writeln!(out, "{summary}")
        && err.kind() != io::ErrorKind::BrokenPipe
    {
        return Err(FrontendError::LogFile {
            path: "stdout".into(),
            source: err,
        });
    }
    Ok(())
}

fn build_demo_spec(mode: DemoMode) -> PromptSpec {
    match mode {
        DemoMode::Unlock => {
            let mut spec = PromptSpec::unlock(
                "Unlock Keyring",
                Some(
                    "An application wants access to the “Login” keyring, but it is locked."
                        .to_owned(),
                ),
            );
            spec.choice_label = Some("Automatically unlock this keyring whenever I'm logged in".to_owned());
            spec
        }
        DemoMode::New => PromptSpec::new_password(
            "Choose Password for New Keyring",
            Some(
                "An application wants to create a new keyring called “Default”. Choose the password you want to use for it."
                    .to_owned(),
            ),
        ),
        DemoMode::Confirm => PromptSpec::confirm(
            "Confirm Keyring Access",
            Some("Allow this application to read secrets from the “Default” keyring?".to_owned()),
        ),
        DemoMode::Trust => {
            let mut spec = PromptSpec::confirm(
                "Confirmation required",
                Some(
                    "Do you ultimately trust “Example Root CA” to correctly certify user certificates?"
                        .to_owned(),
                ),
            );
            spec.continue_label = "Yes".to_owned();
            spec.reject_label = Some("No".to_owned());
            spec
        }
        DemoMode::Message => PromptSpec::message(
            "Message",
            Some("Please use the smartcard reader's keypad for input.".to_owned()),
        ),
        DemoMode::Polkit => {
            let mut spec = PromptSpec::unlock(
                "Authentication required",
                Some(
                    "Authentication is required to run `/usr/bin/pacman` as the super user.\nAction: org.freedesktop.policykit.exec"
                        .to_owned(),
                ),
            );
            spec.continue_label = "Authenticate".to_owned();
            spec.warning = Some("Authentication failed, please try again.".to_owned());
            spec.identities = vec![
                IdentityOption {
                    index: 0,
                    uid: 1000,
                    username: "user".to_owned(),
                },
                IdentityOption {
                    index: 1,
                    uid: 0,
                    username: "root".to_owned(),
                },
            ];
            spec
        }
        DemoMode::Touch => {
            let mut spec = PromptSpec::unlock(
                "Authentication required",
                Some("Authentication is required to run administrative task.".to_owned()),
            );
            spec.mode = PromptMode::Waiting;
            spec.info_lines
                .push("Please touch your FIDO2 security key.".to_owned());
            spec
        }
    }
}
