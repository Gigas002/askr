use std::time::Duration;

use skel_app::Session;

use super::*;
use crate::ui::Screen;
use crate::ui::input::Key;

fn home(max: u32) -> Home {
    Home::new(Session::new("world", max, Duration::from_secs(10)))
}

fn enabled(vm: &HomeVm) -> Vec<(&str, bool)> {
    vm.hints
        .iter()
        .map(|h| (h.key.as_str(), h.enabled))
        .collect()
}

#[test]
fn says_the_greeting_and_how_long_it_has_been_open() {
    let mut h = home(3);
    h.update(Duration::from_millis(12_900));
    let vm = build(&h);
    assert_eq!(vm.greeting, "Hello, world!");
    assert_eq!(vm.open_for, "Open for 2 s");
}

#[test]
fn at_zero_only_more_and_quit_are_usable() {
    let vm = build(&home(3));
    assert_eq!(
        enabled(&vm),
        [("↑", true), ("↓", false), ("r", false), ("q", true)]
    );
}

#[test]
fn at_the_maximum_more_is_greyed_out() {
    let mut h = home(1);
    h.key(Key::Up, Duration::ZERO);
    let vm = build(&h);
    assert_eq!(
        enabled(&vm),
        [("↑", false), ("↓", true), ("r", true), ("q", true)]
    );
    assert!(vm.counter.meter.at_limit);
}
