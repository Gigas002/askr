//! Minimalist `tofi-rs`/`abar`-style prompt molecule: optional backdrop, crisp bordered box,
//! and pure typography (zero icons, zero shadows, zero heavy chrome).

use parley::FontWeight;
use vello_cpu::kurbo::{Rect, Shape as _};

use crate::atoms::canvas::{DrawCtx, Frame, finish, new_context, paint_color};
use crate::atoms::frame::draw_box_frame;
use crate::atoms::text::TextEngine;
use crate::error::RenderError;
use crate::tokens::{Rgba, ThemeTokens};

#[cfg(test)]
mod tests;

const INPUT_PAD_Y: f64 = 4.0;
const RULE_HEIGHT: f64 = 1.0;
const CARET_WIDTH: f64 = 2.0;

/// Identifier of an interactive region inside the rendered prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitId {
    /// Primary input line.
    PrimaryField,
    /// Confirmation input line.
    ConfirmField,
    /// Optional checkbox text row.
    Choice,
    /// Identity selector entry at `index`.
    IdentityOption(usize),
    /// Cancel action.
    CancelButton,
    /// Confirm/unlock/authenticate action.
    ConfirmButton,
}

/// Interactive hit-test rectangle in logical surface pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitRegion {
    /// Target identifier.
    pub id: HitId,
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

impl HitRegion {
    fn from_rect(id: HitId, rect: Rect) -> Self {
        Self {
            id,
            x: rect.x0,
            y: rect.y0,
            width: rect.width(),
            height: rect.height(),
        }
    }

    /// Return whether logical point `(px, py)` falls inside this hit region.
    #[must_use]
    pub fn contains(&self, px: f64, py: f64) -> bool {
        px >= self.x && px <= self.x + self.width && py >= self.y && py <= self.y + self.height
    }
}

/// Find the topmost interactive [`HitId`] at logical coordinates `(x, y)`.
#[must_use]
pub fn hit_test(regions: &[HitRegion], x: f64, y: f64) -> Option<HitId> {
    regions
        .iter()
        .rev()
        .find(|r| r.contains(x, y))
        .map(|r| r.id)
}

/// Plain field properties embedded in [`PromptProps`].
#[derive(Debug, Clone)]
pub struct PromptFieldProps {
    /// Prompt label shown before the input (e.g. `"Password"`).
    pub label: String,
    /// Visible text (masked characters or plaintext).
    pub display_text: String,
    /// Cursor position in characters.
    pub cursor: usize,
    /// Whether all text is selected.
    pub all_selected: bool,
    /// Whether this field currently has keyboard focus.
    pub focused: bool,
    /// Optional inline text tag shown at the right edge (e.g. `"[strong]"`).
    pub tag: Option<String>,
}

/// Plain properties describing one rendered prompt overlay frame.
#[derive(Debug, Clone)]
pub struct PromptProps {
    /// Primary heading line.
    pub heading: String,
    /// Optional explanatory description.
    pub description: Option<String>,
    /// Optional informational PAM messages.
    pub info_lines: Vec<String>,
    /// Optional error/warning line.
    pub error_banner: Option<String>,
    /// Primary input line, if active.
    pub primary_field: Option<PromptFieldProps>,
    /// Optional confirmation input line.
    pub confirm_field: Option<PromptFieldProps>,
    /// Optional checkbox `(label, checked, focused)`.
    pub choice: Option<(String, bool, bool)>,
    /// Optional identity selector labels (shown when `len() > 1`).
    pub identities: Vec<String>,
    /// Selected identity index.
    pub selected_identity: usize,
    /// Cancel action label.
    pub cancel_label: String,
    /// Whether cancel currently has keyboard focus.
    pub cancel_focused: bool,
    /// Optional confirm action label.
    pub confirm_label: Option<String>,
    /// Whether confirm currently has keyboard focus.
    pub confirm_focused: bool,
    /// Hovered hit target.
    pub hovered: Option<HitId>,
    /// Pressed hit target.
    pub pressed: Option<HitId>,
}

fn measure_line_height(engine: &mut TextEngine, tokens: &ThemeTokens) -> f64 {
    let sample = engine.layout(
        "Ag",
        &tokens.font_family,
        tokens.font_size,
        FontWeight::NORMAL,
        tokens.text,
        None,
    );
    f64::from(sample.height()).ceil()
}

