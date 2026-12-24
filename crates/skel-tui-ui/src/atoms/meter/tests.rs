use ratatui::buffer::Buffer;

use super::*;

fn meter(value: u32, max: u32) -> Meter {
    Meter {
        label: "Count".into(),
        value,
        max,
        at_limit: false,
    }
}

fn line(m: &Meter, width: u16) -> String {
    let area = Rect::new(0, 0, width, 1);
    let mut buf = Buffer::empty(area);
    m.render(area, &mut buf);
    buf.content().iter().map(|c| c.symbol()).collect()
}

#[test]
fn fills_the_share_of_the_value() {
    assert_eq!(meter(5, 10).filled(10), 5);
    assert_eq!(meter(10, 10).filled(7), 7);
    assert_eq!(meter(9, 10).filled(4), 3);
}

#[test]
fn a_zero_maximum_or_a_value_past_it_never_overflows() {
    assert_eq!(meter(3, 0).filled(10), 0);
    assert_eq!(meter(u32::MAX, 1).filled(u16::MAX), u16::MAX);
}

#[test]
fn draws_label_bar_and_numbers() {
    assert_eq!(line(&meter(5, 10), 20), "Count ████░░░░░ 5/10");
}

#[test]
fn without_room_for_the_bar_shows_label_and_numbers() {
    assert_eq!(line(&meter(5, 10), 11), "Count 5/10 ");
}

#[test]
fn a_value_at_its_limit_is_styled_so() {
    let m = Meter {
        at_limit: true,
        ..meter(10, 10)
    };
    let area = Rect::new(0, 0, 20, 1);
    let mut buf = Buffer::empty(area);
    m.render(area, &mut buf);
    assert_eq!(buf[(19, 0)].fg, theme::limit().fg.unwrap());
}
