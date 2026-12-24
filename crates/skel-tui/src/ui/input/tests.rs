use ratatui::crossterm::event::KeyEventState;

use super::*;

fn event(code: KeyCode, modifiers: KeyModifiers, kind: KeyEventKind) -> KeyEvent {
    KeyEvent {
        code,
        modifiers,
        kind,
        state: KeyEventState::NONE,
    }
}

fn press(code: KeyCode) -> KeyEvent {
    event(code, KeyModifiers::NONE, KeyEventKind::Press)
}

#[test]
fn presses_become_keys() {
    assert_eq!(key(press(KeyCode::Char('q'))), Some(Key::Char('q')));
    assert_eq!(key(press(KeyCode::Up)), Some(Key::Up));
    assert_eq!(key(press(KeyCode::Down)), Some(Key::Down));
    assert_eq!(key(press(KeyCode::Enter)), Some(Key::Enter));
    assert_eq!(key(press(KeyCode::Esc)), Some(Key::Esc));
}

#[test]
fn releases_and_repeats_are_ignored() {
    for kind in [KeyEventKind::Release, KeyEventKind::Repeat] {
        assert_eq!(key(event(KeyCode::Up, KeyModifiers::NONE, kind)), None);
    }
}

#[test]
fn ctrl_c_interrupts_and_other_ctrl_keys_are_ignored() {
    let ctrl = |c| event(KeyCode::Char(c), KeyModifiers::CONTROL, KeyEventKind::Press);
    assert_eq!(key(ctrl('c')), Some(Key::Interrupt));
    assert_eq!(key(ctrl('x')), None);
}

#[test]
fn keys_the_screens_do_not_read_are_ignored() {
    assert_eq!(key(press(KeyCode::F(1))), None);
}
