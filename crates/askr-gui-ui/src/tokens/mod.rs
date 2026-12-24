//! Visual design tokens for `askr-gui-ui`: palette, typography, radii, and spacing.

#[cfg(test)]
mod tests;

/// Straight-alpha RGBA color (`[r, g, b, a]`).
pub type Rgba = [u8; 4];

/// Complete visual token set consumed by atoms and molecules.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeTokens {
    /// Translucent overlay backdrop.
    pub backdrop: Rgba,
    /// Card surface background.
    pub card_background: Rgba,
    /// Card border color.
    pub card_border: Rgba,
    /// Card border width in logical px.
    pub card_border_width: f64,
    /// Card corner radius in logical px.
    pub card_radius: f64,
    /// Preferred card width in logical px.
    pub card_width: f64,
    /// Card horizontal inner padding in logical px.
    pub card_padding_x: f64,
    /// Card vertical inner padding in logical px.
    pub card_padding_y: f64,
    /// Vertical gap between card sections in logical px.
    pub section_gap: f64,
    /// Drop shadow tint.
    pub shadow_color: Rgba,
    /// Primary text color.
    pub text: Rgba,
    /// Secondary/description text color.
    pub description_text: Rgba,
    /// Primary UI font family list.
    pub font_family: String,
    /// Monospace font family list for password fields.
    pub field_font_family: String,
    /// Title font size in logical px.
    pub title_size: f32,
    /// Body text font size in logical px.
    pub body_size: f32,
    /// Input field text font size in logical px.
    pub field_size: f32,
    /// Lock icon badge fill.
    pub icon_background: Rgba,
    /// Lock icon foreground.
    pub icon_color: Rgba,
    /// Input field background.
    pub field_background: Rgba,
    /// Focused input field background.
    pub field_focus_background: Rgba,
    /// Input field border.
    pub field_border: Rgba,
    /// Focused input field border.
    pub field_focus_border: Rgba,
    /// Input placeholder text color.
    pub field_placeholder: Rgba,
    /// Input selection highlight color.
    pub field_selection: Rgba,
    /// Inline reveal eye icon color.
    pub reveal_color: Rgba,
    /// Error banner background.
    pub error_background: Rgba,
    /// Error banner text.
    pub error_text: Rgba,
    /// Info banner background.
    pub info_background: Rgba,
    /// Info banner text.
    pub info_text: Rgba,
    /// Strength meter empty track color.
    pub strength_track: Rgba,
    /// Strength meter weak color.
    pub strength_weak: Rgba,
    /// Strength meter medium color.
    pub strength_medium: Rgba,
    /// Strength meter strong color.
    pub strength_strong: Rgba,
    /// Primary button background.
    pub confirm_background: Rgba,
    /// Primary button hover background.
    pub confirm_hover: Rgba,
    /// Primary button text.
    pub confirm_text: Rgba,
    /// Cancel button background.
    pub cancel_background: Rgba,
    /// Cancel button hover background.
    pub cancel_hover: Rgba,
    /// Cancel button text.
    pub cancel_text: Rgba,
    /// Footer keycap hint color.
    pub hint_key: Rgba,
    /// Footer hint action label color.
    pub hint_word: Rgba,
}

impl Default for ThemeTokens {
    fn default() -> Self {
        Self {
            backdrop: [0x00, 0x00, 0x00, 0x70],
            card_background: [0x12, 0x12, 0x16, 0xff],
            card_border: [0x26, 0x26, 0x30, 0xff],
            card_border_width: 1.5,
            card_radius: 16.0,
            card_width: 460.0,
            card_padding_x: 28.0,
            card_padding_y: 26.0,
            section_gap: 18.0,
            shadow_color: [0x00, 0x00, 0x00, 0x88],
            text: [0xf0, 0xf0, 0xf2, 0xff],
            description_text: [0x9e, 0xa1, 0xab, 0xff],
            font_family: "NotoSans Nerd Font, Noto Sans, Sans".to_owned(),
            field_font_family: "CaskaydiaCove Nerd Font Mono, DejaVu Sans Mono, Monospace"
                .to_owned(),
            title_size: 22.0,
            body_size: 13.5,
            field_size: 15.0,
            icon_background: [0x52, 0x1c, 0xff, 0xc8],
            icon_color: [0xef, 0xe8, 0xff, 0xff],
            field_background: [0x0d, 0x0d, 0x10, 0xff],
            field_focus_background: [0x18, 0x18, 0x1f, 0xff],
            field_border: [0x27, 0x27, 0x30, 0xff],
            field_focus_border: [0x7c, 0x52, 0xff, 0xcc],
            field_placeholder: [0x6b, 0x6e, 0x78, 0xff],
            field_selection: [0x7c, 0x52, 0xff, 0x60],
            reveal_color: [0x88, 0x8b, 0x96, 0xff],
            error_background: [0xb0, 0x1d, 0x36, 0x38],
            error_text: [0xeb, 0x75, 0x78, 0xff],
            info_background: [0x2d, 0x5b, 0xff, 0x2a],
            info_text: [0xa3, 0xc1, 0xff, 0xff],
            strength_track: [0x27, 0x27, 0x30, 0xff],
            strength_weak: [0xe5, 0x48, 0x4d, 0xff],
            strength_medium: [0xe6, 0xb3, 0x40, 0xff],
            strength_strong: [0x5c, 0xc8, 0x6b, 0xff],
            confirm_background: [0x52, 0x1c, 0xff, 0xc8],
            confirm_hover: [0x63, 0x30, 0xff, 0xe8],
            confirm_text: [0xef, 0xe8, 0xff, 0xff],
            cancel_background: [0xff, 0xff, 0xff, 0x0c],
            cancel_hover: [0xff, 0xff, 0xff, 0x1a],
            cancel_text: [0xa0, 0xa3, 0xad, 0xff],
            hint_key: [0xa5, 0xa8, 0xb2, 0xff],
            hint_word: [0x5a, 0x5d, 0x66, 0xff],
        }
    }
}
