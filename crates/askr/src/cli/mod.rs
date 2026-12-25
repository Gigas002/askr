//! Command-line argument definitions for `askr-keyring`, `askr-polkit`, and `askr-demo`.

use std::path::PathBuf;

use clap::{Args, Parser, ValueEnum};

#[cfg(test)]
mod tests;

/// Common flags shared across all `askr` binaries.
#[derive(Debug, Clone, Default, Args)]
pub struct CommonArgs {
    /// Path to a TOML configuration file (default: `$XDG_CONFIG_HOME/askr/config.toml`).
    #[arg(long, value_name = "PATH", conflicts_with = "no_config")]
    pub config: Option<PathBuf>,

    /// Ignore any configuration file and use built-in defaults plus CLI flags.
    #[arg(long)]
    pub no_config: bool,

    /// Path to a TOML theme override file.
    #[arg(long, value_name = "PATH")]
    pub theme: Option<PathBuf>,

    /// Watchdog timeout in seconds before releasing exclusive keyboard grab (`1..=3600`).
    #[arg(long, value_name = "SECS")]
    pub timeout: Option<u64>,

    /// Log verbosity level (`error`, `warn`, `info`, `debug`, `trace`).
    #[arg(long, value_name = "LEVEL")]
    pub log_level: Option<String>,

    /// Append logs to this file instead of stderr.
    #[arg(long, value_name = "PATH")]
    pub log_file: Option<PathBuf>,
}

/// CLI for `askr-keyring` (`org.gnome.keyring.SystemPrompter` daemon).
#[derive(Debug, Parser)]
#[command(
    name = "askr-keyring",
    version,
    about = "Wayland layer-shell keyring prompter for oo7-daemon and gnome-keyring-daemon"
)]
pub struct KeyringCli {
    /// Shared options.
    #[command(flatten)]
    pub common: CommonArgs,

    /// Allow any D-Bus caller executable (for local testing only; unsafe in normal sessions).
    #[arg(long)]
    pub allow_any_caller: bool,
}

/// CLI for `askr-polkit` (PolicyKit1 authentication agent daemon).
#[derive(Debug, Parser)]
#[command(
    name = "askr-polkit",
    version,
    about = "Wayland layer-shell PolicyKit1 authentication agent"
)]
pub struct PolkitCli {
    /// Shared options.
    #[command(flatten)]
    pub common: CommonArgs,

    /// Maximum PAM authentication attempts before failing (`1..=10`).
    #[arg(long, value_name = "N")]
    pub max_retries: Option<u8>,

    /// D-Bus object path exported for the authentication agent.
    #[arg(long, value_name = "PATH")]
    pub object_path: Option<String>,
}

/// Interactive preview mode for `askr-demo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum DemoMode {
    /// Keyring unlock prompt with optional remember checkbox.
    #[default]
    Unlock,
    /// New keyring password prompt with strength meter and confirmation input.
    New,
    /// Simple confirm/cancel prompt without a password field.
    Confirm,
    /// Three-way yes/no/cancel question.
    Trust,
    /// Message with a single acknowledge button.
    Message,
    /// Polkit prompt with multi-user identity selector and error banner.
    Polkit,
    /// FIDO2 / hardware security key touch waiting state.
    Touch,
}

/// CLI for `askr-demo` (interactive Wayland overlay preview tool).
#[derive(Debug, Parser)]
#[command(
    name = "askr-demo",
    version,
    about = "Preview askr prompt overlays and theme settings on Wayland"
)]
pub struct DemoCli {
    /// Shared options.
    #[command(flatten)]
    pub common: CommonArgs,

    /// Which prompt layout to preview.
    #[arg(long, value_enum, default_value_t = DemoMode::Unlock)]
    pub mode: DemoMode,
}
