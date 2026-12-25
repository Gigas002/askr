# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

## [0.2.0] - 2026-12-25

### Added

- `askr-pinentry`: Wayland layer-shell pinentry for `gpg-agent` over the Assuan protocol
  (`pinentry` Cargo feature, on by default): passphrases and PINs, new passphrases with a
  repeat field, yes/no/cancel questions, messages, and `pinentry-timeout`. Set it as
  `pinentry-program` in `gpg-agent.conf`; without a Wayland display GnuPG gets
  "No pinentry".
- `askr-demo --mode trust` and `--mode message`: previews of a three-way question and of a
  message with a single button.

## [0.1.0] - 2026-12-24

### Added

- `askr-keyring`: Wayland layer-shell keyring prompter claiming
  `org.gnome.keyring.SystemPrompter` over `zbus` 6 with pure-Rust `[sx-aes-1]` DH-1536 +
  HKDF-SHA256 + AES-128-CBC secret exchange; authorizes both `oo7-daemon` and
  `gnome-keyring-daemon` out of the box and supports both single- and double-wrapped GCR
  variant properties.
- `askr-polkit`: Wayland layer-shell PolicyKit1 authentication agent over
  `zbus-polkit-agent` 0.6 (`zbus` 6) with PAM password/echo prompts, FIDO2/hardware-key
  touch waiting states, configurable retries, multi-user identity switching, and
  `CancelAuthentication`.
- `askr-demo`: interactive Wayland overlay preview tool (`unlock`, `new`, `confirm`,
  `polkit`, `touch` modes) for verifying prompt layouts and custom themes.
- Pure-Rust minimalist CPU rendering (`askr-gui-ui`) with `vello_cpu` 0.5 and `parley`
  0.14: `tofi-rs`/`abar`-style bordered box, pure typography (no icons/images/shadows),
  `Ctrl+R` password reveal toggle, and exact pointer hit-testing.
- Wayland platform (`askr-wayland`) on `smithay-client-toolkit` 0.21 with
  `wlr-layer-shell` (`Layer::Overlay`, exclusive keyboard interactivity), double-buffered
  SHM pools, fractional/integer HiDPI scaling, XKB keyboard with repeat, cursor shapes,
  bounded clipboard paste (`Ctrl+V`), and `calloop` external cancellation wakeup.
- TOML configuration (`~/.config/askr/config.toml`) and theming
  (`~/.config/askr/theme.toml`) with strict `deny_unknown_fields`, tested `examples/`,
  and systemd user units (`examples/systemd/`).
- Safe process hardening (`PR_SET_DUMPABLE = 0`, `RLIMIT_CORE = 0` via `rustix`),
  zeroized secret buffers, watchdog grab-release timeout, and `#![forbid(unsafe_code)]`
  workspace-wide.
