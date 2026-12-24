//! Visual design tokens for `askr-gui-ui`: box geometry, typography, and colors.

#[cfg(test)]
mod tests;

/// Straight-alpha RGBA color (`[r, g, b, a]`).
pub type Rgba = [u8; 4];

/// Complete visual token set consumed by atoms and molecules.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeTokens {
    /// Full-screen overlay backdrop (`[0, 0, 0, 0]` = transparent).
    pub backdrop: Rgba,
    /// Prompt box background fill.
    pub background: Rgba,
    /// Prompt box border color.
    pub border_color: Rgba,
    /// Prompt box border width in logical px (`0.0` = none).
    pub border_width: f64,
    /// Optional outer outline color drawn outside the border.
    pub outline_color: Rgba,
    /// Outer outline width in logical px (`0.0` = none).
    pub outline_width: f64,
    /// Box corner radius in logical px (`0.0` = sharp corners).
    pub corner_radius: f64,
    /// Preferred box width in logical px.
    pub width: f64,
    /// Horizontal inner padding in logical px.
    pub padding_x: f64,
    /// Vertical inner padding in logical px.
    pub padding_y: f64,
    /// Vertical gap between lines/sections in logical px.
    pub line_gap: f64,
    /// Font family list.
    pub font_family: String,
    /// Body and input font size in logical px.
    pub font_size: f32,
    /// Title font size in logical px.
    pub title_size: f32,
    /// Primary text color.
    pub text: Rgba,
    /// Secondary/muted text color.
    pub muted: Rgba,
    /// Accent color (title, focused elements, active selection).
    pub accent: Rgba,
    /// Prompt label color (e.g. `Password:`).
    pub prompt: Rgba,
    /// Input text / masked characters color.
    pub input: Rgba,
    /// Text caret color.
    pub cursor: Rgba,
    /// Text selection highlight fill.
    pub selection: Rgba,
    /// Error text color.
    pub error: Rgba,
    /// Informational status text color.
    pub info: Rgba,
}

impl Default for ThemeTokens {
    fn default() -> Self {
        Self {
            backdrop: [0x00, 0x00, 0x00, 0x00],
            background: [0x16, 0x19, 0x25, 0xee],
            border_color: [0xc7, 0x4d, 0xed, 0xff],
            border_width: 2.0,
            outline_color: [0x00, 0x00, 0x00, 0x00],
            outline_width: 0.0,
            corner_radius: 12.0,
            width: 460.0,
            padding_x: 20.0,
            padding_y: 16.0,
            line_gap: 8.0,
            font_family: "CaskaydiaCove Nerd Font Mono, DejaVu Sans Mono, Monospace".to_owned(),
            font_size: 14.0,
            title_size: 16.0,
            text: [0xc3, 0xc7, 0xc8, 0xff],
            muted: [0x7a, 0x80, 0x8d, 0xff],
            accent: [0xc7, 0x4d, 0xed, 0xff],
            prompt: [0xf9, 0xdc, 0x5c, 0xff],
            input: [0x00, 0xc1, 0xe4, 0xff],
            cursor: [0xff, 0xff, 0xff, 0xff],
            selection: [0xc7, 0x4d, 0xed, 0x55],
            error: [0xed, 0x25, 0x4e, 0xff],
            info: [0xf9, 0xdc, 0x5c, 0xff],
        }
    }
}
