# Plan: askr

## Goal

A lightweight, Wayland-native keyring prompter, polkit authentication agent and GnuPG
pinentry written in Rust, inspired by `psst`, `oo7`, and `polkit-waycrate`, rendered on CPU with `vello_cpu`
and `parley` over `smithay-client-toolkit` (`wlr-layer-shell`). Done means `askr-keyring`,
`askr-polkit`, `askr-pinentry`, and `askr-demo` build cleanly at all three Cargo feature levels, pass every
quality gate and stress run, handle both `oo7-daemon` and `gnome-keyring-daemon` prompts
plus polkit PAM conversations (password, FIDO2/touch info wait, retries, multi-user
switching) and `gpg-agent` requests, and ship with tested examples, systemd user units, and an audit report.

## Decisions

Asked (2026-12-24, in the QA selector):

- **License**: `GPL-3.0-only` across the workspace (compatible with `zbus-polkit-agent`).
- **Binaries**: Separate binaries — `askr-keyring`, `askr-polkit`, and `askr-demo`; since
  2026-12-25 also `askr-pinentry`.
- **Config & theming**: TOML (`~/.config/askr/config.toml` + optional `theme.toml`), strict
  `deny_unknown_fields`.
- **Scope (v1)**: Keyring prompter (`org.gnome.keyring.SystemPrompter` authorizing both
  `oo7-daemon` and `gnome-keyring-daemon`) + Polkit authentication agent (PAM password,
  info/FIDO2 touch wait, retries, multi-user identity selector); no GPG pinentry in v1 (added after
  it, milestone 7).
- **Repository & branch**: `/home/gigas/Documents/repos/askr` bootstrapped from
  `rust-template` on `master`.

Chosen (details in [DECISIONS.md](DECISIONS.md)): five layered crates with three binaries
in `crates/askr/`; pure `kurbo` vector icons (zero SVG/image deps); in-process layer-shell
surfaces created on demand and destroyed on close (zero idle SHM/GPU memory); safe process
hardening via `rustix`; single `zbus` 6 across both keyring and polkit backends.

## Interface

**Commands**

```text
askr-keyring [--config PATH | --no-config] [--theme PATH] [--log-level LEVEL] [--log-file PATH] [--timeout SECS]
askr-polkit  [--config PATH | --no-config] [--theme PATH] [--log-level LEVEL] [--log-file PATH] [--timeout SECS]
askr-pinentry [--config PATH | --no-config] [--theme PATH] [--log-level LEVEL] [--log-file PATH] [--timeout SECS]
askr-demo    [--config PATH | --no-config] [--theme PATH] [--mode unlock|new|confirm|trust|message|polkit|touch] [--log-level LEVEL] [--log-file PATH] [--timeout SECS]
```

**Config** (`~/.config/askr/config.toml`, all optional; `examples/config.toml`)

| Key | Default | Meaning | Flag |
| --- | ------- | ------- | ---- |
| `theme` | none (built-in dark theme) | Path to `theme.toml` (relative to `~/.config/askr/` or absolute) | `--theme` |
| `timeout_secs` | `120` | Watchdog timeout releasing exclusive keyboard grab (`1..=3600`) | `--timeout` |
| `log_level` | `"info"` | `error`, `warn`, `info`, `debug`, `trace` | `--log-level` |
| `log_file` | none (stderr) | Optional log file path | `--log-file` |
| `keyring.allowed_callers` | `["oo7-daemon", "gnome-keyring-daemon"]` | Permitted D-Bus caller executable basenames | — |
| `keyring.allow_any_caller` | `false` | Bypass caller executable check (testing only) | — |
| `polkit.max_retries` | `3` | PAM authentication retry limit (`1..=10`) | — |
| `polkit.object_path` | `"/org/askr/PolicyKit1/AuthenticationAgent"` | D-Bus agent object path | — |

**Theme** (`~/.config/askr/theme.toml`, all optional; `examples/theme.toml`): colors
(`#rrggbb` / `#rrggbbaa`), font family/sizes, card width/radius/padding/gap/shadow, field,
reveal icon, strength bar, checkbox, buttons, banners, and hint styles.

**Output**: `askr-keyring` and `askr-polkit` run as background session daemons (diagnostics
on stderr or `--log-file`, nothing on stdout). `askr-pinentry` is started by `gpg-agent` and
speaks the Assuan protocol on stdin and stdout. `askr-demo` opens a preview dialog and
prints the outcome summary (redacting secrets) on stdout.
**Exit codes**: `0` success, `1` runtime/D-Bus/Wayland failure, `2` bad usage or config.

