//! Full prompt overlay molecule: translucent backdrop, centered rounded card, header with
//! lock icon badge, description, identity selector, banners, fields, strength meter,
//! checkbox, and footer with keyboard hints and action buttons.

use parley::FontWeight;
use vello_cpu::kurbo::Rect;

use crate::atoms::banner::{BannerKind, draw_banner, measure_banner};
use crate::atoms::button::{ButtonProps, ButtonStyle, draw_button, measure_button};
use crate::atoms::canvas::{DrawCtx, Frame, finish, new_context, paint_color};
use crate::atoms::checkbox::{CheckboxProps, draw_checkbox, measure_checkbox};
use crate::atoms::field::{FieldProps, draw_field, measure_field};
use crate::atoms::hint::draw_hints;
use crate::atoms::shape::{draw_lock_icon, draw_shadow, fill_rounded_rect, stroke_rounded_rect};
use crate::atoms::strength::{BAR_HEIGHT, StrengthLevel, draw_strength_bar};
use crate::atoms::text::TextEngine;
use crate::error::RenderError;
use crate::tokens::ThemeTokens;

#[cfg(test)]
mod tests;

const ICON_BADGE_SIZE: f64 = 42.0;
const ICON_BADGE_RADIUS: f64 = 9.0;
const HEADER_GAP: f64 = 14.0;
const FIELD_STACK_GAP: f64 = 10.0;
const BUTTON_GAP: f64 = 10.0;

/// Identifier of an interactive region inside the rendered card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitId {
    /// Primary input field.
    PrimaryField,
    /// Inline eye reveal button.
    RevealButton,
    /// Confirmation input field.
    ConfirmField,
    /// Checkbox row.
    Choice,
    /// Identity selector pill at `index`.
    IdentityOption(usize),
    /// Cancel button.
    CancelButton,
    /// Confirm/unlock/authenticate button.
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
///
/// Regions pushed later (such as [`HitId::RevealButton`] over [`HitId::PrimaryField`]) take
/// precedence.
#[must_use]
pub fn hit_test(regions: &[HitRegion], x: f64, y: f64) -> Option<HitId> {
    regions
        .iter()
        .rev()
        .find(|r| r.contains(x, y))
        .map(|r| r.id)
}

/// Plain field properties embedded in [`CardProps`].
#[derive(Debug, Clone)]
pub struct CardFieldProps {
    /// Visible text (bullets or plaintext).
    pub display_text: String,
    /// Placeholder text.
    pub placeholder: String,
    /// Cursor position in characters.
    pub cursor: usize,
    /// Whether all text is selected.
    pub all_selected: bool,
    /// Whether focused.
    pub focused: bool,
    /// Whether reveal icon is shown.
    pub show_reveal: bool,
    /// Whether text is currently revealed.
    pub revealed: bool,
}

/// Plain properties describing one rendered prompt overlay frame.
#[derive(Debug, Clone)]
pub struct CardProps {
    /// Primary card heading.
    pub heading: String,
    /// Optional explanatory description.
    pub description: Option<String>,
    /// Optional informational PAM messages.
    pub info_lines: Vec<String>,
    /// Optional error/warning banner.
    pub error_banner: Option<String>,
    /// Primary input field, if active.
    pub primary_field: Option<CardFieldProps>,
    /// Optional confirmation field.
    pub confirm_field: Option<CardFieldProps>,
    /// Optional password strength meter.
    pub strength: Option<(f32, StrengthLevel)>,
    /// Optional checkbox `(label, checked, focused)`.
    pub choice: Option<(String, bool, bool)>,
    /// Optional identity selector labels (shown when `len() > 1`).
    pub identities: Vec<String>,
    /// Selected identity index.
    pub selected_identity: usize,
    /// Cancel button label.
    pub cancel_label: String,
    /// Optional confirm button label.
    pub confirm_label: Option<String>,
    /// Hovered hit target.
    pub hovered: Option<HitId>,
    /// Pressed hit target.
    pub pressed: Option<HitId>,
    /// Footer keyboard hints.
    pub hints: Vec<(String, String)>,
}

