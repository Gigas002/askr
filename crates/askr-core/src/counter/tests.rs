use super::*;

#[test]
fn starts_at_zero() {
    let c = Counter::new(3);
    assert_eq!((c.value(), c.max()), (0, 3));
}

#[test]
fn counts_up_to_the_maximum_and_stops() {
    let mut c = Counter::new(2);
    assert!(c.increment());
    assert!(c.increment());
    assert!(!c.increment());
    assert_eq!(c.value(), 2);
}

#[test]
fn counts_down_to_zero_and_stops() {
    let mut c = Counter::new(2);
    c.increment();
    assert!(c.decrement());
    assert!(!c.decrement());
    assert_eq!(c.value(), 0);
}

#[test]
fn a_zero_maximum_never_moves() {
    let mut c = Counter::new(0);
    assert!(!c.increment());
    assert!(!c.decrement());
    assert_eq!(c.value(), 0);
}

#[test]
fn reset_goes_back_to_zero() {
    let mut c = Counter::new(5);
    c.increment();
    c.increment();
    c.reset();
    assert_eq!(c, Counter::new(5));
}
