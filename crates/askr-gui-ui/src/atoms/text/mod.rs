//! Text shaping and rendering via `parley` 0.14 and `vello_cpu` 0.5.

use std::borrow::Cow;

use parley::setting::Tag;
use parley::{
    FontFamily, FontFamilyName, FontFeature, FontFeatures, FontWeight, GenericFamily, Layout,
    LayoutContext, LineHeight, PositionedLayoutItem, StyleProperty,
};
use vello_cpu::kurbo::Affine;
use vello_cpu::{Glyph, RenderContext, Resources};

use crate::atoms::canvas::{paint_color, snap};
use crate::tokens::Rgba;

#[cfg(test)]
mod tests;

/// Disable OpenType contextual/standard ligatures so repeated mask characters (such as
/// `***` in Cascadia Code / CaskaydiaCove) and literal passwords/commands render verbatim
/// without jumping or merging glyphs.
const NO_LIGATURES: [FontFeature; 4] = [
    FontFeature::new(Tag::from_bytes(*b"calt"), 0),
    FontFeature::new(Tag::from_bytes(*b"liga"), 0),
    FontFeature::new(Tag::from_bytes(*b"clig"), 0),
    FontFeature::new(Tag::from_bytes(*b"dlig"), 0),
];

/// Reusable `parley` font/layout context and `vello_cpu` glyph resource cache.
///
/// Not `Send` — keep on the UI thread.
pub struct TextEngine {
    fonts: parley::FontContext,
    layouts: LayoutContext<Rgba>,
    resources: Resources,
}

impl Default for TextEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TextEngine {
    /// Create a new text shaping engine with system font discovery.
    #[must_use]
    pub fn new() -> Self {
        Self {
            fonts: parley::FontContext::new(),
            layouts: LayoutContext::new(),
            resources: Resources::new(),
        }
    }

    /// Borrow `vello_cpu` glyph resources mutably.
    pub fn resources_mut(&mut self) -> &mut Resources {
        &mut self.resources
    }

    /// Shape `text` into a layout, optionally wrapping at `max_width` logical pixels.
    pub fn layout(
        &mut self,
        text: &str,
        family_list: &str,
        font_size: f32,
        weight: FontWeight,
        color: Rgba,
        max_width: Option<f32>,
    ) -> Layout<Rgba> {
        let families = parse_families(family_list);
        let mut builder = self
            .layouts
            .ranged_builder(&mut self.fonts, text, 1.0, true);
        builder.push_default(StyleProperty::FontFamily(FontFamily::List(Cow::Owned(
            families,
        ))));
        builder.push_default(StyleProperty::FontSize(font_size));
        builder.push_default(StyleProperty::FontWeight(weight));
        builder.push_default(StyleProperty::FontFeatures(FontFeatures::List(
            Cow::Borrowed(&NO_LIGATURES),
        )));
        builder.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(
            1.35,
        )));
        builder.push_default(StyleProperty::Brush(color));
        let mut layout = builder.build(text);
        layout.break_all_lines(max_width);
        layout
    }

    /// Measure the X advance of the first `char_count` characters of `text` on one line.
    pub fn measure_prefix_width(
        &mut self,
        text: &str,
        char_count: usize,
        family_list: &str,
        font_size: f32,
    ) -> f64 {
        let byte_end = text
            .char_indices()
            .nth(char_count)
            .map_or(text.len(), |(idx, _)| idx);
        let prefix = &text[..byte_end];
        if prefix.is_empty() {
            return 0.0;
        }
        let layout = self.layout(
            prefix,
            family_list,
            font_size,
            FontWeight::NORMAL,
            [255, 255, 255, 255],
            None,
        );
        f64::from(layout.width())
    }

    /// Draw a shaped `layout` at logical `(x, y)` onto `ctx`.
    pub fn draw_layout(
        &mut self,
        ctx: &mut RenderContext,
        layout: &Layout<Rgba>,
        x: f64,
        y: f64,
        scale: f64,
    ) {
        let (x, y) = (snap(x, scale), snap(y, scale));
        for line in layout.lines() {
            for item in line.items() {
                let PositionedLayoutItem::GlyphRun(glyph_run) = item else {
                    continue;
                };
                let style = glyph_run.style();
                let run = glyph_run.run();
                ctx.set_paint(paint_color(style.brush));

                let coords: Vec<i16> = run
                    .normalized_coords()
                    .iter()
                    .map(|c| c.to_bits())
                    .collect();
                let skew = run.synthesis().skew().map_or(Affine::IDENTITY, |deg| {
                    Affine::skew(f64::from(deg).to_radians().tan(), 0.0)
                });
                let glyphs = glyph_run.positioned_glyphs().map(|g| Glyph {
                    id: g.id,
                    x: x as f32 + g.x,
                    y: y as f32 + g.y,
                });
                if let Err(err) = ctx
                    .glyph_run(&mut self.resources, run.font())
                    .font_size(run.font_size())
                    .normalized_coords(&coords)
                    .glyph_transform(skew)
                    .hint(true)
                    .fill_glyphs(glyphs)
                {
                    tracing::debug!(error = ?err, "glyph run rendered with errors");
                }
            }
        }
    }
}

fn parse_families(list: &str) -> Vec<FontFamilyName<'static>> {
    let mut out: Vec<FontFamilyName<'static>> = list
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|name| match name.to_ascii_lowercase().as_str() {
            "sans" | "sans-serif" => FontFamilyName::Generic(GenericFamily::SansSerif),
            "serif" => FontFamilyName::Generic(GenericFamily::Serif),
            "mono" | "monospace" => FontFamilyName::Generic(GenericFamily::Monospace),
            "system-ui" => FontFamilyName::Generic(GenericFamily::SystemUi),
            "emoji" => FontFamilyName::Generic(GenericFamily::Emoji),
            _ => FontFamilyName::named(name).into_owned(),
        })
        .collect();
    for fallback in [GenericFamily::SansSerif, GenericFamily::Emoji] {
        let entry = FontFamilyName::Generic(fallback);
        if !out.contains(&entry) {
            out.push(entry);
        }
    }
    out
}
