# Decisions

Why the project is the way it is. One entry per decision: dependencies above all
(ARCHITECTURE.md §10.2), but also layouts, formats and trade-offs a newcomer would
question. Newest last. When a decision is reversed, add a new entry and point the old one
to it; don't delete history.

Format:

```markdown
## <YYYY-MM-DD> <short title>

**Decision**: <what>. **Why**: <the reason, the constraint>. **Alternatives**: <what else
was considered, and why not>. **Cost**: <weight, binary size, lock-in>, if any.
```

---

## Template defaults

These came with the template; revisit any that doesn't fit the project.

### Workspace: a library and a binary

(Superseded by "Layered crates in `crates/`" below.)

**Decision**: domain logic in `lib<name>`, the program in `<name>`. **Why**: the library
can be tested without a process, reused, and published on its own; the boundary keeps
CLI and config concerns out of the logic (ARCHITECTURE.md §14). **Alternatives**: a single
binary crate; fine for a small tool, but splitting later is harder than starting split.

### Quality gates in one script

(When they run changed: see "Quick gate per commit, all gates before a push" below.)

**Decision**: `scripts/gates.sh` runs locally the commands the lint, typos, deny, test and
doc workflows run in CI. **Why**: one command before committing instead of nine, with a
PASS/FAIL summary. When a workflow's command changes, change the script too.
**Alternatives**: `just` or `cargo xtask` (one more tool, or a crate to build first).

### Python for measurements

**Decision**: `scripts/measure.py` (Python 3 standard library). **Why**: peak memory needs
`wait4`, which a shell can't reach portably and `/usr/bin/time` isn't always installed.
**Alternatives**: `hyperfine` (no memory numbers; not always installed).

### Layered crates in `crates/`

**Decision**: every crate lives in `crates/`, in layers with dependencies pointing down
only: `<name>-core` (domain, no IO), `<name>-app` (use cases and ports), the frontends
(`<name>`, the command line; `<name>-tui`), and a design system per UI toolkit
(`<name>-tui-ui`). `scripts/init.sh --ui none` drops the UI crates. **Why**: a frontend
that holds loading, saving or a session's logic has to be copied for the next frontend or
tool; a design system that can see the domain grows domain logic. Separate crates make the
compiler enforce both. **Alternatives**: a library and a binary (the earlier default: no
place for use cases shared by two frontends, and UI code mixed into the binary), one
library with features (a frontend's code still reaches everything). **Cost**: more
manifests; a tiny tool may merge the core and the use cases until it needs them apart.

### The crate rules are one table, checked by a gate

**Decision**: `crates/README.md` holds the graph, a table of what each crate may depend on
(workspace crates, those its tests add, and the restricted libraries: those that decide a
terminal, a toolkit, a command line or a file format) and who owns what.
`scripts/check_crates.py` (the `crates` gate, and a CI job) fails on any manifest that
breaks it and on a diagram that disagrees with the table. **Why**: prose rules drift;
a table that a gate reads can't. **Alternatives**: rules only in prose (checked by people
and audits), a Rust test (needs a host crate outside the graph). **Cost**: a table edit
for each new crate, edge or restricted library; Python 3 for the gates.

### UI: design system, screens as state + view model + view

