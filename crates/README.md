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
        askr[askr: askr-keyring, askr-polkit, askr-pinentry, askr-demo]
    end
    subgraph ds [Design system: no domain logic]
        askr_gui_ui[askr-gui-ui: vello_cpu + parley]
    end
    subgraph platform [Platform: Wayland layer-shell]
        askr_wayland[askr-wayland: smithay-client-toolkit]
    end
    askr_app[askr-app: D-Bus services, PAM, pinentry, ports]
    askr_core[askr-core: domain, crypto, dialog state, no IO]

    askr --> askr_app
    askr --> askr_core
    askr --> askr_gui_ui
    askr --> askr_wayland
    askr_app --> askr_core
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `askr-core` | | | |
| `askr-gui-ui` | | | `parley`, `vello_cpu` |
| `askr-wayland` | | | `smithay-client-toolkit`, `wayland-client`, `wayland-protocols`, `wayland-protocols-wlr` |
| `askr-app` | `askr-core` | | `tokio`, `zbus`, `zbus-polkit-agent` |
| `askr` | `askr-app`, `askr-core`, `askr-gui-ui`, `askr-wayland` | | `clap`, `dirs`, `tokio`, `toml`, `tracing-subscriber` |
<!-- crates:end -->

- **Depends on**: the workspace crates a crate may use; **Tests also use**: the workspace
  crates and restricted libraries its tests may add (`[dev-dependencies]`). Anything else is
  an error.
- **Restricted dependencies** are the libraries that decide a toolkit, display protocol,
  D-Bus backend, async runtime, command line or file format. Each may appear only in the
  crates that list it; every other library (`serde`, `thiserror`, `tracing`, `zeroize` ...)
  is free to use by the rules of ARCHITECTURE.md §10. The restricted libraries:
  <!-- restricted:begin -->
  `clap`, `dirs`, `parley`, `smithay-client-toolkit`, `tokio`, `toml`, `tracing-subscriber`, `vello_cpu`, `wayland-client`, `wayland-protocols`, `wayland-protocols-wlr`, `zbus`, `zbus-polkit-agent`
  <!-- restricted:end -->
- A table lists what is **allowed**, not what is used: an edge can be added here before
  its first use.

## Who owns what

| Concern | Owner | Never in |
| ------- | ----- | -------- |
| Domain rules, types, `[sx-aes-1]` crypto, Assuan wire format, password strength, dialog state machine, theme data | `askr-core` | anything with IO, D-Bus, Wayland or UI rendering |
| Look and reusable prompt widgets rendered onto an in-memory pixel canvas | `askr-gui-ui` | never sees `askr-core`, `askr-app` or Wayland |
| Wayland layer-shell overlay, SHM buffers, HiDPI scaling, keyboard/pointer/clipboard events | `askr-wayland` | never sees `askr-core`, `askr-app` or rendering |
| Use cases, process hardening, clock, `org.gnome.keyring.SystemPrompter` service, polkit agent, pinentry server | `askr-app` | never parses CLI/config or draws pixels |
| Binaries (`askr-keyring`, `askr-polkit`, `askr-pinentry`, `askr-demo`), CLI, TOML config/theme, settings, logger, UI loop | `askr` | libraries |

**Headless first**: everything the project does runs without a Wayland compositor (core
state machine, crypto, D-Bus keyring service, polkit PAM conversation, pinentry server,
pixel-canvas rendering, and dialog loop over fake display ports).
