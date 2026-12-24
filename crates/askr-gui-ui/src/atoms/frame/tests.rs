use vello_cpu::Resources;

use crate::atoms::canvas::{finish, new_context};

use super::*;

#[test]
fn draw_box_frame_renders_translucent_and_opaque_borders() {
    let mut resources = Resources::default();

    // Translucent background + opaque border (default)
    let tokens = ThemeTokens::default();
    let mut ctx = new_context(200, 120, 1.0).unwrap();
    draw_box_frame(&mut ctx, Rect::new(10.0, 10.0, 190.0, 110.0), &tokens);
    let frame = finish(&mut ctx, &mut resources);
    assert!(frame.data.iter().any(|&b| b != 0));
    // Outside the box stays transparent.
    assert_eq!(&frame.data[0..4], &[0, 0, 0, 0]);

    // Fully opaque with outline
    let opaque = ThemeTokens {
        background: [0x16, 0x19, 0x25, 0xff],
        border_width: 2.0,
        outline_width: 1.0,
        outline_color: [0xed, 0x25, 0x4e, 0xff],
        ..ThemeTokens::default()
    };
    let mut ctx2 = new_context(200, 120, 1.0).unwrap();
    draw_box_frame(&mut ctx2, Rect::new(10.0, 10.0, 190.0, 110.0), &opaque);
    let frame2 = finish(&mut ctx2, &mut resources);
    assert!(frame2.data.iter().any(|&b| b != 0));

    // Borderless sharp rect
    let flat = ThemeTokens {
        border_width: 0.0,
        outline_width: 0.0,
        corner_radius: 0.0,
        ..ThemeTokens::default()
    };
    let mut ctx3 = new_context(200, 120, 1.0).unwrap();
    draw_box_frame(&mut ctx3, Rect::new(10.0, 10.0, 190.0, 110.0), &flat);
    let frame3 = finish(&mut ctx3, &mut resources);
    assert!(frame3.data.iter().any(|&b| b != 0));
}
