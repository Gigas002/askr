//! Shared frontend infrastructure for the `askr-keyring`, `askr-polkit`, `askr-pinentry`, and
//! `askr-demo` binaries: CLI argument parsing, TOML config and theme discovery, settings resolution,
//! `tracing` subscriber setup, and the Wayland + `vello_cpu` dialog runner.

pub mod cli;
pub mod config;
pub mod error;
pub mod logger;
pub mod runner;
pub mod settings;
