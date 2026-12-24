# askr

Wayland-native keyring prompter and polkit authentication agent rendered with vello_cpu and parley

## Install

```sh
cargo install --path crates/askr
```

## Usage

```sh
askr --help
```

## Development

```sh
scripts/gates.sh       # every check CI runs: fmt, typos, crate rules, deny, clippy and tests x3, docs
scripts/gates.sh quick # fmt, clippy and tests at the default level only
scripts/stress.sh 20   # every test binary 20 times in parallel
```

[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) describes the layout and the rules;
[`crates/README.md`](crates/README.md) the crates and what each may depend on.

## License

GPL-3.0-only, see [LICENSE](LICENSE).
