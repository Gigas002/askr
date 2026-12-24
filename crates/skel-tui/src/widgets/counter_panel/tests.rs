use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;

#[test]
fn shows_the_count_out_of_the_maximum() {
    let mut c = Counter::new(4);
    c.increment();
    let p = props(c);
    assert_eq!((p.meter.value, p.meter.max), (1, 4));
    assert!(!p.meter.at_limit);
}

#[test]
fn a_full_counter_is_at_its_limit_an_empty_range_is_not() {
    let mut c = Counter::new(1);
    c.increment();
    assert!(props(c).meter.at_limit);
    assert!(!props(Counter::new(0)).meter.at_limit);
}

#[test]
fn renders_a_titled_box_around_the_meter() {
    let mut terminal = Terminal::new(TestBackend::new(20, 3)).unwrap();
    let p = props(Counter::new(2));
    terminal.draw(|f| render(&p, f, f.area())).unwrap();
    let buf = terminal.backend().buffer();
    let row = |y| (0..20).map(|x| buf[(x, y)].symbol()).collect::<String>();
    assert_eq!(row(0), "┌ Counter ─────────┐");
    assert_eq!(row(1), "│Count ░░░░░░░░ 0/2│");
}
