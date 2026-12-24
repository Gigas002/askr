//! Minimalist `tofi-rs`-style box frame: background fill, border, and optional outer outline
//! with optional rounded corners (no shadows, no icons).

use vello_cpu::RenderContext;
use vello_cpu::kurbo::{BezPath, Rect, RoundedRect, Shape as _};
use vello_cpu::peniko::Fill;

use crate::atoms::canvas::paint_color;
use crate::tokens::ThemeTokens;

#[cfg(test)]
mod tests;

fn inset_rounded_rect(rect: Rect, radius: f64, inset: f64) -> BezPath {
    let inner = rect.inset(-inset);
    let w = inner.width().max(0.0);
    let h = inner.height().max(0.0);
    let r = (radius - inset).max(0.0).min(w * 0.5).min(h * 0.5);
    RoundedRect::new(inner.x0, inner.y0, inner.x0 + w, inner.y0 + h, r).to_path(0.1)
}

fn ring_path(rect: Rect, radius: f64, outer_inset: f64, inner_inset: f64) -> BezPath {
    let mut path = inset_rounded_rect(rect, radius, outer_inset);
    path.extend(inset_rounded_rect(rect, radius, inner_inset));
    path
}

/// Paint the prompt box background, border, and optional outer outline inside `rect`.
///
/// Uses non-overlapping even-odd rings when any band is translucent so adjacent edges never
/// double-blend, and nested fills when fully opaque to avoid antialiasing hairline seams.
pub fn draw_box_frame(ctx: &mut RenderContext, rect: Rect, tokens: &ThemeTokens) {
    let r = tokens.corner_radius.max(0.0);
    let bw = tokens.border_width.max(0.0);
    let ow = tokens.outline_width.max(0.0);

    if ow == 0.0 && bw == 0.0 {
        if tokens.background[3] > 0 {
            ctx.set_fill_rule(Fill::NonZero);
            ctx.set_paint(paint_color(tokens.background));
            if r <= 0.0 {
                ctx.fill_rect(&rect);
            } else {
                ctx.fill_path(&inset_rounded_rect(rect, r, 0.0));
            }
        }
        return;
    }

    let all_opaque = (ow == 0.0 || tokens.outline_color[3] == 255)
        && (bw == 0.0 || tokens.border_color[3] == 255)
        && tokens.background[3] == 255;

    if all_opaque {
        ctx.set_fill_rule(Fill::NonZero);
        if ow > 0.0 {
            ctx.set_paint(paint_color(tokens.outline_color));
            ctx.fill_path(&inset_rounded_rect(rect, r, 0.0));
        }
        if bw > 0.0 {
            ctx.set_paint(paint_color(tokens.border_color));
            ctx.fill_path(&inset_rounded_rect(rect, r, ow));
        }
        ctx.set_paint(paint_color(tokens.background));
        ctx.fill_path(&inset_rounded_rect(rect, r, ow + bw));
    } else {
        ctx.set_fill_rule(Fill::EvenOdd);
        if ow > 0.0 && tokens.outline_color[3] > 0 {
            ctx.set_paint(paint_color(tokens.outline_color));
            ctx.fill_path(&ring_path(rect, r, 0.0, ow));
        }
        if bw > 0.0 && tokens.border_color[3] > 0 {
            ctx.set_paint(paint_color(tokens.border_color));
            ctx.fill_path(&ring_path(rect, r, ow, ow + bw));
        }
        ctx.set_fill_rule(Fill::NonZero);
        if tokens.background[3] > 0 {
            ctx.set_paint(paint_color(tokens.background));
            ctx.fill_path(&inset_rounded_rect(rect, r, ow + bw));
        }
    }
}
