//! Checkbox atom with checkmark glyph and label.

use parley::FontWeight;
use vello_cpu::kurbo::Rect;

use crate::atoms::canvas::DrawCtx;
use crate::atoms::shape::{draw_checkmark, fill_rounded_rect, stroke_rounded_rect};
use crate::atoms::text::TextEngine;
use crate::tokens::ThemeTokens;

#[cfg(test)]
mod tests;

const BOX_SIZE: f64 = 16.0;
const GAP: f64 = 10.0;
const RADIUS: f64 = 4.0;

/// Checkbox rendering properties.
#[derive(Debug, Clone, Copy)]
pub struct CheckboxProps<'a> {
    /// Label text shown next to the box.
    pub label: &'a str,
    /// Whether checked.
    pub checked: bool,
    /// Whether focused by keyboard.
    pub focused: bool,
}

/// Measure height of a checkbox row within `max_width`.
pub fn measure_checkbox(
    engine: &mut TextEngine,
    tokens: &ThemeTokens,
    label: &str,
    max_width: f64,
) -> f64 {
    let text_w = (max_width - BOX_SIZE - GAP).max(40.0) as f32;
    let layout = engine.layout(
        label,
        &tokens.font_family,
        tokens.body_size,
        FontWeight::NORMAL,
        tokens.description_text,
        Some(text_w),
    );
    f64::from(layout.height()).max(BOX_SIZE)
}

/// Draw a checkbox row at `(x, y)`, returning its hit [`Rect`].
pub fn draw_checkbox(
    dc: &mut DrawCtx<'_>,
    props: CheckboxProps<'_>,
    x: f64,
    y: f64,
    max_width: f64,
) -> Rect {
    let text_color = if props.checked {
        dc.tokens.text
    } else {
        dc.tokens.description_text
    };
    let text_w = (max_width - BOX_SIZE - GAP).max(40.0) as f32;
    let layout = dc.engine.layout(
        props.label,
        &dc.tokens.font_family,
        dc.tokens.body_size,
        FontWeight::NORMAL,
        text_color,
        Some(text_w),
    );
    let row_h = f64::from(layout.height()).max(BOX_SIZE);
    let box_y = y + (row_h - BOX_SIZE) * 0.5;
    let box_rect = Rect::new(x, box_y, x + BOX_SIZE, box_y + BOX_SIZE);

    let bg = if props.checked {
        dc.tokens.confirm_background
    } else {
        dc.tokens.field_background
    };
    let border = if props.focused {
        dc.tokens.field_focus_border
    } else if props.checked {
        dc.tokens.confirm_hover
    } else {
        dc.tokens.field_border
    };
    fill_rounded_rect(dc.ctx, box_rect, RADIUS, bg);
    stroke_rounded_rect(dc.ctx, box_rect, RADIUS, 1.2, border);
    if props.checked {
        draw_checkmark(dc.ctx, box_rect, dc.tokens.confirm_text);
    }

    let text_y = y + (row_h - f64::from(layout.height())) * 0.5;
    dc.engine
        .draw_layout(dc.ctx, &layout, x + BOX_SIZE + GAP, text_y, dc.scale);

    Rect::new(
        x,
        y,
        x + BOX_SIZE + GAP + f64::from(layout.width()),
        y + row_h,
    )
}
