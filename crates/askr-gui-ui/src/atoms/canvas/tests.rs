use vello_cpu::kurbo::Rect;

use super::*;

#[test]
fn rejects_zero_or_oversized_dimensions() {
    assert!(new_context(0, 100, 1.0).is_err());
    assert!(new_context(100, 0, 1.0).is_err());
    assert!(new_context(100, 100, 0.0).is_err());
    assert!(new_context(70_000, 100, 1.0).is_err());
}

#[test]
fn renders_red_rectangle_as_bgra_pixels() {
    let mut ctx = new_context(4, 4, 1.0).unwrap();
    let mut res = Resources::new();
    ctx.set_paint(paint_color([0xee, 0x22, 0x11, 0xff]));
    ctx.fill_rect(&Rect::new(0.0, 0.0, 4.0, 4.0));
    let frame = finish(&mut ctx, &mut res);
    assert_eq!(frame.width, 4);
    assert_eq!(frame.height, 4);
    assert_eq!(frame.stride, 16);
    assert_eq!(&frame.data[0..4], &[0x11, 0x22, 0xee, 0xff]);
}