**Files**: reads `~/.config/askr/config.toml` and optional `theme.toml`; appends to
`--log-file` if set. Never writes user config or secrets to disk.

## Architecture

See [crates/README.md](../crates/README.md) for the crate graph and dependency rules.

| Crate | Module | Responsibility |
| ----- | ------ | -------------- |
| `askr-core` | `error/` `secret/` `secret_exchange/` `theme/` `prompt/` `dialog/` `caller/` `assuan/` | Domain types, zeroized secrets, `[sx-aes-1]` DH/AES crypto, Assuan wire format, strength meter, theme parsing, pure Elm dialog state machine & view model, caller allow-list |
| `askr-gui-ui` | `error/` `tokens/` `atoms/` `molecules/` | `vello_cpu` + `parley` design system: BGRA canvas, wrapped/single-line text, vector icons, field, checkbox, buttons, banners, strength bar, identity pills, centered card + hit regions |
| `askr-wayland` | `error/` `event/` `port/` `overlay/` | `smithay-client-toolkit` 0.21 `wlr-layer-shell` overlay, double-buffered SHM pool, HiDPI fractional/integer scale, XKB keyboard + repeat, pointer + cursor shape, clipboard paste, external cancel wakeup |
| `askr-app` | `error/` `clock/` `hardening/` `prompter/` `keyring/` `polkit/` `pinentry/` | `Clock` port, safe `rustix` hardening, `PromptUi`/`ConversationUi`/`PinentryUi` ports, `org.gnome.keyring.SystemPrompter` service (`zbus 6`), polkit agent (`zbus-polkit-agent 0.6`), pinentry server |
| `askr` | `cli/` `config/` `settings/` `logger/` `error/` `runner/` `bin/askr-{keyring,polkit,pinentry,demo}/` | Thin binaries, TOML config/theme loading, settings resolution, tracing setup, Wayland+vello dialog loop implementing the UI ports |

**Dialog visual layout** (inspired by `psst`):

```text
┌──────────────────────────────────────────────────────────┐
│  [🔒]  Heading (24px)                                    │
│                                                          │
│  Description text wrapped across lines...                │
│                                                          │
│  [ Identity: alice ▾ ]          (polkit, if >1 identity) │
│  ┌────────────────────────────────────────────────────┐  │
│  │ ⚠ Warning or PAM error banner                      │  │
│  └────────────────────────────────────────────────────┘  │
│  ┌──────────────────────────────────────────────┬────┐   │
│  │ ••••••••••|                                  │ 👁 │   │
│  └──────────────────────────────────────────────┴────┘   │
│  ████████████░░░░░░░░░░░░░░░░░  (strength, if new pw)    │
│  ┌───────────────────────────────────────────────────┐   │
│  │ Confirm password                                  │   │
│  └───────────────────────────────────────────────────┘   │
│  [✓] Automatically unlock in the future (optional)       │
│                                                          │
│  ↵ unlock · Esc cancel          [ Cancel ]  [ Unlock ]   │
└──────────────────────────────────────────────────────────┘
```

**Features**:
- `askr-app` and `askr`: `default = ["keyring", "pinentry", "polkit"]`; `pinentry` (no
  dependencies); `keyring` (optional `zbus`,
  `tokio`, `futures-util`); `polkit` (optional `zbus-polkit-agent`, `tokio`).
- `--no-default-features` compiles `askr-core`, `askr-gui-ui`, `askr-wayland`, `askr-app`
  (core/ports/hardening), and `askr-demo` with zero D-Bus/systemd dependencies.

## Risks and unknowns

| Risk | Mitigation |
| ---- | ---------- |
| `zbus` 6 GCR variant double-wrapping differences between `gnome-keyring-daemon` and `oo7-daemon` | Accept both single- and double-wrapped variants on input, emit double-wrapped variants on output (matches `oo7`'s `double_value_optional` and `gnome-keyring`'s `gcr-system-prompt`), verified with unit tests |
| `zbus-polkit-agent` 0.6 API / `libsystemd` linking | Resolve in `Cargo.lock` early and wrap `PolkitAgentSession` behind a trait port so conversation logic is tested without root |
| External cancellation waking a blocking Wayland event loop | Use a `rustix` pipe/eventfd polled alongside the Wayland connection fd so `CancelToken::trigger()` wakes the loop immediately with zero polling jitter |
| `vello_cpu` 0.5 / `parley` 0.14 text shaping without system fonts in minimal CI | Always include `GenericFamily::SansSerif`/`Monospace` fallbacks and keep layout tests resilient |

## Milestones and steps

