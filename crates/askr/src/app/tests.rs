use super::*;

fn output(name: Option<&str>) -> String {
    let mut out = Vec::new();
    run(name, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn greets_the_world_by_default() {
    assert!(output(None).starts_with("Hello, world!\n"));
}

#[test]
fn greets_the_name_given() {
    assert!(output(Some("Ada")).starts_with("Hello, Ada!\n"));
}

#[test]
fn prints_the_extra_greeting_only_with_the_feature() {
    let out = output(Some("Ada"));
    assert_eq!(out.contains("Hello again, Ada!"), cfg!(feature = "extra"));
}

/// A writer whose reader has gone away.
struct Closed(io::ErrorKind);

impl Write for Closed {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(self.0.into())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_closed_output_is_not_an_error() {
    assert!(run(None, &mut Closed(io::ErrorKind::BrokenPipe)).is_ok());
}

#[test]
fn other_write_errors_are_reported() {
    let e = run(None, &mut Closed(io::ErrorKind::PermissionDenied)).unwrap_err();
    assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
}