/// Render the full-screen translucent backdrop and centered prompt card into a premultiplied
/// BGRA [`Frame`] along with logical-coordinate [`HitRegion`]s.
///
/// # Errors
///
/// Returns [`RenderError::InvalidSurfaceSize`] if `(viewport_w, viewport_h)` or `scale` are invalid.
pub fn render_card(
    engine: &mut TextEngine,
    tokens: &ThemeTokens,
    props: &CardProps,
    viewport_w: u32,
    viewport_h: u32,
    scale: f64,
) -> Result<(Frame, Vec<HitRegion>), RenderError> {
    let mut ctx = new_context(viewport_w, viewport_h, scale)?;
    let vw = f64::from(viewport_w);
    let vh = f64::from(viewport_h);

    // Translucent backdrop covering the entire output.
    ctx.set_paint(paint_color(tokens.backdrop));
    ctx.fill_rect(&Rect::new(0.0, 0.0, vw, vh));

    let card_w = tokens.card_width.min((vw - 32.0).max(260.0));
    let inner_w = (card_w - tokens.card_padding_x * 2.0).max(160.0);

    // Measure every section first so we can center the card vertically.
    let title_w = (inner_w - ICON_BADGE_SIZE - HEADER_GAP).max(80.0) as f32;
    let title_layout = engine.layout(
        &props.heading,
        &tokens.font_family,
        tokens.title_size,
        FontWeight::SEMI_BOLD,
        tokens.text,
        Some(title_w),
    );
    let header_h = ICON_BADGE_SIZE.max(f64::from(title_layout.height()));

    let desc_layout = props.description.as_deref().map(|text| {
        engine.layout(
            text,
            &tokens.font_family,
            tokens.body_size,
            FontWeight::NORMAL,
            tokens.description_text,
            Some(inner_w as f32),
        )
    });

    let identities_h = if props.identities.len() > 1 {
        let (_, pill_h) = measure_button(
            engine,
            tokens,
            ButtonProps {
                label: &props.identities[0],
                style: ButtonStyle::Pill { selected: true },
                hovered: false,
                pressed: false,
            },
        );
        Some(pill_h)
    } else {
        None
    };

    let info_heights: Vec<f64> = props
        .info_lines
        .iter()
        .map(|line| measure_banner(engine, tokens, line, inner_w))
        .collect();

    let error_h = props
        .error_banner
        .as_deref()
        .map(|err| measure_banner(engine, tokens, err, inner_w));

    let field_h = measure_field(engine, tokens);
    let mut fields_block_h = 0.0;
    if props.primary_field.is_some() {
        fields_block_h += field_h;
        if props.strength.is_some() {
            fields_block_h += FIELD_STACK_GAP + BAR_HEIGHT;
        }
        if props.confirm_field.is_some() {
            fields_block_h += FIELD_STACK_GAP + field_h;
        }
    }

    let choice_h = props
        .choice
        .as_ref()
        .map(|(label, _, _)| measure_checkbox(engine, tokens, label, inner_w));

    let cancel_props = ButtonProps {
        label: &props.cancel_label,
        style: ButtonStyle::Secondary,
        hovered: props.hovered == Some(HitId::CancelButton),
        pressed: props.pressed == Some(HitId::CancelButton),
    };
    let (cancel_w, cancel_h) = measure_button(engine, tokens, cancel_props);

    let confirm_measured = props.confirm_label.as_deref().map(|label| {
        let bp = ButtonProps {
            label,
            style: ButtonStyle::Primary,
            hovered: props.hovered == Some(HitId::ConfirmButton),
            pressed: props.pressed == Some(HitId::ConfirmButton),
        };
        (bp, measure_button(engine, tokens, bp))
    });
    let footer_h = confirm_measured.map_or(cancel_h, |(_, (_, h))| cancel_h.max(h));

    // Sum section heights with gaps.
    let gap = tokens.section_gap;
    let mut content_h = header_h;
    if let Some(ref d) = desc_layout {
        content_h += gap + f64::from(d.height());
    }
    if let Some(h) = identities_h {
        content_h += gap + h;
    }
    for h in &info_heights {
        content_h += gap + *h;
    }
    if let Some(h) = error_h {
        content_h += gap + h;
    }
    if fields_block_h > 0.0 {
        content_h += gap + fields_block_h;
    }
    if let Some(h) = choice_h {
        content_h += gap + h;
    }
    content_h += gap + footer_h;

    let card_h = content_h + tokens.card_padding_y * 2.0;
    let card_x = ((vw - card_w) * 0.5).round();
    let card_y = ((vh - card_h) * 0.5).max(16.0).round();
    let card_rect = Rect::new(card_x, card_y, card_x + card_w, card_y + card_h);

    // Shadow, card fill, and border.
    draw_shadow(&mut ctx, card_rect, tokens.card_radius, tokens.shadow_color);
    fill_rounded_rect(
        &mut ctx,
        card_rect,
        tokens.card_radius,
        tokens.card_background,
    );
    stroke_rounded_rect(
        &mut ctx,
        card_rect,
        tokens.card_radius,
        tokens.card_border_width,
        tokens.card_border,
    );

    let mut regions = Vec::new();
    let x = card_x + tokens.card_padding_x;
    let mut y = card_y + tokens.card_padding_y;

    // Header: lock badge + title.
    let badge_y = y + (header_h - ICON_BADGE_SIZE) * 0.5;
    let badge_rect = Rect::new(x, badge_y, x + ICON_BADGE_SIZE, badge_y + ICON_BADGE_SIZE);
    fill_rounded_rect(
        &mut ctx,
        badge_rect,
        ICON_BADGE_RADIUS,
        tokens.icon_background,
    );
    draw_lock_icon(&mut ctx, badge_rect.inset(-9.0), tokens.icon_color);

    let title_y = y + (header_h - f64::from(title_layout.height())) * 0.5;
    engine.draw_layout(
        &mut ctx,
        &title_layout,
        x + ICON_BADGE_SIZE + HEADER_GAP,
        title_y,
        scale,
    );
    y += header_h;

    // Description.
    if let Some(ref d) = desc_layout {
        y += gap;
        engine.draw_layout(&mut ctx, d, x, y, scale);
        y += f64::from(d.height());
    }

    // Polkit identity selector pills.
    if let Some(h) = identities_h {
        y += gap;
        let mut pill_x = x;
        for (idx, name) in props.identities.iter().enumerate() {
            let bp = ButtonProps {
                label: name,
                style: ButtonStyle::Pill {
                    selected: idx == props.selected_identity,
                },
                hovered: props.hovered == Some(HitId::IdentityOption(idx)),
                pressed: props.pressed == Some(HitId::IdentityOption(idx)),
            };
            let (pw, _) = measure_button(engine, tokens, bp);
            if pill_x + pw > x + inner_w && pill_x > x {
                break;
            }
            let rect = draw_button(&mut ctx, engine, tokens, bp, pill_x, y, scale);
            regions.push(HitRegion::from_rect(HitId::IdentityOption(idx), rect));
            pill_x += rect.width() + 8.0;
        }
        y += h;
    }

    // PAM info banners.
    for line in &props.info_lines {
        y += gap;
        let mut dc = DrawCtx {
            ctx: &mut ctx,
            engine,
            tokens,
            scale,
        };
        let h = draw_banner(&mut dc, BannerKind::Info, line, x, y, inner_w);
        y += h;
    }

    // Error/warning banner.
    if let Some(err) = props.error_banner.as_deref() {
        y += gap;
        let mut dc = DrawCtx {
            ctx: &mut ctx,
            engine,
            tokens,
            scale,
        };
        let h = draw_banner(&mut dc, BannerKind::Error, err, x, y, inner_w);
        y += h;
    }

    // Primary field, strength bar, confirmation field.
    if let Some(ref pf) = props.primary_field {
        y += gap;
        let rects = {
            let mut dc = DrawCtx {
                ctx: &mut ctx,
                engine,
                tokens,
                scale,
            };
            draw_field(
                &mut dc,
                FieldProps {
                    display_text: &pf.display_text,
                    placeholder: &pf.placeholder,
                    cursor: pf.cursor,
                    all_selected: pf.all_selected,
                    focused: pf.focused,
                    show_reveal: pf.show_reveal,
                    revealed: pf.revealed,
                },
                x,
                y,
                inner_w,
            )
        };
        regions.push(HitRegion::from_rect(HitId::PrimaryField, rects.box_rect));
        if let Some(reveal_rect) = rects.reveal_rect {
            regions.push(HitRegion::from_rect(HitId::RevealButton, reveal_rect));
        }
        y += rects.box_rect.height();

        if let Some((ratio, level)) = props.strength {
            y += FIELD_STACK_GAP;
            draw_strength_bar(&mut ctx, tokens, ratio, level, x, y, inner_w);
            y += BAR_HEIGHT;
        }

        if let Some(ref cf) = props.confirm_field {
            y += FIELD_STACK_GAP;
            let cf_rects = {
                let mut dc = DrawCtx {
                    ctx: &mut ctx,
                    engine,
                    tokens,
                    scale,
                };
                draw_field(
                    &mut dc,
                    FieldProps {
                        display_text: &cf.display_text,
                        placeholder: &cf.placeholder,
                        cursor: cf.cursor,
                        all_selected: cf.all_selected,
                        focused: cf.focused,
                        show_reveal: false,
                        revealed: cf.revealed,
                    },
                    x,
                    y,
                    inner_w,
                )
            };
            regions.push(HitRegion::from_rect(HitId::ConfirmField, cf_rects.box_rect));
            y += cf_rects.box_rect.height();
        }
    }

    // Optional checkbox.
    if let Some((ref label, checked, focused)) = props.choice {
        y += gap;
        let mut dc = DrawCtx {
            ctx: &mut ctx,
            engine,
            tokens,
            scale,
        };
        let rect = draw_checkbox(
            &mut dc,
            CheckboxProps {
                label,
                checked,
                focused,
            },
            x,
            y,
            inner_w,
        );
        regions.push(HitRegion::from_rect(HitId::Choice, rect));
        y += rect.height();
    }

    // Footer: hints on left, Cancel + Confirm buttons on right.
    y += gap;
    let mut right_edge = x + inner_w;
    if let Some((bp, (bw, bh))) = confirm_measured {
        let bx = right_edge - bw;
        let by = y + (footer_h - bh) * 0.5;
        let rect = draw_button(&mut ctx, engine, tokens, bp, bx, by, scale);
        regions.push(HitRegion::from_rect(HitId::ConfirmButton, rect));
        right_edge = bx - BUTTON_GAP;
    }

    let cancel_x = right_edge - cancel_w;
    let cancel_y = y + (footer_h - cancel_h) * 0.5;
    let cancel_rect = draw_button(
        &mut ctx,
        engine,
        tokens,
        cancel_props,
        cancel_x,
        cancel_y,
        scale,
    );
    regions.push(HitRegion::from_rect(HitId::CancelButton, cancel_rect));

    let mut dc = DrawCtx {
        ctx: &mut ctx,
        engine,
        tokens,
        scale,
    };
    draw_hints(
        &mut dc,
        &props.hints,
        x,
        y + footer_h * 0.5,
        cancel_x - 10.0,
    );

    let frame = finish(&mut ctx, engine.resources_mut());
    Ok((frame, regions))
}
