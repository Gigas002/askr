# askr-app

Use cases, D-Bus services, pinentry server, and ports for `askr`:

- [`clock`](src/clock/mod.rs): `Clock` port, `SystemClock`, and `ManualClock`.
- [`hardening`](src/hardening/mod.rs): safe `rustix` `forbid_dumps()` (`PR_SET_DUMPABLE = 0`, `RLIMIT_CORE = 0`).
- [`prompter`](src/prompter/mod.rs): `PromptUi`, `ConversationUi`, `CancelToken`, and `ConversationChannel` ports.
- [`keyring`](src/keyring/mod.rs) (`keyring` feature): `org.gnome.keyring.SystemPrompter` over `zbus` 6, compatible with both `oo7-daemon` and `gnome-keyring-daemon`.
- [`polkit`](src/polkit/mod.rs) (`polkit` feature): PolicyKit1 authentication agent over `zbus-polkit-agent` 0.6 with PAM retries, hardware-key touch waits, and multi-user identity switching.
- [`pinentry`](src/pinentry/mod.rs) (`pinentry` feature): pinentry server for `gpg-agent` over the Assuan protocol, asking through the `PinentryUi` port.

May depend on: `askr-core` ([crates/README.md](../README.md)).

Features: `default = ["keyring", "pinentry", "polkit"]`.
