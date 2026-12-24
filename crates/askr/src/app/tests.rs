use super::*;

#[test]
fn writes_name_to_output() {
    let mut out = Vec::new();
    run(Some("askr"), &mut out).unwrap();
    assert_eq!(out, b"askr\n");
}
