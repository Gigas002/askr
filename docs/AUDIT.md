# Audit

A whole-application audit of `askr` (2026-12-24, through commit `644d0f6`) in six parts:
bugs (§2), performance (§3), security and robustness (§4), usability (§5), code quality,
tests and project hygiene (§6), and architecture and layers (§7, against
`docs/ARCHITECTURE.md` and `crates/README.md`). §8 lists what was left open, and §9 is the
checklist to re-run the audit.

Each finding says what was found, how serious it is, and what was done: **fixed** (with
the commit), **accepted** (with the reason), or **OK** (checked, nothing to do).

Severity: **high** (a crash in normal use, data loss, a broken state, a security hole
reachable by normal input), **medium** (wrong behavior in a reachable case, an ignored
setting, a large waste of time or memory), **low** (hardening, polish, or needs an unusual
setup).

## 1. Method

Every crate (`askr-core`, `askr-gui-ui`, `askr-wayland`, `askr-app`, `askr`), every example
file (`examples/config.toml`, `examples/theme.toml`, systemd units), all GitHub Actions
workflows, and `deny.toml` were reviewed.

Verification performed:
- Quality gates across all three feature levels (`--no-default-features`, default,
  `--all-features`): `cargo fmt --all -- --check`, `typos`, `scripts/check_crates.py`,
  `cargo deny check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features`.
- Stress test: `scripts/stress.sh 20` (`runs: 20 x 9 binaries, failures: 0`).
- Coverage: `scripts/coverage.sh` (`cargo-llvm-cov --workspace --all-features --summary-only`).
- Release build (`cargo build --release --workspace --all-features`) verified in an
  isolated scratch `HOME` with `env -i` and measured with `scripts/measure.py`.
- Never touched real user config, running session D-Bus daemons, or live Wayland surfaces.

## 2. Bugs

| Area | Finding | Status |
| ---- | ------- | ------ |
| `[sx-aes-1]` DH validation | Trivial/out-of-range peer public keys (`0`, `1`, `>= p - 1`), missing `[sx-aes-1]` header, non-block-aligned ciphertexts, and invalid base64 are rejected without panicking; verified against `oo7`'s known-answer test vector. | OK |
| GCR variant wrapping | Both single-wrapped (`oo7-daemon`) and double-wrapped (`gnome-keyring-daemon` / libgcr) `Variant` properties are decoded, and double-wrapped replies are emitted for mutual compatibility. | OK |
| Rustdoc private link | `FieldViewModel` doc comment linked to private `SecretBuffer`, failing `RUSTDOCFLAGS="-D warnings" cargo doc`. | Fixed, low (`644d0f6`) |
| Minimal build warning | `askr-app` had an unused `tracing` warning under `--no-default-features` because `hardening::forbid_dumps` did not log. | Fixed, low (`644d0f6`) |

## 3. Performance

| Area | Finding | Status |
| ---- | ------- | ------ |
| CLI startup & RSS (`askr-demo --help`) | **2.79 ms** median (2.49 ms min), **5.7 MB** peak RSS (20 runs, `scripts/measure.py`). Stripped binary: **5.5 MB**. | OK |
| CLI startup & RSS (`askr-keyring --help`) | **2.92 ms** median (2.57 ms min), **6.0 MB** peak RSS (20 runs, `scripts/measure.py`). Stripped binary: **8.8 MB**. | OK |
| CLI startup & RSS (`askr-polkit --help`) | **2.88 ms** median (2.71 ms min), **6.0 MB** peak RSS (20 runs, `scripts/measure.py`). Stripped binary: **8.3 MB**. | OK |
| Bounded allocations | Untrusted D-Bus strings capped at `MAX_TEXT_CHARS` (2048), password buffers capped at `MAX_SECRET_CHARS` (1024), clipboard paste capped at `MAX_CLIPBOARD_BYTES` (4096), config/theme files capped at 256 KiB. | OK |

Not measured: live Wayland compositor frame latency and live D-Bus end-to-end roundtrip
(requires an active `wlr-layer-shell` compositor and `oo7-daemon` / `polkitd` session).

## 4. Security and robustness

