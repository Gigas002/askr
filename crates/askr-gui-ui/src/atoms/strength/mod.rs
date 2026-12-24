//! Password strength progress bar atom.

use vello_cpu::RenderContext;
use vello_cpu::kurbo::Rect;

use crate::atoms::shape::fill_rounded_rect;
use crate::tokens::ThemeTokens;

#[cfg(test)]
mod tests;

/// Height of the strength bar track in logical pixels.
pub const BAR_HEIGHT: f64 = 5.0;
const RADIUS: f64 = 2.5;

/// Visual level of the password strength meter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrengthLevel {
    /// Empty (track only).
    Empty,
    /// Weak password.
    Weak,
    /// Medium password.
    Medium,
    /// Strong password.
    Strong,
}

/// Draw the password strength bar at `(x, y)` across `width`.
pub fn draw_strength_bar(
    ctx: &mut RenderContext,
    tokens: &ThemeTokens,
    ratio: f32,
    level: StrengthLevel,
    x: f64,
    y: f64,
    width: f64,
) {
    let track = Rect::new(x, y, x + width, y + BAR_HEIGHT);
    fill_rounded_rect(ctx, track, RADIUS, tokens.strength_track);

    let clamped = f64::from(ratio.clamp(0.0, 1.0));
    if clamped <= 0.0 || level == StrengthLevel::Empty {
        return;
    }
    let fill_color = match level {
        StrengthLevel::Empty => return,
        StrengthLevel::Weak => tokens.strength_weak,
        StrengthLevel::Medium => tokens.strength_medium,
        StrengthLevel::Strong => tokens.strength_strong,
    };
    let fill_w = (width * clamped).max(BAR_HEIGHT);
    fill_rounded_rect(
        ctx,
        Rect::new(x, y, x + fill_w, y + BAR_HEIGHT),
        RADIUS,
        fill_color,
    );
}
