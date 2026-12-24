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
        cli[skel: the command line]
        %% ui:start
        skel_tui[skel-tui: the terminal UI]
        %% ui:end
    end
    %% ui:start
    subgraph ds [Design system: no domain logic]
        skel_tui_ui[skel-tui-ui]
    end
    %% ui:end
    skel_app[skel-app: use cases, ports]
    skel_core[skel-core: domain, no IO]

    cli --> skel_app
    %% ui:start
    skel_tui --> skel_app
    skel_tui --> skel_core
    skel_tui --> skel_tui_ui
    %% ui:end
    skel_app --> skel_core
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `skel-core` | | | |
| `skel-app` | `skel-core` | | |
| `skel` | `skel-app` | | |
<!-- ui:start -->
| `skel-tui-ui` | | | `ratatui` |
| `skel-tui` | `skel-app`, `skel-core`, `skel-tui-ui` | | `ratatui` |
<!-- ui:end -->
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
| Domain rules, types and state | `skel-core` | anything with IO or UI |
| Use cases (loading, a session, saving), IO on paths it is given, the ports (`Clock`) | `skel-app` | the core, the frontends (they call it) |
| The command line: parsing, config, settings, logging, output | `skel` | libraries |
<!-- ui:start -->
| The terminal's look and reusable widgets, no domain logic | `skel-tui-ui` | it never sees `skel-core` or `skel-app` |
| The terminal frontend: its screens, its widgets that know the domain, the loop, input | `skel-tui` | the core, the design system |
<!-- ui:end -->

**Headless first**: everything the project does runs without a UI (the core and the use
cases), so the command line, tests and any tool share it, and every frontend shows the same
behaviour.
