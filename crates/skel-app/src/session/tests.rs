use super::*;
use crate::{Clock, ManualClock};

#[test]
fn greets_the_name_it_was_given() {
    let s = Session::new("world", 3, Duration::ZERO);
    assert_eq!(s.greeting(), "Hello, world!");
}

#[cfg(feature = "extra")]
#[test]
fn greets_again_with_extra() {
    let s = Session::new("world", 3, Duration::ZERO);
    assert_eq!(s.extra_greeting(), "Hello again, world!");
}

#[test]
fn counts_within_the_range() {
    let mut s = Session::new("x", 1, Duration::ZERO);
    assert!(s.increment());
    assert!(!s.increment());
    assert_eq!(s.counter().value(), 1);
    assert!(s.decrement());
    s.increment();
    s.reset();
    assert_eq!(s.counter().value(), 0);
}

#[test]
fn elapsed_is_measured_by_the_clock_it_is_given() {
    let clock = ManualClock::new();
    clock.advance(Duration::from_secs(5));
    let s = Session::new("x", 1, clock.now());
    clock.advance(Duration::from_secs(3));
    assert_eq!(s.elapsed(clock.now()), Duration::from_secs(3));
    assert_eq!(s.elapsed(Duration::ZERO), Duration::ZERO);
}
