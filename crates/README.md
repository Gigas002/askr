# The crates

Every crate of the workspace, what it may depend on and what it owns. **This structure is a
rule**: a change to it needs a reason, the user's agreement, and lands here first.
`scripts/check_crates.py` (the `crates` gate) checks every manifest against the table and
the diagram below, so neither can drift from the code. The layers and why they exist are in
[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) §1 and §14.

## The graph

Arrows point from a crate to what it may depend on. Dependencies point down only.

```mermaid
flowchart TD
    subgraph frontends [Frontends: binaries]
        cli[askr: the command line]
    end
    askr_app[askr-app: use cases, ports]
    askr_core[askr-core: domain, no IO]

    cli --> askr_app
    askr_app --> askr_core
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `askr-core` | | | |
| `askr-app` | `askr-core` | | |
| `askr` | `askr-app` | | |
<!-- crates:end -->

- **Depends on**: the workspace crates a crate may use; **Tests also use**: the workspace
  crates and restricted libraries its tests may add (`[dev-dependencies]`: a live test
  driving a compositor or a bus). Anything else is an error.
- **Restricted dependencies** are the libraries that decide a terminal, a toolkit, a
  command line, a file format or a backend. Each may appear only in the crates that list
  it; every other library (`serde`, `thiserror`, `tracing` ...) is free to use by the rules
  of ARCHITECTURE.md §10. The restricted libraries:
  <!-- restricted:begin -->
  `clap`, `crossterm`, `dirs`, `ratatui`, `serde_json`, `toml`, `tracing-subscriber`
  <!-- restricted:end -->
  A project adds its own (a GUI toolkit, a database driver) to this list when it adopts
  them.
- A table lists what is **allowed**, not what is used: an edge can be added here before
  its first use.

## Who owns what

| Concern | Owner | Never in |
| ------- | ----- | -------- |
| Domain rules, types and state | `askr-core` | anything with IO or UI |
| Use cases (loading, a session, saving), IO on paths it is given, the ports (`Clock`) | `askr-app` | the core, the frontends (they call it) |
| The command line: parsing, config, settings, logging, output | `askr` | libraries |

**Headless first**: everything the project does runs without a UI (the core and the use
cases), so the command line, tests and any tool share it, and every frontend shows the same
behaviour.
