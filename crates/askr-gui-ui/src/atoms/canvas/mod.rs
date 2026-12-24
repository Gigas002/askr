//! CPU render canvas over `vello_cpu`, producing premultiplied BGRA frames for `wl_shm`.

use vello_cpu::color::{AlphaColor, Srgb};
use vello_cpu::kurbo::Affine;
use vello_cpu::{Pixmap, RenderContext, Resources};

use crate::atoms::text::TextEngine;
use crate::error::RenderError;
use crate::tokens::{Rgba, ThemeTokens};

#[cfg(test)]
mod tests;

/// Shared drawing context passed to atom draw functions.
pub struct DrawCtx<'a> {
    /// Active `vello_cpu` render context.
    pub ctx: &'a mut RenderContext,
    /// Shared `parley` text engine and glyph cache.
    pub engine: &'a mut TextEngine,
    /// Visual theme tokens.
    pub tokens: &'a ThemeTokens,
    /// Output scale factor used for pixel snapping.
    pub scale: f64,
}

/// Premultiplied ARGB8888 (BGRA byte order on little-endian) rasterized frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Physical buffer width in pixels.
    pub width: u32,
    /// Physical buffer height in pixels.
    pub height: u32,
    /// Row stride in bytes (`width * 4`).
    pub stride: u32,
    /// Pixel data in premultiplied BGRA byte order.
    pub data: Vec<u8>,
}

/// Convert a logical dimension to physical buffer pixels at `scale`.
#[must_use]
pub fn scaled_size(logical: u32, scale: f64) -> u32 {
    ((f64::from(logical) * scale).round() as u32).max(1)
}

/// Snap a logical coordinate to whole buffer pixels at `scale`.
#[must_use]
pub fn snap(value: f64, scale: f64) -> f64 {
    (value * scale).round() / scale
}

/// Convert straight-alpha RGBA `[r, g, b, a]` to a `vello_cpu` paint color.
#[must_use]
pub fn paint_color(rgba: Rgba) -> AlphaColor<Srgb> {
    AlphaColor::from_rgba8(rgba[0], rgba[1], rgba[2], rgba[3])
}

/// Create a `vello_cpu` [`RenderContext`] for `(width, height)` logical pixels at `scale`.
///
/// # Errors
///
/// Returns [`RenderError::InvalidSurfaceSize`] if width/height is zero, scale is non-positive,
/// or the physical pixel dimensions exceed `u16::MAX`.
pub fn new_context(width: u32, height: u32, scale: f64) -> Result<RenderContext, RenderError> {
    if width == 0 || height == 0 || !scale.is_finite() || scale <= 0.0 {
        return Err(RenderError::InvalidSurfaceSize {
            width,
            height,
            scale: format!("{scale:.2}"),
        });
    }
    let phys_w = scaled_size(width, scale);
    let phys_h = scaled_size(height, scale);
    let w = u16::try_from(phys_w).map_err(|_| RenderError::InvalidSurfaceSize {
        width,
        height,
        scale: format!("{scale:.2}"),
    })?;
    let h = u16::try_from(phys_h).map_err(|_| RenderError::InvalidSurfaceSize {
        width,
        height,
        scale: format!("{scale:.2}"),
    })?;
    let mut ctx = RenderContext::new(w, h);
    ctx.set_transform(Affine::scale(scale));
    Ok(ctx)
}

/// Rasterize `ctx` into a premultiplied BGRA [`Frame`].
#[must_use]
pub fn finish(ctx: &mut RenderContext, resources: &mut Resources) -> Frame {
    let width = u32::from(ctx.width());
    let height = u32::from(ctx.height());
    ctx.flush();
    let mut pixmap = Pixmap::new(ctx.width(), ctx.height());
    ctx.render(&mut pixmap, resources);

    let mut data = pixmap.take_rgba8(vello_cpu::peniko::ImageAlphaType::AlphaPremultiplied);
    for px in data.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    Frame {
        width,
        height,
        stride: width * 4,
        data,
    }
}
