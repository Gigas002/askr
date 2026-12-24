use super::*;

#[test]
fn greets_by_name() {
    assert_eq!(greet("world"), "Hello, world!");
}

#[cfg(feature = "extra")]
#[test]
fn greets_again_with_extra() {
    assert_eq!(extra_greet("world"), "Hello again, world!");
}
