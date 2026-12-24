use vello_cpu::Resources;

use crate::atoms::canvas::{finish, new_context};

use super::*;

#[test]
fn vector_icons_render_non_empty_pixels() {
    let mut ctx = new_context(64, 32, 1.0).unwrap();
    let mut res = Resources::new();
    draw_lock_icon(
        &mut ctx,
        Rect::new(2.0, 2.0, 26.0, 26.0),
        [255, 255, 255, 255],
    );
    draw_eye_icon(
        &mut ctx,
        Rect::new(28.0, 2.0, 52.0, 26.0),
        true,
        [255, 255, 255, 255],
    );
    draw_checkmark(
        &mut ctx,
        Rect::new(50.0, 8.0, 62.0, 20.0),
        [255, 255, 255, 255],
    );
    let frame = finish(&mut ctx, &mut res);
    assert!(frame.data.iter().any(|&b| b != 0));
}
