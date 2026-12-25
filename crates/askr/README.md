# askr

Frontend crate producing the four binaries:

- `askr-keyring` (`keyring` feature): `org.gnome.keyring.SystemPrompter` daemon.
- `askr-polkit` (`polkit` feature): PolicyKit1 authentication agent daemon.
- `askr-pinentry` (`pinentry` feature): passphrase dialog started by `gpg-agent`.
- `askr-demo` (always built): interactive Wayland prompt and theme preview tool.

Shared internal modules: `cli/`, `config/`, `settings/`, `logger/`, `error/`, and `runner/`.
See [crates/README.md](../README.md).
