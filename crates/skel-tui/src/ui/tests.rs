use skel_app::ManualClock;

use super::*;
use crate::testing::{Scripted, Step};

/// A screen that records what the loop did to it.
#[derive(Default)]
struct Probe {
    updates: Vec<Duration>,
    keys: Vec<(Key, Duration)>,
}

impl Screen for Probe {
    fn update(&mut self, now: Duration) {
        self.updates.push(now);
    }
    fn key(&mut self, key: Key, now: Duration) -> Flow {
        self.keys.push((key, now));
        if key == Key::Char('q') {
            Flow::Quit
        } else {
            Flow::Continue
        }
    }
}

#[test]
fn draws_every_round_and_stops_when_the_screen_quits() {
    let clock = ManualClock::new();
    let mut events = Scripted::new(&clock, [Step::Wait, Step::Key(Key::Char('q'))]);
    let mut probe = Probe::default();
    let mut draws = 0;
    run(&mut probe, &mut events, &clock, &mut |_| {
        draws += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(draws, 2);
    assert_eq!(probe.keys, [(Key::Char('q'), FRAME)]);
}

#[test]
fn a_key_is_handled_at_its_moment() {
    let clock = ManualClock::new();
    let script = [
        Step::Wait,
        Step::Wait,
        Step::Key(Key::Up),
        Step::Key(Key::Char('q')),
    ];
    let mut events = Scripted::new(&clock, script);
    let mut probe = Probe::default();
    run(&mut probe, &mut events, &clock, &mut |_| Ok(())).unwrap();
    assert_eq!(probe.keys[0], (Key::Up, FRAME * 2));
    assert_eq!(probe.updates.last(), Some(&(FRAME * 2)));
}

#[test]
fn a_drawing_error_stops_the_loop() {
    let clock = ManualClock::new();
    let mut events = Scripted::new(&clock, []);
    let e = run(&mut Probe::default(), &mut events, &clock, &mut |_| {
        Err(io::Error::other("gone"))
    })
    .unwrap_err();
    assert_eq!(e.to_string(), "gone");
}