fn draw_input_line(
    dc: &mut DrawCtx<'_>,
    field: &PromptFieldProps,
    x: f64,
    y: f64,
    width: f64,
    line_h: f64,
) -> Rect {
    let row_h = line_h + INPUT_PAD_Y * 2.0 + RULE_HEIGHT;
    let text_y = y + INPUT_PAD_Y;

    let prompt_text = format!("{}: ", field.label);
    let prompt_color = if field.focused {
        dc.tokens.prompt
    } else {
        dc.tokens.muted
    };
    let prompt_layout = dc.engine.layout(
        &prompt_text,
        &dc.tokens.font_family,
        dc.tokens.font_size,
        FontWeight::NORMAL,
        prompt_color,
        None,
    );
    dc.engine
        .draw_layout(dc.ctx, &prompt_layout, x, text_y, dc.scale);
    let prompt_w = f64::from(prompt_layout.width());

    let tag_layout = field.tag.as_deref().map(|tag| {
        dc.engine.layout(
            tag,
            &dc.tokens.font_family,
            dc.tokens.font_size,
            FontWeight::NORMAL,
            dc.tokens.muted,
            None,
        )
    });
    let tag_reserve = tag_layout
        .as_ref()
        .map_or(0.0, |l| f64::from(l.width()) + 10.0);

    let input_x = x + prompt_w;
    let input_w = (width - prompt_w - tag_reserve).max(24.0);

    let input_layout = dc.engine.layout(
        &field.display_text,
        &dc.tokens.font_family,
        dc.tokens.font_size,
        FontWeight::NORMAL,
        dc.tokens.input,
        None,
    );
    let caret_dx = if field.display_text.is_empty() {
        0.0
    } else {
        dc.engine.measure_prefix_width(
            &field.display_text,
            field.cursor,
            &dc.tokens.font_family,
            dc.tokens.font_size,
        )
    };
    let scroll_x = (caret_dx - input_w + CARET_WIDTH + 2.0).max(0.0);

    let clip_rect = Rect::new(
        input_x - 1.0,
        y,
        input_x + input_w + 1.0,
        y + row_h - RULE_HEIGHT,
    );
    dc.ctx.push_clip_layer(&clip_rect.to_path(0.1));

    if field.all_selected && !field.display_text.is_empty() {
        let sel_w = f64::from(input_layout.width()).min(input_w);
        dc.ctx.set_paint(paint_color(dc.tokens.selection));
        dc.ctx.fill_rect(&Rect::new(
            input_x,
            text_y,
            input_x + sel_w,
            text_y + line_h,
        ));
    }

    if !field.display_text.is_empty() {
        dc.engine
            .draw_layout(dc.ctx, &input_layout, input_x - scroll_x, text_y, dc.scale);
    }

    if field.focused {
        let caret_x = (input_x + caret_dx - scroll_x).clamp(input_x, clip_rect.x1 - CARET_WIDTH);
        dc.ctx.set_paint(paint_color(dc.tokens.cursor));
        dc.ctx.fill_rect(&Rect::new(
            caret_x,
            text_y + 1.0,
            caret_x + CARET_WIDTH,
            text_y + line_h - 1.0,
        ));
    }

    dc.ctx.pop_layer();

    if let Some(ref tl) = tag_layout {
        let tx = x + width - f64::from(tl.width());
        dc.engine.draw_layout(dc.ctx, tl, tx, text_y, dc.scale);
    }

    // Minimal 1px underline indicating the input line and focus state.
    let rule_color: Rgba = if field.focused {
        dc.tokens.accent
    } else {
        [
            dc.tokens.muted[0],
            dc.tokens.muted[1],
            dc.tokens.muted[2],
            75,
        ]
    };
    dc.ctx.set_paint(paint_color(rule_color));
    dc.ctx
        .fill_rect(&Rect::new(x, y + row_h - RULE_HEIGHT, x + width, y + row_h));

    Rect::new(x, y, x + width, y + row_h)
}

