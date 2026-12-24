# skel-core

skel's domain: its rules, types and state. No IO (no files, terminal, network, clock or
environment), no UI and no file formats, so every frontend and tool shares it and its tests
need nothing but values.

May depend on: no workspace crate ([crates/README.md](../README.md)).

The template's placeholder domain: [`counter`](src/counter/mod.rs), a count bounded by a
maximum, and [`greeting`](src/greeting/mod.rs). Replace them with the project's own.

Features: `extra` (an extra greeting; shows how a feature is forwarded up the crates).
