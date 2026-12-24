//! Keyboard shortcut hints row (`↵ unlock · Esc cancel`).

use parley::FontWeight;

use crate::atoms::canvas::DrawCtx;

#[cfg(test)]
mod tests;

const HINT_SIZE: f32 = 12.0;

/// Draw `(key, word)` pairs horizontally starting at `(x, center_y)`.
pub fn draw_hints(
    dc: &mut DrawCtx<'_>,
    items: &[(String, String)],
    x: f64,
    center_y: f64,
    max_x: f64,
) {
    let mut cursor_x = x;
    for (idx, (key, word)) in items.iter().enumerate() {
        if idx > 0 {
            let dot = dc.engine.layout(
                " · ",
                &dc.tokens.font_family,
                HINT_SIZE,
                FontWeight::NORMAL,
                dc.tokens.hint_word,
                None,
            );
            let w = f64::from(dot.width());
            if cursor_x + w > max_x {
                break;
            }
            let y = center_y - f64::from(dot.height()) * 0.5;
            dc.engine.draw_layout(dc.ctx, &dot, cursor_x, y, dc.scale);
            cursor_x += w;
        }
        let key_layout = dc.engine.layout(
            key,
            &dc.tokens.font_family,
            HINT_SIZE,
            FontWeight::SEMI_BOLD,
            dc.tokens.hint_key,
            None,
        );
        let word_layout = dc.engine.layout(
            &format!(" {word}"),
            &dc.tokens.font_family,
            HINT_SIZE,
            FontWeight::NORMAL,
            dc.tokens.hint_word,
            None,
        );
        let pair_w = f64::from(key_layout.width()) + f64::from(word_layout.width());
        if cursor_x + pair_w > max_x {
            break;
        }
        let ky = center_y - f64::from(key_layout.height()) * 0.5;
        dc.engine
            .draw_layout(dc.ctx, &key_layout, cursor_x, ky, dc.scale);
        cursor_x += f64::from(key_layout.width());

        let wy = center_y - f64::from(word_layout.height()) * 0.5;
        dc.engine
            .draw_layout(dc.ctx, &word_layout, cursor_x, wy, dc.scale);
        cursor_x += f64::from(word_layout.width());
    }
}
