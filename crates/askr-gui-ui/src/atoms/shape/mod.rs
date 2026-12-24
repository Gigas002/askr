//! Geometric shapes, drop shadows, and pure-vector `kurbo` icons (lock, eye, eye-off, check).

use vello_cpu::RenderContext;
use vello_cpu::kurbo::{
    Arc, BezPath, Cap, Circle, Join, Point, Rect, RoundedRect, Shape, Stroke, Vec2,
};

use crate::atoms::canvas::paint_color;
use crate::tokens::Rgba;

#[cfg(test)]
mod tests;

/// Fill a rounded rectangle with `color`.
pub fn fill_rounded_rect(ctx: &mut RenderContext, rect: Rect, radius: f64, color: Rgba) {
    if color[3] == 0 {
        return;
    }
    ctx.set_paint(paint_color(color));
    let rrect = RoundedRect::from_rect(rect, radius);
    ctx.fill_path(&rrect.to_path(0.1));
}

/// Stroke a rounded rectangle border inside `rect`.
pub fn stroke_rounded_rect(
    ctx: &mut RenderContext,
    rect: Rect,
    radius: f64,
    width: f64,
    color: Rgba,
) {
    if width <= 0.0 || color[3] == 0 {
        return;
    }
    let inset = width * 0.5;
    let inner = rect.inset(-inset);
    if inner.width() <= 0.0 || inner.height() <= 0.0 {
        return;
    }
    ctx.set_paint(paint_color(color));
    ctx.set_stroke(
        Stroke::new(width)
            .with_caps(Cap::Round)
            .with_join(Join::Round),
    );
    let rrect = RoundedRect::from_rect(inner, (radius - inset).max(0.0));
    ctx.stroke_path(&rrect.to_path(0.1));
}

/// Draw a soft layered drop shadow behind `rect`.
pub fn draw_shadow(ctx: &mut RenderContext, rect: Rect, radius: f64, color: Rgba) {
    if color[3] == 0 {
        return;
    }
    let layers: [(f64, f64, f64); 5] = [
        (22.0, 14.0, 0.08),
        (16.0, 10.0, 0.12),
        (10.0, 6.0, 0.16),
        (5.0, 3.0, 0.20),
        (2.0, 1.0, 0.24),
    ];
    for (spread, offset_y, alpha_factor) in layers {
        let a = (f64::from(color[3]) * alpha_factor)
            .round()
            .clamp(0.0, 255.0) as u8;
        let expanded = Rect::new(
            rect.x0 - spread,
            rect.y0 - spread * 0.5 + offset_y,
            rect.x1 + spread,
            rect.y1 + spread + offset_y,
        );
        fill_rounded_rect(
            ctx,
            expanded,
            radius + spread * 0.6,
            [color[0], color[1], color[2], a],
        );
    }
}

/// Draw a vector padlock icon centered in `bounds`.
pub fn draw_lock_icon(ctx: &mut RenderContext, bounds: Rect, color: Rgba) {
    let cx = (bounds.x0 + bounds.x1) * 0.5;
    let cy = (bounds.y0 + bounds.y1) * 0.5;
    let s = bounds.width().min(bounds.height());
    let stroke_w = (s * 0.095).max(1.5);

    ctx.set_paint(paint_color(color));
    ctx.set_stroke(
        Stroke::new(stroke_w)
            .with_caps(Cap::Round)
            .with_join(Join::Round),
    );

    // Padlock body
    let body_w = s * 0.68;
    let body_h = s * 0.48;
    let body_y0 = cy - s * 0.02;
    let body = RoundedRect::from_rect(
        Rect::new(
            cx - body_w * 0.5,
            body_y0,
            cx + body_w * 0.5,
            body_y0 + body_h,
        ),
        s * 0.10,
    );
    ctx.stroke_path(&body.to_path(0.1));

    // Shackle U-arch
    let shackle_r = s * 0.19;
    let shackle_top_y = body_y0 - s * 0.16;
    let mut shackle = BezPath::new();
    shackle.move_to(Point::new(cx - shackle_r, body_y0));
    shackle.line_to(Point::new(cx - shackle_r, shackle_top_y));
    let arc = Arc::new(
        Point::new(cx, shackle_top_y),
        Vec2::new(shackle_r, shackle_r),
        std::f64::consts::PI,
        std::f64::consts::PI,
        0.0,
    );
    for el in arc.to_path(0.1) {
        if !matches!(el, vello_cpu::kurbo::PathEl::MoveTo(_)) {
            shackle.push(el);
        }
    }
    shackle.line_to(Point::new(cx + shackle_r, body_y0));
    ctx.stroke_path(&shackle);

    // Keyhole dot
    let dot = Circle::new(Point::new(cx, body_y0 + body_h * 0.5), s * 0.06);
    ctx.fill_path(&dot.to_path(0.1));
}

/// Draw a vector eye (or slashed eye when `revealed == true`) icon centered in `bounds`.
pub fn draw_eye_icon(ctx: &mut RenderContext, bounds: Rect, revealed: bool, color: Rgba) {
    let cx = (bounds.x0 + bounds.x1) * 0.5;
    let cy = (bounds.y0 + bounds.y1) * 0.5;
    let s = bounds.width().min(bounds.height());
    let rx = s * 0.44;
    let ry = s * 0.30;
    let stroke_w = (s * 0.085).max(1.4);

    ctx.set_paint(paint_color(color));
    ctx.set_stroke(
        Stroke::new(stroke_w)
            .with_caps(Cap::Round)
            .with_join(Join::Round),
    );

    let mut eye = BezPath::new();
    eye.move_to(Point::new(cx - rx, cy));
    eye.quad_to(Point::new(cx, cy - ry * 1.45), Point::new(cx + rx, cy));
    eye.quad_to(Point::new(cx, cy + ry * 1.45), Point::new(cx - rx, cy));
    eye.close_path();
    ctx.stroke_path(&eye);

    let pupil = Circle::new(Point::new(cx, cy), s * 0.13);
    ctx.stroke_path(&pupil.to_path(0.1));

    if revealed {
        let mut slash = BezPath::new();
        slash.move_to(Point::new(cx - rx * 0.85, cy + ry * 1.05));
        slash.line_to(Point::new(cx + rx * 0.85, cy - ry * 1.05));
        ctx.stroke_path(&slash);
    }
}

/// Draw a crisp checkmark inside `bounds`.
pub fn draw_checkmark(ctx: &mut RenderContext, bounds: Rect, color: Rgba) {
    let s = bounds.width().min(bounds.height());
    let mut path = BezPath::new();
    path.move_to(Point::new(bounds.x0 + s * 0.20, bounds.y0 + s * 0.54));
    path.line_to(Point::new(bounds.x0 + s * 0.42, bounds.y0 + s * 0.76));
    path.line_to(Point::new(bounds.x0 + s * 0.82, bounds.y0 + s * 0.28));
    ctx.set_paint(paint_color(color));
    ctx.set_stroke(
        Stroke::new((s * 0.14).max(1.5))
            .with_caps(Cap::Round)
            .with_join(Join::Round),
    );
    ctx.stroke_path(&path);
}
