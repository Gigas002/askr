use super::*;

fn line(hints: &[Hint], width: u16) -> String {
    let area = Rect::new(0, 0, width, 1);
    let mut buf = Buffer::empty(area);
    Hints::new(hints).render(area, &mut buf);
    buf.content().iter().map(|c| c.symbol()).collect()
}

fn two() -> Vec<Hint> {
    vec![Hint::new("↑", "more"), Hint::new("q", "quit")]
}

#[test]
fn shows_hints_in_a_row() {
    assert_eq!(line(&two(), 16), "↑ more  q quit  ");
}

#[test]
fn drops_hints_that_do_not_fit_whole() {
    assert_eq!(line(&two(), 10), "↑ more    ");
}

#[test]
fn no_room_shows_nothing() {
    assert_eq!(line(&two(), 3), "   ");
}
