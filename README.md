# askr

Wayland-native keyring prompter, PolicyKit1 authentication agent and GnuPG pinentry rendered
on CPU with `vello_cpu` and `parley` over `smithay-client-toolkit` (`wlr-layer-shell`),
inspired by
[`psst`](https://github.com/phisch/psst), [`oo7`](https://github.com/linux-credentials/oo7),
and [`polkit-waycrate`](https://github.com/waycrate/polkit-waycrate).

## Features

- **`askr-keyring`**: claims `org.gnome.keyring.SystemPrompter` over `zbus` 6 with pure-Rust
  `[sx-aes-1]` DH-1536 + HKDF-SHA256 + AES-128-CBC secret exchange. Authorizes both
  `oo7-daemon` and `gnome-keyring-daemon` out of the box (configurable) and handles both
  single-wrapped and double-wrapped GCR variants.
- **`askr-polkit`**: registers a PolicyKit1 authentication agent via `zbus-polkit-agent` 0.6
  (`zbus` 6) supporting PAM password prompts, echoed prompts, FIDO2/hardware-key touch waits,
  retries, and multi-user identity switching.
- **`askr-pinentry`**: asks for GnuPG passphrases and PINs on behalf of `gpg-agent` over the
  Assuan protocol: new passphrases with a repeat field (and a strength meter if the agent
  asks for a quality bar), yes/no/cancel questions, and messages. Never stores a passphrase; needs a Wayland session.
- **`askr-demo`**: previews all prompt layouts (`unlock`, `new`, `confirm`, `trust`,
  `message`, `polkit`, `touch`) and custom themes on Wayland.
- **Minimalist & CPU-rendered**: barebones `tofi-rs`/`abar`-style bordered box and pure
  typography (`vello_cpu` + `parley`, zero icons/images/shadows) over `wlr-layer-shell`
  with exclusive keyboard interactivity, HiDPI fractional/integer scaling, clipboard paste
  (`Ctrl+V`), `Ctrl+R` reveal toggle, and zero idle SHM/GPU memory between prompts.
- **Hardened**: `PR_SET_DUMPABLE = 0` and `RLIMIT_CORE = 0` via safe `rustix`, zeroized
  secret buffers, watchdog timeout releasing exclusive grabs, `#![forbid(unsafe_code)]`
  workspace-wide.

## Install

System build dependencies on Linux: `pkg-config`, `libwayland-dev`, `libfontconfig1-dev`,
`libxkbcommon-dev`, and `libsystemd-dev` (only needed with the `polkit` feature).

```sh
cargo install --path crates/askr
```

Or build slim variants:

```sh
# Keyring prompter + demo only (no libsystemd)
cargo build --release -p askr --no-default-features --features keyring

# Pinentry + demo only (no D-Bus, no libsystemd)
cargo build --release -p askr --no-default-features --features pinentry

# Polkit agent + demo only
cargo build --release -p askr --no-default-features --features polkit

# Demo preview tool only
cargo build --release -p askr --no-default-features
```

## Usage

Start the daemons from your compositor autostart or install the systemd user units under
[`examples/systemd/`](examples/systemd/):

```sh
askr-keyring
askr-polkit
```

`askr-pinentry` is not a daemon: `gpg-agent` starts it for each prompt. Name it by its
absolute path in `~/.gnupg/gpg-agent.conf`, then run `gpg-connect-agent reloadagent /bye`:

```text
pinentry-program /usr/bin/askr-pinentry
```

Without a Wayland display (over SSH, on a bare TTY) it can't ask, and GnuPG reports
"No pinentry". `gpg-agent` passes the display of the calling program on; if prompts fail
only for programs without one, start the agent with the session's `WAYLAND_DISPLAY`
(`systemctl --user import-environment WAYLAND_DISPLAY`). `pinentry-timeout` in
`gpg-agent.conf` overrides `timeout_secs`.

Preview prompt layouts and custom themes:

```sh
askr-demo --mode unlock
askr-demo --mode new
askr-demo --mode confirm
askr-demo --mode trust
askr-demo --mode message
askr-demo --mode polkit
askr-demo --mode touch
```

## Configuration & Theming

- Config: `~/.config/askr/config.toml` (all keys optional; see
  [`examples/config.toml`](examples/config.toml)).
- Theme: `~/.config/askr/theme.toml` (or `--theme PATH`; see
  [`examples/theme.toml`](examples/theme.toml)).

Unknown keys in either TOML file fail with exit code `2` and name the offending file and key.

## Exit codes

- `0`: success
- `1`: runtime failure (Wayland connection, D-Bus registration, IO)
- `2`: invalid CLI usage, missing explicit `--config`, or invalid TOML/theme value

## Development

```sh
scripts/gates.sh       # fmt, typos, crate rules, deny, clippy x3, tests x3, docs
scripts/gates.sh quick # fmt, clippy and tests at the default level
scripts/stress.sh 20   # every test binary 20 times in parallel
```

[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) describes the architecture and rules;
[`crates/README.md`](crates/README.md) defines the crate boundaries.

## License

`GPL-3.0-only`, see [LICENSE](LICENSE).
