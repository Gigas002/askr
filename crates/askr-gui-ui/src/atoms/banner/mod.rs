//! Warning/error and informational status banners.

use parley::FontWeight;
use vello_cpu::kurbo::Rect;

use crate::atoms::canvas::DrawCtx;
use crate::atoms::shape::fill_rounded_rect;
use crate::atoms::text::TextEngine;
use crate::tokens::ThemeTokens;

#[cfg(test)]
mod tests;

const PAD_X: f64 = 12.0;
const PAD_Y: f64 = 8.0;
const RADIUS: f64 = 6.0;

/// Semantic tone of a banner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerKind {
    /// Warning or authentication error.
    Error,
    /// Informational status (e.g. hardware key touch prompt).
    Info,
}

/// Compute the height of a banner containing `text` wrapped to `width`.
pub fn measure_banner(
    engine: &mut TextEngine,
    tokens: &ThemeTokens,
    text: &str,
    width: f64,
) -> f64 {
    let inner_w = (width - PAD_X * 2.0).max(40.0) as f32;
    let layout = engine.layout(
        text,
        &tokens.font_family,
        tokens.body_size,
        FontWeight::NORMAL,
        tokens.error_text,
        Some(inner_w),
    );
    f64::from(layout.height()) + PAD_Y * 2.0
}

/// Draw a banner at `(x, y)` with width `width`, returning its height.
pub fn draw_banner(
    dc: &mut DrawCtx<'_>,
    kind: BannerKind,
    text: &str,
    x: f64,
    y: f64,
    width: f64,
) -> f64 {
    let (bg, fg) = match kind {
        BannerKind::Error => (dc.tokens.error_background, dc.tokens.error_text),
        BannerKind::Info => (dc.tokens.info_background, dc.tokens.info_text),
    };
    let inner_w = (width - PAD_X * 2.0).max(40.0) as f32;
    let layout = dc.engine.layout(
        text,
        &dc.tokens.font_family,
        dc.tokens.body_size,
        FontWeight::NORMAL,
        fg,
        Some(inner_w),
    );
    let height = f64::from(layout.height()) + PAD_Y * 2.0;
    fill_rounded_rect(dc.ctx, Rect::new(x, y, x + width, y + height), RADIUS, bg);
    dc.engine
        .draw_layout(dc.ctx, &layout, x + PAD_X, y + PAD_Y, dc.scale);
    height
}