/// Render the minimalist prompt box into a premultiplied BGRA [`Frame`] along with
/// logical-coordinate [`HitRegion`]s.
///
/// # Errors
///
/// Returns [`RenderError::InvalidSurfaceSize`] if `(viewport_w, viewport_h)` or `scale` are invalid.
pub fn render_prompt(
    engine: &mut TextEngine,
    tokens: &ThemeTokens,
    props: &PromptProps,
    viewport_w: u32,
    viewport_h: u32,
    scale: f64,
) -> Result<(Frame, Vec<HitRegion>), RenderError> {
    let mut ctx = new_context(viewport_w, viewport_h, scale)?;
    let vw = f64::from(viewport_w);
    let vh = f64::from(viewport_h);

    if tokens.backdrop[3] > 0 {
        ctx.set_paint(paint_color(tokens.backdrop));
        ctx.fill_rect(&Rect::new(0.0, 0.0, vw, vh));
    }

    let frame_inset = tokens.outline_width.max(0.0) + tokens.border_width.max(0.0);
    let box_w = tokens.width.min((vw - 32.0).max(220.0));
    let inner_w = (box_w - 2.0 * (frame_inset + tokens.padding_x)).max(140.0);
    let line_h = measure_line_height(engine, tokens);
    let input_row_h = line_h + INPUT_PAD_Y * 2.0 + RULE_HEIGHT;
    let gap = tokens.line_gap;

    // Measure every visible section first so the box centers cleanly.
    let title_layout = engine.layout(
        &props.heading,
        &tokens.font_family,
        tokens.title_size,
        FontWeight::BOLD,
        tokens.accent,
        Some(inner_w as f32),
    );

    let desc_layout = props.description.as_deref().map(|text| {
        engine.layout(
            text,
            &tokens.font_family,
            tokens.font_size,
            FontWeight::NORMAL,
            tokens.muted,
            Some(inner_w as f32),
        )
    });

    let info_layouts: Vec<_> = props
        .info_lines
        .iter()
        .map(|line| {
            engine.layout(
                line,
                &tokens.font_family,
                tokens.font_size,
                FontWeight::NORMAL,
                tokens.info,
                Some(inner_w as f32),
            )
        })
        .collect();

    let error_layout = props.error_banner.as_deref().map(|err| {
        engine.layout(
            err,
            &tokens.font_family,
            tokens.font_size,
            FontWeight::NORMAL,
            tokens.error,
            Some(inner_w as f32),
        )
    });

    let choice_layout = props.choice.as_ref().map(|(label, checked, focused)| {
        let prefix = if *checked { "[x] " } else { "[ ] " };
        let full = format!("{prefix}{label}");
        let color = if *focused || props.hovered == Some(HitId::Choice) {
            tokens.accent
        } else if *checked {
            tokens.text
        } else {
            tokens.muted
        };
        engine.layout(
            &full,
            &tokens.font_family,
            tokens.font_size,
            FontWeight::NORMAL,
            color,
            Some(inner_w as f32),
        )
    });

    let mut content_h = f64::from(title_layout.height());
    if let Some(ref d) = desc_layout {
        content_h += gap + f64::from(d.height());
    }
    if props.identities.len() > 1 {
        content_h += gap + line_h;
    }
    for info in &info_layouts {
        content_h += gap + f64::from(info.height());
    }
    if let Some(ref err) = error_layout {
        content_h += gap + f64::from(err.height());
    }
    if props.primary_field.is_some() {
        content_h += gap + input_row_h;
    }
    if props.confirm_field.is_some() {
        content_h += gap + input_row_h;
    }
    if let Some(ref ch) = choice_layout {
        content_h += gap + f64::from(ch.height());
    }
    // Actions row
    content_h += gap * 1.5 + line_h;

    let box_h = content_h + 2.0 * (frame_inset + tokens.padding_y);
    let box_x = ((vw - box_w) * 0.5).round();
    let box_y = ((vh - box_h) * 0.5).max(16.0).round();
    let box_rect = Rect::new(box_x, box_y, box_x + box_w, box_y + box_h);

    draw_box_frame(&mut ctx, box_rect, tokens);

    let mut regions = Vec::new();
    let x = box_x + frame_inset + tokens.padding_x;
    let mut y = box_y + frame_inset + tokens.padding_y;

    // Title
    engine.draw_layout(&mut ctx, &title_layout, x, y, scale);
    y += f64::from(title_layout.height());

    // Description
    if let Some(ref d) = desc_layout {
        y += gap;
        engine.draw_layout(&mut ctx, d, x, y, scale);
        y += f64::from(d.height());
    }

    // Identities row (polkit multi-user)
    if props.identities.len() > 1 {
        y += gap;
        let prefix = engine.layout(
            "user: ",
            &tokens.font_family,
            tokens.font_size,
            FontWeight::NORMAL,
            tokens.muted,
            None,
        );
        engine.draw_layout(&mut ctx, &prefix, x, y, scale);
        let mut cursor_x = x + f64::from(prefix.width());
        for (idx, name) in props.identities.iter().enumerate() {
            let selected = idx == props.selected_identity;
            let hovered = props.hovered == Some(HitId::IdentityOption(idx));
            let text = if selected {
                format!("[{name}]")
            } else {
                name.clone()
            };
            let color = if selected {
                tokens.accent
            } else if hovered {
                tokens.text
            } else {
                tokens.muted
            };
            let weight = if selected {
                FontWeight::BOLD
            } else {
                FontWeight::NORMAL
            };
            let layout = engine.layout(
                &text,
                &tokens.font_family,
                tokens.font_size,
                weight,
                color,
                None,
            );
            let w = f64::from(layout.width());
            if cursor_x + w > x + inner_w && cursor_x > x + f64::from(prefix.width()) {
                break;
            }
            engine.draw_layout(&mut ctx, &layout, cursor_x, y, scale);
            regions.push(HitRegion::from_rect(
                HitId::IdentityOption(idx),
                Rect::new(cursor_x, y, cursor_x + w, y + line_h),
            ));
            cursor_x += w + 12.0;
        }
        y += line_h;
    }

    // Info lines
    for info in &info_layouts {
        y += gap;
        engine.draw_layout(&mut ctx, info, x, y, scale);
        y += f64::from(info.height());
    }

    // Error line
    if let Some(ref err) = error_layout {
        y += gap;
        engine.draw_layout(&mut ctx, err, x, y, scale);
        y += f64::from(err.height());
    }

    // Primary field
    if let Some(ref pf) = props.primary_field {
        y += gap;
        let rect = {
            let mut dc = DrawCtx {
                ctx: &mut ctx,
                engine,
                tokens,
                scale,
            };
            draw_input_line(&mut dc, pf, x, y, inner_w, line_h)
        };
        regions.push(HitRegion::from_rect(HitId::PrimaryField, rect));
        y += rect.height();
    }

    // Confirm field
    if let Some(ref cf) = props.confirm_field {
        y += gap;
        let rect = {
            let mut dc = DrawCtx {
                ctx: &mut ctx,
                engine,
                tokens,
                scale,
            };
            draw_input_line(&mut dc, cf, x, y, inner_w, line_h)
        };
        regions.push(HitRegion::from_rect(HitId::ConfirmField, rect));
        y += rect.height();
    }

    // Choice checkbox row (plain text)
    if let Some(ref ch) = choice_layout {
        y += gap;
        engine.draw_layout(&mut ctx, ch, x, y, scale);
        let h = f64::from(ch.height());
        let w = f64::from(ch.width()).min(inner_w);
        regions.push(HitRegion::from_rect(
            HitId::Choice,
            Rect::new(x, y, x + w, y + h),
        ));
        y += h;
    }

    // Actions row: `[Confirm]  [Cancel]`
    y += gap * 1.5;
    let mut action_x = x;
    if let Some(ref label) = props.confirm_label {
        let active = props.confirm_focused
            || props.hovered == Some(HitId::ConfirmButton)
            || props.pressed == Some(HitId::ConfirmButton);
        let text = format!("[{label}]");
        let color = if active { tokens.accent } else { tokens.text };
        let weight = if active {
            FontWeight::BOLD
        } else {
            FontWeight::NORMAL
        };
        let layout = engine.layout(
            &text,
            &tokens.font_family,
            tokens.font_size,
            weight,
            color,
            None,
        );
        let w = f64::from(layout.width());
        engine.draw_layout(&mut ctx, &layout, action_x, y, scale);
        regions.push(HitRegion::from_rect(
            HitId::ConfirmButton,
            Rect::new(action_x, y, action_x + w, y + line_h),
        ));
        action_x += w + 16.0;
    }

    {
        let active = props.cancel_focused
            || props.hovered == Some(HitId::CancelButton)
            || props.pressed == Some(HitId::CancelButton);
        let text = format!("[{}]", props.cancel_label);
        let color = if active { tokens.accent } else { tokens.muted };
        let weight = if active {
            FontWeight::BOLD
        } else {
            FontWeight::NORMAL
        };
        let layout = engine.layout(
            &text,
            &tokens.font_family,
            tokens.font_size,
            weight,
            color,
            None,
        );
        let w = f64::from(layout.width());
        engine.draw_layout(&mut ctx, &layout, action_x, y, scale);
        regions.push(HitRegion::from_rect(
            HitId::CancelButton,
            Rect::new(action_x, y, action_x + w, y + line_h),
        ));
    }

    let frame = finish(&mut ctx, engine.resources_mut());
    Ok((frame, regions))
}
