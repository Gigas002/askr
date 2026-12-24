# askr-wayland

`askr`'s Wayland platform crate: `wlr-layer-shell` overlay surface (`Layer::Overlay`,
exclusive keyboard interactivity), double-buffered SHM ARGB8888 pools, HiDPI scaling,
XKB keyboard input, pointer events, and clipboard paste via `smithay-client-toolkit`.

Knows nothing about domain logic or visual rendering. See [crates/README.md](../README.md).
