//! End-to-end CLI and example config/theme integration tests for `askr` binaries.

use std::path::PathBuf;
use std::process::Command;

use askr::cli::CommonArgs;
use askr::config::{load_config_file, load_theme_file};
use askr::settings::{BinaryOverrides, Settings, resolve};
use askr_core::Theme;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

/// Build an isolated command with a cleared environment, preserving `LLVM_PROFILE_FILE`
/// when running under `cargo llvm-cov` so coverage runs do not litter `default_*.profraw`
/// files inside `crates/askr/`.
fn isolated_cmd(bin: &str) -> Command {
    let mut cmd = Command::new(bin);
    cmd.env_clear();
    if let Ok(profile) = std::env::var("LLVM_PROFILE_FILE") {
        cmd.env("LLVM_PROFILE_FILE", profile);
    }
    cmd
}

#[test]
fn example_config_parses_and_matches_defaults() {
    let path = workspace_root().join("examples/config.toml");
    let file = load_config_file(&path).expect("examples/config.toml must parse");
    let resolved = resolve(
        &CommonArgs::default(),
        &BinaryOverrides::default(),
        Some(file),
        None,
    )
    .expect("examples/config.toml must resolve");
    assert_eq!(resolved, Settings::default());
}

#[test]
fn example_theme_parses_and_matches_defaults() {
    let path = workspace_root().join("examples/theme.toml");
    let overrides = load_theme_file(&path).expect("examples/theme.toml must parse");
    let theme = Theme::default()
        .apply_overrides(overrides)
        .expect("examples/theme.toml must apply cleanly");
    assert_eq!(theme, Theme::default());
}

#[test]
fn askr_demo_help_and_version_exit_0() {
    let help = isolated_cmd(env!("CARGO_BIN_EXE_askr-demo"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(help.status.success());
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("--mode"));
    assert!(stdout.contains("--theme"));

    let version = isolated_cmd(env!("CARGO_BIN_EXE_askr-demo"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    assert!(String::from_utf8_lossy(&version.stdout).contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn askr_demo_missing_explicit_config_exits_2_and_names_path() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("does-not-exist.toml");
    let out = isolated_cmd(env!("CARGO_BIN_EXE_askr-demo"))
        .env("HOME", dir.path())
        .arg("--config")
        .arg(&missing)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("does-not-exist.toml"));
}

#[test]
fn askr_demo_typo_in_config_exits_2_and_names_key() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = dir.path().join("config.toml");
    std::fs::write(&cfg, "unknown_option = 123\n").unwrap();

    let out = isolated_cmd(env!("CARGO_BIN_EXE_askr-demo"))
        .env("HOME", dir.path())
        .arg("--config")
        .arg(&cfg)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("unknown_option"));
}

#[test]
fn askr_demo_without_wayland_display_exits_1_with_clear_error() {
    let dir = tempfile::tempdir().unwrap();
    let out = isolated_cmd(env!("CARGO_BIN_EXE_askr-demo"))
        .env("HOME", dir.path())
        .arg("--no-config")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("Wayland"));
}

#[cfg(feature = "keyring")]
#[test]
fn askr_keyring_help_and_bad_timeout_work() {
    let help = isolated_cmd(env!("CARGO_BIN_EXE_askr-keyring"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(help.status.success());

    let dir = tempfile::tempdir().unwrap();
    let bad = isolated_cmd(env!("CARGO_BIN_EXE_askr-keyring"))
        .env("HOME", dir.path())
        .args(["--no-config", "--timeout", "0"])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("timeout_secs"));
}

#[cfg(feature = "polkit")]
#[test]
fn askr_polkit_help_and_bad_retries_work() {
    let help = isolated_cmd(env!("CARGO_BIN_EXE_askr-polkit"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(help.status.success());

    let dir = tempfile::tempdir().unwrap();
    let bad = isolated_cmd(env!("CARGO_BIN_EXE_askr-polkit"))
        .env("HOME", dir.path())
        .args(["--no-config", "--max-retries", "0"])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("max_retries"));
}

/// Run `askr-pinentry` on `requests` with the display option `gpg-agent` passes.
#[cfg(feature = "pinentry")]
fn pinentry(requests: &str) -> std::process::Output {
    use std::io::Write;
    use std::process::Stdio;

    let dir = tempfile::tempdir().unwrap();
    let mut child = isolated_cmd(env!("CARGO_BIN_EXE_askr-pinentry"))
        .env("HOME", dir.path())
        .args(["--display", ":0"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(requests.as_bytes()).unwrap();
    drop(stdin);
    child.wait_with_output().unwrap()
}

#[cfg(feature = "pinentry")]
#[test]
fn askr_pinentry_speaks_assuan_on_stdout_only() {
    let out = pinentry("OPTION ttyname=/dev/tty1\nGETINFO flavor\nBYE\n");
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "OK Pleased to meet you\nOK\nD askr\nOK\nOK closing connection\n"
    );
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
}

#[cfg(feature = "pinentry")]
#[test]
fn askr_pinentry_without_wayland_display_reports_no_pinentry_and_keeps_serving() {
    let out = pinentry("GETPIN\nCONFIRM\nNOP\n");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<_> = stdout.lines().collect();
    assert_eq!(lines.len(), 4, "{stdout}");
    for line in &lines[1..3] {
        assert!(line.starts_with("ERR 83886165 No pinentry <"), "{line}");
        assert!(line.contains("Wayland"), "{line}");
    }
    assert_eq!(lines[3], "OK");
}