### 1. Workspace & Core (`askr-core`)
- [x] 1.1 Bootstrap workspace from `rust-template`, update crate rules, CI, decisions, plan.
- [x] 1.2 Implement `askr-core`: `error`, `secret`, `secret_exchange` (`[sx-aes-1]`), `theme`, `prompt`, `dialog`, `caller` with comprehensive unit tests.

### 2. Design system (`askr-gui-ui`)
- [x] 2.1 Implement `askr-gui-ui`: minimalist `tokens`, `atoms` (`canvas`, `frame`, `text`), `molecules/prompt` (pure text + bordered box, zero icons/shadows) with in-memory canvas & hit-test tests.

### 3. Wayland platform (`askr-wayland`)
- [x] 3.1 Implement `askr-wayland`: `error`, `event`, `port` (`DisplayPort` + fake), `overlay` (`smithay-client-toolkit` 0.21 layer-shell overlay, SHM pool, HiDPI, XKB keyboard, pointer, cursor shape, clipboard paste, cancel pipe).

### 4. Use cases & D-Bus services (`askr-app`)
- [x] 4.1 Implement `askr-app`: `error`, `clock`, `hardening` (`rustix`), `prompter` ports, `keyring` (`zbus 6` `org.gnome.keyring.SystemPrompter`), `polkit` (`zbus-polkit-agent 0.6` PAM conversation & multi-user switching), with unit tests over hand-written fakes.

### 5. Binaries, config, examples, systemd units (`askr`)
- [x] 5.1 Implement `askr` shared frontend (`cli`, `config`, `settings`, `logger`, `error`, `runner`) and `askr-keyring`, `askr-polkit`, `askr-demo` binaries + integration tests + `examples/config.toml`, `examples/theme.toml`, systemd user units, README.

### 6. Verification, audit & release prep
- [x] 6.1 Verify release binaries in a scratch `HOME`, run `scripts/stress.sh 20`, audit into `docs/AUDIT.md`, write `CHANGELOG.md`, run full `scripts/gates.sh`.

### 7. Pinentry (`askr-pinentry`)
- [x] 7.1 Dialog: reject button, one-button messages, mismatch text and initial focus from the caller.
- [x] 7.2 `askr-core` `assuan/`: command lines, percent-escaping, data lines, GnuPG error codes.
- [x] 7.3 `askr-app` `pinentry/`: server over byte streams with the `PinentryUi` port, tested on scripted sessions.
- [x] 7.4 `askr-pinentry` binary, timeouts, docs, release archive.

## Progress

- [x] 1.1 Bootstrapped `askr` from `rust-template`, defined 5-crate architecture, CI workflows, `DECISIONS.md`, and `PLAN.md` (`8d11013`).
- [x] 1.2 Implemented `askr-core`: domain types, zeroized secrets, `[sx-aes-1]` crypto, theme, caller policy, and Elm-style dialog state machine (`5ac7ed8`).
- [x] 2.1 Implemented `askr-gui-ui`: `vello_cpu` 0.5 + `parley` 0.14 prompt design system with pure-vector icons and hit regions (`0835133`).
- [x] 3.1 Implemented `askr-wayland`: `smithay-client-toolkit` 0.21 `wlr-layer-shell` overlay, HiDPI, XKB keyboard, pointer, clipboard paste, and `DisplayPort` (`f964e0f`).
- [x] 4.1 Implemented `askr-app`: safe `rustix` hardening, `zbus` 6 `org.gnome.keyring.SystemPrompter` service, and `zbus-polkit-agent` 0.6 PolicyKit1 agent (`0650c17`).
- [x] 5.1 Implemented `askr-keyring`, `askr-polkit`, `askr-demo`, TOML config/theme resolution, Wayland runner, systemd units, examples, and README (`2c98396`).
- [x] 6.1 Resolved full-gate findings (`644d0f6`), verified stripped release binaries in scratch `HOME`, measured startup/RSS, computed coverage, and wrote `docs/AUDIT.md` and `CHANGELOG.md`.
- [x] 7.1 Extended the dialog with a reject button, one-button messages, caller-set mismatch text and initial focus (`fd2b45d`).
- [x] 7.2 Added the Assuan wire format to `askr-core` (`c9ab2b3`).
- [x] 7.3 Added the pinentry server and `PinentryUi` port to `askr-app` (`0988a51`).
- [x] 7.4 Added `askr-pinentry` (`d8c207a`); verified with `gpg` 2.4.9 and a scratch `GNUPGHOME` on a headless sway: new key, wrong and right passphrase, cancel, no display, and `gpg` killed during a prompt; questions, messages and the timeout by hand over the protocol.
