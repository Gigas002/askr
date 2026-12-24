//! Password/text input field atom with placeholder, selection, caret, and eye reveal button.

use parley::FontWeight;
use vello_cpu::kurbo::{Rect, Shape};

use crate::atoms::canvas::{DrawCtx, paint_color};
use crate::atoms::shape::{draw_eye_icon, fill_rounded_rect, stroke_rounded_rect};
use crate::atoms::text::TextEngine;
use crate::tokens::ThemeTokens;

#[cfg(test)]
mod tests;

const PAD_X: f64 = 13.0;
const PAD_Y: f64 = 11.0;
const RADIUS: f64 = 8.0;
const BORDER_WIDTH: f64 = 1.5;
const REVEAL_ZONE_W: f64 = 34.0;

/// Plain rendering properties for one input field.
#[derive(Debug, Clone, Copy)]
pub struct FieldProps<'a> {
    /// Visible characters (masked bullets or plaintext).
    pub display_text: &'a str,
    /// Placeholder text shown when `display_text` is empty.
    pub placeholder: &'a str,
    /// Caret position in characters.
    pub cursor: usize,
    /// Whether the entire value is highlighted as selected.
    pub all_selected: bool,
    /// Whether this field currently has keyboard focus.
    pub focused: bool,
    /// Whether to render the inline eye reveal toggle button.
    pub show_reveal: bool,
    /// Whether text is currently revealed (draws slashed eye when `true`).
    pub revealed: bool,
}

/// Interactive rectangles produced by [`draw_field`].
#[derive(Debug, Clone, Copy)]
pub struct FieldRects {
    /// Full field box hit rectangle.
    pub box_rect: Rect,
    /// Eye reveal toggle button hit rectangle, if shown.
    pub reveal_rect: Option<Rect>,
}

/// Measure height of one input field.
pub fn measure_field(engine: &mut TextEngine, tokens: &ThemeTokens) -> f64 {
    let layout = engine.layout(
        "Ag",
        &tokens.field_font_family,
        tokens.field_size,
        FontWeight::NORMAL,
        tokens.text,
        None,
    );
    f64::from(layout.height()).ceil() + PAD_Y * 2.0
}

/// Draw an input field at `(x, y)` with `width`, returning its hit rectangles.
pub fn draw_field(
    dc: &mut DrawCtx<'_>,
    props: FieldProps<'_>,
    x: f64,
    y: f64,
    width: f64,
) -> FieldRects {
    let height = measure_field(dc.engine, dc.tokens);
    let box_rect = Rect::new(x, y, x + width, y + height);

    let bg = if props.focused {
        dc.tokens.field_focus_background
    } else {
        dc.tokens.field_background
    };
    let border = if props.focused {
        dc.tokens.field_focus_border
    } else {
        dc.tokens.field_border
    };
    fill_rounded_rect(dc.ctx, box_rect, RADIUS, bg);
    stroke_rounded_rect(dc.ctx, box_rect, RADIUS, BORDER_WIDTH, border);

    let right_reserve = if props.show_reveal {
        REVEAL_ZONE_W
    } else {
        0.0
    };
    let text_area_w = (width - PAD_X * 2.0 - right_reserve).max(24.0);
    let text_x = x + PAD_X;

    let (shown, color) = if props.display_text.is_empty() {
        (props.placeholder, dc.tokens.field_placeholder)
    } else {
        (props.display_text, dc.tokens.text)
    };
    let layout = dc.engine.layout(
        shown,
        &dc.tokens.field_font_family,
        dc.tokens.field_size,
        FontWeight::NORMAL,
        color,
        None,
    );
    let text_h = f64::from(layout.height());
    let text_y = y + (height - text_h) * 0.5;

    let caret_dx = if props.display_text.is_empty() {
        0.0
    } else {
        dc.engine.measure_prefix_width(
            props.display_text,
            props.cursor,
            &dc.tokens.field_font_family,
            dc.tokens.field_size,
        )
    };
    let scroll_x = (caret_dx - text_area_w + 4.0).max(0.0);

    let clip_rect = Rect::new(
        text_x - 1.0,
        y + 2.0,
        x + width - PAD_X - right_reserve + 2.0,
        y + height - 2.0,
    );
    dc.ctx.push_clip_layer(&clip_rect.to_path(0.1));

    if props.all_selected && !props.display_text.is_empty() {
        let sel_w = f64::from(layout.width()).min(text_area_w);
        fill_rounded_rect(
            dc.ctx,
            Rect::new(text_x, text_y, text_x + sel_w, text_y + text_h),
            3.0,
            dc.tokens.field_selection,
        );
    }

    dc.engine
        .draw_layout(dc.ctx, &layout, text_x - scroll_x, text_y, dc.scale);

    if props.focused {
        let caret_x = (text_x + caret_dx - scroll_x).clamp(text_x, clip_rect.x1 - 2.0);
        dc.ctx.set_paint(paint_color(dc.tokens.text));
        dc.ctx.fill_rect(&Rect::new(
            caret_x,
            text_y + 1.0,
            caret_x + 1.75,
            text_y + text_h - 1.0,
        ));
    }

    dc.ctx.pop_layer();

    let reveal_rect = props.show_reveal.then(|| {
        let rx0 = x + width - REVEAL_ZONE_W - 4.0;
        let r = Rect::new(rx0, y + 4.0, x + width - 4.0, y + height - 4.0);
        let icon_s = 19.0;
        let icon_box = Rect::new(
            (r.x0 + r.x1 - icon_s) * 0.5,
            (r.y0 + r.y1 - icon_s) * 0.5,
            (r.x0 + r.x1 + icon_s) * 0.5,
            (r.y0 + r.y1 + icon_s) * 0.5,
        );
        draw_eye_icon(dc.ctx, icon_box, props.revealed, dc.tokens.reveal_color);
        r
    });

    FieldRects {
        box_rect,
        reveal_rect,
    }
}
