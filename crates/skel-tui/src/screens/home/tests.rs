use skel_app::ManualClock;

use super::*;
use crate::testing::{Scripted, Step};
use crate::ui;

fn home() -> Home {
    Home::new(Session::new("world", 2, Duration::ZERO))
}

#[test]
fn arrows_and_vi_keys_move_the_counter() {
    let mut h = home();
    for k in [Key::Up, Key::Char('k'), Key::Char('+')] {
        h.key(k, Duration::ZERO);
    }
    assert_eq!(h.session().counter().value(), 2);
    for k in [Key::Down, Key::Char('j')] {
        h.key(k, Duration::ZERO);
    }
    assert_eq!(h.session().counter().value(), 0);
}

#[test]
fn r_resets() {
    let mut h = home();
    h.key(Key::Up, Duration::ZERO);
    assert_eq!(h.key(Key::Char('r'), Duration::ZERO), Flow::Continue);
    assert_eq!(h.session().counter().value(), 0);
}

#[test]
fn q_esc_and_ctrl_c_quit() {
    for k in [Key::Char('q'), Key::Esc, Key::Interrupt] {
        assert_eq!(home().key(k, Duration::ZERO), Flow::Quit);
    }
}

#[test]
fn other_keys_change_nothing() {
    let mut h = home();
    assert_eq!(h.key(Key::Char('x'), Duration::ZERO), Flow::Continue);
    assert_eq!(h, home());
}

#[test]
fn in_the_loop_it_follows_the_clock_and_the_keys() {
    let clock = ManualClock::new();
    let script = [
        Step::Wait,
        Step::Key(Key::Up),
        Step::Wait,
        Step::Key(Key::Char('q')),
    ];
    let mut events = Scripted::new(&clock, script);
    let mut h = home();
    ui::run(&mut h, &mut events, &clock, &mut |_| Ok(())).unwrap();
    assert_eq!(h.session().counter().value(), 1);
    assert_eq!(h.now(), ui::FRAME * 2);
}
