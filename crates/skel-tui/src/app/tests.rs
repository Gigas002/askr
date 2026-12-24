use std::time::Duration;

use skel_app::ManualClock;

use super::*;

#[test]
fn starts_on_home_with_a_fresh_counter() {
    let clock = ManualClock::new();
    clock.advance(Duration::from_secs(7));
    let home = home(&clock);
    assert_eq!(home.session().counter().value(), 0);
    assert_eq!(home.session().counter().max(), MAX);
    assert_eq!(home.session().elapsed(clock.now()), Duration::ZERO);
}
