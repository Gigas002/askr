//! Rounded action buttons (primary confirm and secondary cancel/pill).

use parley::FontWeight;
use vello_cpu::RenderContext;
use vello_cpu::kurbo::Rect;

use crate::atoms::shape::{fill_rounded_rect, stroke_rounded_rect};
use crate::atoms::text::TextEngine;
use crate::tokens::ThemeTokens;

#[cfg(test)]
mod tests;

const PAD_Y: f64 = 9.0;
const RADIUS: f64 = 7.0;

/// Visual emphasis of a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    /// Primary confirmation action (accent fill).
    Primary,
    /// Secondary cancel action.
    Secondary,
    /// Selectable pill chip (e.g. polkit user identity).
    Pill {
        /// Whether this chip is currently selected.
        selected: bool,
    },
}

/// Input properties for measuring or drawing a button.
#[derive(Debug, Clone, Copy)]
pub struct ButtonProps<'a> {
    /// Text label.
    pub label: &'a str,
    /// Visual style.
    pub style: ButtonStyle,
    /// Pointer is hovering over this button.
    pub hovered: bool,
    /// Pointer is pressed on this button.
    pub pressed: bool,
}

/// Measure `(width, height)` of a button.
pub fn measure_button(
    engine: &mut TextEngine,
    tokens: &ThemeTokens,
    props: ButtonProps<'_>,
) -> (f64, f64) {
    let pad_x = match props.style {
        ButtonStyle::Primary => 18.0,
        ButtonStyle::Secondary | ButtonStyle::Pill { .. } => 13.0,
    };
    let layout = engine.layout(
        props.label,
        &tokens.font_family,
        tokens.body_size,
        FontWeight::MEDIUM,
        tokens.confirm_text,
        None,
    );
    (
        f64::from(layout.width()).ceil() + pad_x * 2.0,
        f64::from(layout.height()).ceil() + PAD_Y * 2.0,
    )
}

/// Draw a button with top-left at `(x, y)`, returning its bounding [`Rect`].
pub fn draw_button(
    ctx: &mut RenderContext,
    engine: &mut TextEngine,
    tokens: &ThemeTokens,
    props: ButtonProps<'_>,
    x: f64,
    y: f64,
    scale: f64,
) -> Rect {
    let (pad_x, bg, fg, border) = match props.style {
        ButtonStyle::Primary => (
            18.0,
            if props.hovered || props.pressed {
                tokens.confirm_hover
            } else {
                tokens.confirm_background
            },
            tokens.confirm_text,
            None,
        ),
        ButtonStyle::Secondary => (
            13.0,
            if props.hovered || props.pressed {
                tokens.cancel_hover
            } else {
                tokens.cancel_background
            },
            tokens.cancel_text,
            None,
        ),
        ButtonStyle::Pill { selected } => (
            12.0,
            if selected {
                tokens.confirm_background
            } else if props.hovered {
                tokens.cancel_hover
            } else {
                tokens.cancel_background
            },
            if selected {
                tokens.confirm_text
            } else {
                tokens.cancel_text
            },
            Some(if selected {
                tokens.field_focus_border
            } else {
                tokens.field_border
            }),
        ),
    };
    let layout = engine.layout(
        props.label,
        &tokens.font_family,
        tokens.body_size,
        FontWeight::MEDIUM,
        fg,
        None,
    );
    let w = f64::from(layout.width()).ceil() + pad_x * 2.0;
    let h = f64::from(layout.height()).ceil() + PAD_Y * 2.0;
    let rect = Rect::new(x, y, x + w, y + h);
    fill_rounded_rect(ctx, rect, RADIUS, bg);
    if let Some(border_color) = border {
        stroke_rounded_rect(ctx, rect, RADIUS, 1.0, border_color);
    }
    let text_x = x + (w - f64::from(layout.width())) * 0.5;
    let text_y = y + (h - f64::from(layout.height())) * 0.5;
    engine.draw_layout(ctx, &layout, text_x, text_y, scale);
    rect
}
