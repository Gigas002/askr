# skel-app

skel's use cases: everything a frontend does with the domain apart from drawing it and
reading input (loading, a session in use, saving), shared by the CLI, the TUI and any later
frontend, so none of them copies that logic. It owns the IO the domain needs, on paths and
values it is given (never `Cli`, never a config file), and the **ports** frontends inject:
what a test can't use for real sits behind a small trait with a real implementation and a
hand-written fake (docs/ARCHITECTURE.md §7.7).

May depend on: `skel-core` ([crates/README.md](../README.md)).

- [`clock`](src/clock/mod.rs): the `Clock` port, `SystemClock` and `ManualClock` (the fake
  tests drive).
- [`session`](src/session/mod.rs): a `Session` in use: the greeting, the counter, how long
  it has been open by the clock it is given.

```rust
use skel_app::{Clock, Session, SystemClock};

let clock = SystemClock::start();
let mut session = Session::new("world", 10, clock.now());
session.increment();
println!("{} ({:?})", session.greeting(), session.elapsed(clock.now()));
```

Features: `extra` (forwards `skel-core/extra`; adds `Session::extra_greeting`).