**Decision**: a UI is a design system crate (`tokens/`, `atoms/`, `molecules/`, each built
from the levels below it; plain values only, no domain) and a frontend crate whose screens
are three parts: `mod.rs` (state and what keys do), `view_model/` (a pure function from the
state to a plain struct) and `view/` (a pure function from that struct to the frame), with
domain-aware widgets as `Props`, a pure `props(...)` and `render`. The loop takes its clock
and key source as ports. **Why**: what a screen says is tested without a terminal, how
it's laid out from a view model built by hand, and the loop without waiting; the look is
set in one place; a second frontend reuses the same reading of the use cases.
**Alternatives**: draw functions that read state directly (every test goes through the
terminal), one `ui/` module with a file per element (look and domain mixed), a fourth
"organisms" level (anything that big knows the domain, so it's a frontend widget).

### A GUI's display protocol in a platform crate

**Decision**: a GUI drawn on a display protocol (Wayland, X11) keeps the protocol in a
library crate of its own (`<name>-wayland`): the connection, surfaces, buffers, outputs and
input as plain events. The headless library never sees it, and neither does the frontend's
screen code, which reaches it through ports; the design system draws on a canvas it is
given. **Why**: the protocol plumbing and the look change for different reasons and are
tested differently (a compositor versus an in-memory canvas); in the headless library it
would make the domain need a display, and in the frontend it would mix with screens.
**Alternatives**: the protocol in the headless library (not headless any more), or in the
frontend binary (protocol, look and screens in one crate, testable only with a
compositor).

### Fakes at ports, no mock library

**Decision**: what tests can't use for real (time, input, a terminal, a network) sits
behind a port, and tests give it a hand-written fake (`ManualClock`, scripted keys,
`TestBackend`). **Why**: expectations on calls pin how code works inside, so refactors
break mock-based tests while behaviour is unchanged; fakes are asserted on results and
state. **Alternatives**: `mockall` (the above).

### Questions go through the QA selector, up front

**Decision**: agents ask every open question before a job starts, in the question
selector: one decision per question, options with the recommended one first, each
explaining its pros and cons, a preview where designs are compared (AGENTS.md rule 9).
A point enters the docs only once agreed there (rule 12). **Why**: the user decides
everything that matters once, with the trade-offs in front of them, instead of finding a
guess built into the code. **Alternatives**: questions in prose (easy to miss, no
trade-offs), deciding and reporting afterwards (rework when the guess was wrong).

### `ratatui` for terminal UIs

**Decision**: `ratatui` (with its `crossterm` backend, re-exported as
`ratatui::crossterm`), only in the TUI design system and frontend. **Why**: the maintained
standard for Rust TUIs, with a `TestBackend` for layout tests. **Alternatives**: `cursive`
(retained-mode, harder to test as pure functions), raw `crossterm` (every widget by hand).
**Cost**: about 40 crates in the build of the TUI crates; none in the headless ones.

### `thiserror` and `tempfile`

**Decision**: `thiserror` for error enums (ARCHITECTURE.md §6); `tempfile` for tests'
directories (§7.3). **Why**: the standard ways to write both, small and maintained.
**Alternatives**: hand-written `Display` and `Error` impls (boilerplate), fixed paths
under `/tmp` (shared between tests, not cleaned).

### Dependabot: one grouped pull request

**Decision**: dependabot groups every Cargo update, majors included, into one weekly pull
request, and every GitHub Actions update into another. **Why**: one pull request a week to
review and merge, and the lockfile moves as a whole instead of in conflicting single-crate
pull requests. **Alternatives**: majors in pull requests of their own (a breaking major
never holds back the rest, at the cost of more pull requests). **Cost**: a major that
breaks the build holds the whole group until it's fixed in that pull request.

### Issue forms and pull request template

**Decision**: YAML issue forms in `.github/ISSUE_TEMPLATE/` (bug report and feature
request, with GitHub's default `bug` and `enhancement` labels and `blank_issues_enabled: true`
in `config.yml`), plus a concise `.github/PULL_REQUEST_TEMPLATE.md` covering summary,
verification and a short checklist tied to `scripts/gates.sh`, tests, and docs/CHANGELOG.
**Why**: structured forms prompt for reproduction steps, version, and context without
reporters breaking Markdown headings, while keeping blank issues open avoids friction for
chores or questions; the PR template reinforces the repository's own gates without
boilerplate. **Alternatives**: Markdown issue templates (no required fields or structure),
disabling blank issues (friction when GitHub Discussions isn't enabled), a checklist-free
or heavyweight PR template. **Cost**: YAML forms only render as interactive forms on
GitHub's web UI (CLI falls back to plain text), and default labels are ignored if deleted.

### Quick gate per commit, all gates before a push

**Decision**: every commit passes `scripts/gates.sh quick` (formatting, clippy and tests at
the default level); the full `scripts/gates.sh` runs once, before a push and before an
agent reports a job done (AGENTS.md rule 1, ARCHITECTURE.md §11). **Why**: the full run
builds clippy and the tests three times, too slow for small commits; the quick gate still
keeps each commit building and passing its tests, so commits can be cherry-picked and
bisected. **Alternatives**: the full gates on every commit (slow, and it pushes towards
bigger commits); only `cargo check` and fmt per commit (a commit with a failing test can
land). **Cost**: a failure at another feature level, in the docs or in `cargo deny` shows
up at the end of a job instead of at the commit that caused it.

### `cargo update` at the start of every job

**Decision**: every job starts with `cargo update`; a changed `Cargo.lock` passes the quick
gate and is committed on its own, `chore: bump deps`, before any other change (AGENTS.md
rule 7, WORKFLOW.md phase 0). **Why**: the work is built and tested against current
dependencies, and the bump can be cherry-picked or reverted apart from the work.
**Alternatives**: updating once before a push (the work was tested against stale
dependencies; a break shows up late); folding the lock into the first change (unrelated
churn in that commit). **Cost**: one more commit in most jobs.

### Manual upgrades weighed, never silent

**Decision**: after `cargo update`, agents check what it could not apply (new majors) and
new APIs of updated crates; each that would improve the project goes to the user in the QA
selector with its pros, cons and price, and is done only if picked (AGENTS.md rule 7,
WORKFLOW.md phase 0). **Why**: a major upgrade can remove code or speed things up, but it
can also break an interface or raise the MSRV; the user decides with the trade-off in
front of them. **Alternatives**: waiting for dependabot's weekly pull request (no
assessment of what the upgrade buys); upgrading majors without asking (surprise breakage).
**Cost**: one more question in jobs where an upgrade is worth it.

### Smallest commits, one changelog commit per job

**Decision**: each commit is the smallest change that stands on its own (builds, passes the
quick gate, carries its tests and the docs it makes true); CHANGELOG lines are written
together in one `docs: update changelog` commit before a push (AGENTS.md rule 2,
WORKFLOW.md § Commits). **Why**: small commits can be cherry-picked onto other branches and
reverted alone; a CHANGELOG line in each commit makes nearly every cherry-pick conflict on
`CHANGELOG.md`. **Alternatives**: the changelog line in each commit (complete commits, but
conflicting cherry-picks); tests, code and docs in separate commits (a fix could be picked
without its regression test, and a test-only commit fails on its own). **Cost**: a
cherry-picked change needs its changelog line picked or written by hand.

### The user picks the branch

**Decision**: agents always ask, in the QA selector, which branch a change goes into (a new
branch, the current one, or another), even when nothing else is open (AGENTS.md rule 9).
**Why**: where a change lands (a pull request, a release branch, straight onto the default
branch) is the user's decision, and a wrong guess means moving commits around.
**Alternatives**: always a new `feat/`/`fix/` branch (wrong when the user works on one
branch, or wants the change on an existing one). **Cost**: one question in every job.

### Skills in `.agents/skills`, linked for Claude Code

**Decision**: the skills live in `.agents/skills/`, which Codex and Antigravity read; the
symbolic link `.claude/skills` points there for Claude Code, which reads only
`.claude/skills/`. **Why**: one copy of each skill for every agent; the vendor-neutral path
is read by two of the three without help. **Alternatives**: a copy per agent (they drift
apart); `.claude/skills` as the real directory and `.agents/skills` as the link (the same,
with the link on the side of the agents that read the shared path). **Cost**: a Windows
clone without symbolic links enabled (`core.symlinks`) gets a text file instead of the
link, and Claude Code finds no skills there.

### One `AGENTS.md` for every coding agent

**Decision**: `AGENTS.md` holds the instructions for every agent, with a table of what
each one reads, where its skills are and which tool is its QA selector (Claude Code
`AskUserQuestion`, Codex `request_user_input`, Antigravity `ask_question`), and how to
ask without one. `CLAUDE.md` only imports it (`@AGENTS.md`), because Claude Code reads
`AGENTS.md` itself only when there is no `CLAUDE.md`. **Why**: Codex, Antigravity and most
other agents read `AGENTS.md`; one file means no two agents follow different rules
(AGENTS.md rule 12). Procedures stay in `docs/agents/` and the skills, so `AGENTS.md`
stays short, well under Codex's 32 KiB and Antigravity's 24 KB per-file limits.
**Alternatives**: a file per agent (`CLAUDE.md`, `GEMINI.md`, ...) with copied rules
(they drift apart); a symbolic link `CLAUDE.md` → `AGENTS.md` (no place for lines only
Claude Code needs, and Claude Code's editing tools refuse to write through it).

---

## 2026-12-24 License: GPL-3.0-only

**Decision**: Workspace licensed under `GPL-3.0-only`, with `GPL-3.0-or-later` and
`LGPL-2.1-or-later WITH GCC-exception-2.0` allowed in `deny.toml` for `zbus-polkit-agent`
and its transitive `systemd` / `libsystemd-sys` crates. **Why**: User selected `GPL-3.0-only` to match sibling
repos (`abar`, `notred`, `rrmj`) and stay directly compatible with `zbus-polkit-agent`
(`GPL-3.0`) across the workspace without split per-binary licensing. **Alternatives**:
`GPL-3.0-or-later` or split `MPL-2.0` + `GPL-3.0-only` like `psst`.

## 2026-12-24 Five-crate Wayland GUI layout with three binaries

**Decision**: Five crates (`askr-core`, `askr-gui-ui`, `askr-wayland`, `askr-app`, `askr`)
where `askr` produces three separate binaries (`askr-keyring`, `askr-polkit`, `askr-demo`)
behind Cargo features `keyring` and `polkit` (`default = ["keyring", "polkit"]`).
**Why**: User chose separate binaries like `psst` (`askr-keyring`, `askr-polkit`,
`askr-demo`) while keeping shared CLI/config/settings/logger/dialog-runner code deduplicated
inside the single frontend crate and keeping core, design system, platform, and D-Bus
services strictly separated. **Alternatives**: Three separate frontend crates (duplicates
config, settings, and dialog loop wiring); one binary with subcommands (user preferred
separate binaries).

## 2026-12-24 Pure-Rust CPU rendering with `vello_cpu` and `parley`

**Decision**: Use `vello_cpu` 0.5 and `parley` 0.14 in `askr-gui-ui`, with pure `kurbo`
vector icons (lock, eye, eye-off, checkmark, user). **Why**: Zero GPU/Vulkan/OpenGL
context initialization cost, instant dialog startup, near-zero idle memory when no prompt
is active, crisp HiDPI text shaping via fontconfig/parley, and deterministic in-memory
pixel-canvas unit testing without a compositor. **Alternatives**: GPUI (used by `psst`;
heavy GPU setup requiring warm subprocesses), iced (used by `polkit-waycrate`; pulls in
heavy rendering stack and older `zbus 5` transitively).

## 2026-12-24 Wayland layer-shell via `smithay-client-toolkit` 0.21

**Decision**: Use `smithay-client-toolkit` 0.21 (`xkbcommon` feature) with
`wayland-client` 0.31, `wayland-protocols` 0.32, and `wayland-protocols-wlr` 0.3 in
`askr-wayland`. **Why**: Standard, maintained Rust Wayland client toolkit supporting
`wlr-layer-shell` (`Layer::Overlay`, `KeyboardInteractivity::Exclusive`), `SlotPool` SHM
double-buffering, XKB keymap/UTF-8 keyboard handling, pointer + cursor-shape, fractional
scaling + viewporter, and clipboard paste (`wl_data_device`). **Alternatives**: raw
`wayland-client` (more boilerplate for XKB and data devices).

## 2026-12-24 D-Bus keyring prompter (`zbus` 6) and polkit agent (`zbus-polkit-agent` 0.6)

**Decision**: Implement `org.gnome.keyring.SystemPrompter` directly on `zbus` 6 (pure-Rust
`[sx-aes-1]` DH-1536 + HKDF-SHA256 + AES-128-CBC in `askr-core` via `crypto-bigint` 0.7,
`hkdf` 0.13, `sha2` 0.11, `aes` 0.9, `cbc` 0.2, `base64` 0.23, `rand` 0.10, `zeroize` 1)
and polkit authentication agent via `zbus-polkit-agent` 0.6 (which targets `zbus` 6).
**Why**: Eliminates `zbus` 5/6 duplication, supports both `oo7-daemon` and
`gnome-keyring-daemon` (handling both single- and double-wrapped GCR variants and
authorizing both callers by default), and reuses `zbus-polkit-agent`'s `polkit-agent-helper-1`
PAM session driver. **Alternatives**: C `libpolkit-agent-1` bindings (unsafe FFI, C deps),
hand-rolling `polkit-agent-helper-1` spawning (duplicates `zbus-polkit-agent`).
**Cost**: `zbus-polkit-agent` links `libsystemd` (`libsystemd-dev` on Ubuntu CI).

## 2026-12-24 TOML configuration and theme files

**Decision**: Configure `askr` via `~/.config/askr/config.toml` and optional
`~/.config/askr/theme.toml` using `toml` 1 + `serde` 1 with `#[serde(deny_unknown_fields)]`,
plus `dirs` 7 for XDG discovery. **Why**: Matches `rust-template` ARCHITECTURE.md §3.3 and
sibling tools (`abar`, `tofi-rs`, `notred`), catches typos loudly, and keeps a single
config format. **Alternatives**: KDL theme file like `psst` (adds a second parser crate).

## 2026-12-24 Safe process hardening via `rustix`

**Decision**: Call `rustix::process::set_dumpable(false)` and `setrlimit(Core, 0)` at
startup in `askr-app::hardening`, keeping `#![forbid(unsafe_code)]` workspace-wide.
**Why**: Prevents core dumps and `ptrace` attachment from exposing passwords in memory
without introducing raw `libc` `unsafe` blocks. **Alternatives**: `libc::prctl` +
`libc::setrlimit` (requires `unsafe`).

## 2026-12-25 `askr-pinentry`: a binary of its own, on by default

**Decision**: GnuPG support is a fourth binary, `askr-pinentry`, behind the `pinentry` Cargo
feature, which is in the default set. **Why**: user's choice; it matches the other binaries,
and `gpg-agent` needs a program it can start by path. **Alternatives**: an opt-in feature
(packages and `cargo install` would miss it); a mode of a running daemon (`gpg-agent` starts
its pinentry itself and talks to it over a pipe). **Cost**: one more binary in default
builds; no new dependency.

## 2026-12-25 Pinentry only on Wayland, and no password cache

**Decision**: without a Wayland display `askr-pinentry` answers `GPG_ERR_NO_PIN_ENTRY`; it
never starts another pinentry. It has no "save in password manager" checkbox and answers
`OPTION allow-external-password-cache` with "unknown option". **Why**: user's choices; the
smallest program that handles passphrases, and nothing written to disk. **Alternatives**:
falling back to `pinentry-curses` (keeps GnuPG working over SSH and on a TTY); storing
passphrases in the Secret Service like `pinentry-gnome3` and `pinentry-qt` (a D-Bus
dependency, and a key only as safe as the unlocked keyring). **Cost**: outside a Wayland
session `pinentry-program` has to name another pinentry.

## 2026-12-25 The Assuan protocol written by hand

**Decision**: the wire format is a module of `askr-core` (`assuan/`) and the server a use
case of `askr-app` (`pinentry/`) on any `BufRead` and `Write`, with the dialog behind the
`PinentryUi` port. **Why**: a pinentry needs a small part of Assuan (one client, no
inquiries), which is simple to test on byte strings; replies with a passphrase are built in
one zeroized buffer that never reallocates, and written unbuffered. **Alternatives**:
bindings to `libassuan` (a C library), or a crate for it (a dependency for about 150 lines,
without control over the buffers).

## 2026-12-25 What the pinentry leaves out, and how `gpg-agent` copes

**Decision**: passphrase generation (`SETGENPIN`), constraint checks while typing
(`OPTION constraints-*`) and grouped display (`OPTION formatted-passphrase*`) are refused
with "unknown command" or "unknown option"; options for terminals and X11 are accepted and
ignored. The quality bar shows `askr`'s own strength estimate instead of asking the agent.
**Why**: those two errors are the ones `gpg-agent` takes to mean "not supported", and it
still checks its constraints on the submitted passphrase, while refusing `ttyname` or
`lc-ctype` makes it give up; asking the agent about quality would send every partial
passphrase over the pipe. **Alternatives**: accepting everything silently (the agent would
believe its constraints are enforced in the dialog). **Cost**: a strength the bar calls
strong can still be refused by the agent, which then asks again and says why.

## 2026-12-25 A prompt can be rejected, not only cancelled

**Decision**: a confirmation may have a third button (`PromptSpec::reject_label`,
`PromptOutcome::Rejected`), and a message has one button (`PromptMode::Message`). **Why**:
`gpg-agent` records "no" and "cancel" differently: when asked to trust a root certificate,
"no" marks it as untrusted for good, "cancel" leaves it undecided. **Alternatives**: "no" on
the cancel button and Esc for cancel (nothing on screen would tell them apart).
