use ratatui::Terminal;
use ratatui::backend::TestBackend;
use skel_tui_ui::atoms::hint::Hint;
use skel_tui_ui::atoms::meter::Meter;

use super::*;
use crate::widgets::counter_panel::Props;

/// A view model built by hand: the view is tested without any state.
fn vm() -> HomeVm {
    HomeVm {
        title: "Home".into(),
        greeting: "Hello, test!".into(),
        counter: Props {
            title: "Counter".into(),
            meter: Meter {
                label: "Count".into(),
                value: 4,
                max: 8,
                at_limit: false,
            },
        },
        open_for: "Open for 3 s".into(),
        hints: vec![Hint::new("q", "quit")],
    }
}

fn screen(vm: &HomeVm, width: u16, height: u16) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|f| draw(vm, f)).unwrap();
    let buf = terminal.backend().buffer();
    (0..height)
        .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

#[test]
fn lays_out_every_part() {
    let rows = screen(&vm(), 30, 9);
    assert_eq!(rows[0], "┌ Home ──────────────────────┐");
    assert_eq!(rows[1], "│Hello, test!                │");
    assert_eq!(rows[3], "││Count ████████░░░░░░░░ 4/8││");
    assert_eq!(rows[5], "│Open for 3 s                │");
    assert_eq!(rows[7], "│q quit                      │");
}

#[test]
fn a_tiny_terminal_does_not_panic() {
    for (w, h) in [(1, 1), (5, 3), (0, 0)] {
        screen(&vm(), w, h);
    }
}