| Area | Finding | Status |
| ---- | ------- | ------ |
| Process dumps & tracing | All three binaries call `askr_app::hardening::forbid_dumps()` (`PR_SET_DUMPABLE = 0`, `RLIMIT_CORE = 0`) via safe `rustix` before parsing CLI or touching secrets. `#![forbid(unsafe_code)]` workspace-wide. | OK |
| Secret redaction & zeroization | `SecretString` wraps `Zeroizing<String>` with `[REDACTED]` `Debug`/`Display`; dialog `SecretBuffer` zeroizes on clear and drop; `GcrSecretExchange` private key and derived AES-128 transport keys use `Zeroizing`. | OK |
| Caller authorization | `askr-keyring` verifies `/proc/<pid>/exe` basename against `CallerPolicy` (default: `["oo7-daemon", "gnome-keyring-daemon"]`, stripping Linux ` (deleted)` suffix). | OK |
| Exclusive grab safety | Watchdog timer (default 120s, configurable `1..=3600`s) triggers `CancelToken` and wakes `calloop`, tearing down the layer surface on timeout, external D-Bus cancel, or error. | OK |
| Untrusted text sanitization | `sanitize_text` / `sanitize_single_line` strip ANSI escape sequences and control characters before rendering. | OK |
| Dependencies (`cargo deny check`) | `zbus-polkit-agent` pulls in `systemd` / `libsystemd-sys` (`LGPL-2.1-or-later WITH GCC-exception-2.0`). Allowed in `deny.toml` and recorded in `docs/DECISIONS.md`. Final result: `advisories ok, bans ok, licenses ok, sources ok`. | Fixed, low (`644d0f6`) |

## 5. Usability

| Area | Finding | Status |
| ---- | ------- | ------ |
| Unknown config/theme keys | Both `FileConfig` and `ThemeOverrides` use `#[serde(deny_unknown_fields)]`; typos exit with code `2` naming the file and key. | OK |
| Missing Wayland compositor | Running `askr-demo` without `WAYLAND_DISPLAY` exits with code `1` and a one-line `error: cannot connect to Wayland compositor: ...` on stderr. | OK |
| Examples in sync | `examples/config.toml` and `examples/theme.toml` are tested against `Settings::default()` and `Theme::default()`. | OK |

## 6. Code quality, tests and hygiene

| Area | Finding | Status |
| ---- | ------- | ------ |
| Coverage | **59.04%** lines / **63.39%** regions overall (`scripts/coverage.sh`). Headless crates: `askr-gui-ui` 89–100% per module, `askr-core` ~90–95%, `askr-wayland::port` 94.3%. Uncovered lines are concentrated in live Wayland compositor callbacks (`askr-wayland/src/overlay`) and daemon `main.rs` entry points. | OK |
| Gates | `fmt`, `typos`, `crates`, `deny`, `clippy` (minimal/default/full), `test` (minimal/default/full, 74 tests), and `doc` (`-D warnings`) all pass. | Fixed, low (`644d0f6`) |
| Flaky tests | `scripts/stress.sh 20`: `runs: 20 x 9 binaries, failures: 0`. | OK |

## 7. Architecture and layers

| Area | Finding | Status |
| ---- | ------- | ------ |
| Crate rules | `scripts/check_crates.py`: `5 crates follow crates/README.md`. | OK |
| Domain | `askr-core` performs zero IO, zero D-Bus, zero Wayland, zero UI rendering, and holds no clock. | OK |
| Design system | `askr-gui-ui` depends only on `vello_cpu`, `parley`, `thiserror`, `tracing`; no workspace crate dependencies. | OK |
| Platform | `askr-wayland` depends only on Wayland/`smithay-client-toolkit` crates; exposes `DisplayPort` + `ScriptedDisplay`. | OK |
| Use cases | `askr-app` holds `Clock`, `hardening`, `PromptUi`/`ConversationUi` ports, `keyring`, and `polkit` behind optional Cargo features (`keyring`, `polkit`). | OK |
| Docs | `README.md`, `crates/README.md`, per-crate READMEs, `docs/DECISIONS.md`, and `docs/PLAN.md` agree with the code. | OK |

## 8. Left open

- **Live compositor and D-Bus integration verification.** `askr-wayland::overlay`, live
  `oo7-daemon` / `gnome-keyring-daemon` secret unlock, and live `polkitd` PAM elevation
  require a running Wayland compositor (`niri`, `sway`, `hyprland`) and session/system bus.
  Manual checklist:
  1. Run `askr-demo --mode unlock` (and `new`, `confirm`, `polkit`, `touch`) under a live
     Wayland session; verify HiDPI sharpness, focus, reveal toggle, paste, Esc, and Enter.
  2. Start `askr-keyring` and trigger a locked keyring unlock via `oo7-daemon` or
     `gnome-keyring-daemon`.
  3. Start `askr-polkit` and run `pkexec true` (test wrong password retry, Cancel, and
     FIDO2 touch if configured in `/etc/pam.d/polkit-1`).
- **GPG pinentry (`askr-pinentry`).** Intentionally excluded from v1 per user scope decision.

## 9. Re-running the audit

```sh
scripts/gates.sh
scripts/stress.sh 20
scripts/coverage.sh
cargo build --release --workspace --all-features
python3 scripts/measure.py -n 20 \
  "demo_help=./target/release/askr-demo --help" \
  "keyring_help=./target/release/askr-keyring --help" \
  "polkit_help=./target/release/askr-polkit --help"
```
