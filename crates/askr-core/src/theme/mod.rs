//! Theme configuration model and hex color parsing.
//!
//! Defaults follow a sleek dark translucent overlay inspired by `psst`.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::CoreError;

#[cfg(test)]
mod tests;

/// Straight-alpha RGBA color (`0..=255` per channel).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Alpha channel (`255` = opaque).
    pub a: u8,
}

impl Color {
    /// Construct a color from RGBA channels.
    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Construct an opaque RGB color.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Convert to `[r, g, b, a]`.
    #[must_use]
    pub const fn to_rgba(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

impl FromStr for Color {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        let Some(hex) = trimmed.strip_prefix('#') else {
            return Err(CoreError::InvalidColor {
                input: s.to_owned(),
                reason: "must start with '#'",
            });
        };
        let parse_byte = |slice: &str| {
            u8::from_str_radix(slice, 16).map_err(|_| CoreError::InvalidColor {
                input: s.to_owned(),
                reason: "contains non-hex characters",
            })
        };
        match hex.len() {
            6 => Ok(Self::rgb(
                parse_byte(&hex[0..2])?,
                parse_byte(&hex[2..4])?,
                parse_byte(&hex[4..6])?,
            )),
            8 => Ok(Self::rgba(
                parse_byte(&hex[0..2])?,
                parse_byte(&hex[2..4])?,
                parse_byte(&hex[4..6])?,
                parse_byte(&hex[6..8])?,
            )),
            _ => Err(CoreError::InvalidColor {
                input: s.to_owned(),
                reason: "must be #RRGGBB or #RRGGBBAA",
            }),
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.a == 255 {
            write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            write!(
                f,
                "#{:02x}{:02x}{:02x}{:02x}",
                self.r, self.g, self.b, self.a
            )
        }
    }
}

impl Serialize for Color {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        raw.parse().map_err(serde::de::Error::custom)
    }
}

/// Fully resolved visual theme for the prompt overlay.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    /// Full-screen overlay backdrop color.
    pub backdrop: Color,
    /// Card surface background color.
    pub card_background: Color,
    /// Card border color.
    pub card_border: Color,
    /// Card border stroke width in logical pixels.
    pub card_border_width: f32,
    /// Card corner radius in logical pixels.
    pub card_radius: f32,
    /// Card width in logical pixels.
    pub card_width: f32,
    /// Card horizontal inner padding in logical pixels.
    pub card_padding_x: f32,
    /// Card vertical inner padding in logical pixels.
    pub card_padding_y: f32,
    /// Vertical gap between sections in logical pixels.
    pub section_gap: f32,
    /// Drop shadow color.
    pub shadow_color: Color,
    /// Primary text color.
    pub text: Color,
    /// Secondary/description text color.
    pub description_text: Color,
    /// UI font family description.
    pub font_family: String,
    /// Monospace font family for password fields.
    pub field_font_family: String,
    /// Heading font size in logical pixels.
    pub title_size: f32,
    /// Body/description font size in logical pixels.
    pub body_size: f32,
    /// Input field font size in logical pixels.
    pub field_size: f32,
    /// Lock icon badge background color.
    pub icon_background: Color,
    /// Lock icon glyph color.
    pub icon_color: Color,
    /// Input field background color.
    pub field_background: Color,
    /// Focused input field background color.
    pub field_focus_background: Color,
    /// Input field border color.
    pub field_border: Color,
    /// Focused input field border color.
    pub field_focus_border: Color,
    /// Input placeholder text color.
    pub field_placeholder: Color,
    /// Input text selection highlight color.
    pub field_selection: Color,
    /// Eye reveal icon color.
    pub reveal_color: Color,
    /// Error banner background color.
    pub error_background: Color,
    /// Error banner text color.
    pub error_text: Color,
    /// Info banner background color.
    pub info_background: Color,
    /// Info banner text color.
    pub info_text: Color,
    /// Strength track background color.
    pub strength_track: Color,
    /// Weak password color.
    pub strength_weak: Color,
    /// Medium password color.
    pub strength_medium: Color,
    /// Strong password color.
    pub strength_strong: Color,
    /// Primary action button background.
    pub confirm_background: Color,
    /// Primary action button hover background.
    pub confirm_hover: Color,
    /// Primary action button text.
    pub confirm_text: Color,
    /// Secondary/cancel button background.
    pub cancel_background: Color,
    /// Secondary/cancel button hover background.
    pub cancel_hover: Color,
    /// Secondary/cancel button text.
    pub cancel_text: Color,
    /// Keyboard hint key color.
    pub hint_key: Color,
    /// Keyboard hint label color.
    pub hint_word: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            backdrop: Color::rgba(0x00, 0x00, 0x00, 0x70),
            card_background: Color::rgb(0x12, 0x12, 0x16),
            card_border: Color::rgb(0x26, 0x26, 0x30),
            card_border_width: 1.5,
            card_radius: 16.0,
            card_width: 460.0,
            card_padding_x: 28.0,
            card_padding_y: 26.0,
            section_gap: 18.0,
            shadow_color: Color::rgba(0x00, 0x00, 0x00, 0x88),
            text: Color::rgb(0xf0, 0xf0, 0xf2),
            description_text: Color::rgb(0x9e, 0xa1, 0xab),
            font_family: "NotoSans Nerd Font, Noto Sans, Sans".to_owned(),
            field_font_family: "CaskaydiaCove Nerd Font Mono, DejaVu Sans Mono, Monospace"
                .to_owned(),
            title_size: 22.0,
            body_size: 13.5,
            field_size: 15.0,
            icon_background: Color::rgba(0x52, 0x1c, 0xff, 0xc8),
            icon_color: Color::rgb(0xef, 0xe8, 0xff),
            field_background: Color::rgb(0x0d, 0x0d, 0x10),
            field_focus_background: Color::rgb(0x18, 0x18, 0x1f),
            field_border: Color::rgb(0x27, 0x27, 0x30),
            field_focus_border: Color::rgba(0x7c, 0x52, 0xff, 0xcc),
            field_placeholder: Color::rgb(0x6b, 0x6e, 0x78),
            field_selection: Color::rgba(0x7c, 0x52, 0xff, 0x60),
            reveal_color: Color::rgb(0x88, 0x8b, 0x96),
            error_background: Color::rgba(0xb0, 0x1d, 0x36, 0x38),
            error_text: Color::rgb(0xeb, 0x75, 0x78),
            info_background: Color::rgba(0x2d, 0x5b, 0xff, 0x2a),
            info_text: Color::rgb(0xa3, 0xc1, 0xff),
            strength_track: Color::rgb(0x27, 0x27, 0x30),
            strength_weak: Color::rgb(0xe5, 0x48, 0x4d),
            strength_medium: Color::rgb(0xe6, 0xb3, 0x40),
            strength_strong: Color::rgb(0x5c, 0xc8, 0x6b),
            confirm_background: Color::rgba(0x52, 0x1c, 0xff, 0xc8),
            confirm_hover: Color::rgba(0x63, 0x30, 0xff, 0xe8),
            confirm_text: Color::rgb(0xef, 0xe8, 0xff),
            cancel_background: Color::rgba(0xff, 0xff, 0xff, 0x0c),
            cancel_hover: Color::rgba(0xff, 0xff, 0xff, 0x1a),
            cancel_text: Color::rgb(0xa0, 0xa3, 0xad),
            hint_key: Color::rgb(0xa5, 0xa8, 0xb2),
            hint_word: Color::rgb(0x5a, 0x5d, 0x66),
        }
    }
}

/// Optional TOML overrides loaded from `theme.toml`. Unknown fields are rejected.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeOverrides {
    /// Full-screen overlay backdrop color.
    pub backdrop: Option<Color>,
    /// Card surface background color.
    pub card_background: Option<Color>,
    /// Card border color.
    pub card_border: Option<Color>,
    /// Card border stroke width in logical pixels (`0.0..=16.0`).
    pub card_border_width: Option<f32>,
    /// Card corner radius in logical pixels (`0.0..=48.0`).
    pub card_radius: Option<f32>,
    /// Card width in logical pixels (`280.0..=960.0`).
    pub card_width: Option<f32>,
    /// Card horizontal inner padding (`8.0..=80.0`).
    pub card_padding_x: Option<f32>,
    /// Card vertical inner padding (`8.0..=80.0`).
    pub card_padding_y: Option<f32>,
    /// Section vertical gap (`4.0..=48.0`).
    pub section_gap: Option<f32>,
    /// Drop shadow color.
    pub shadow_color: Option<Color>,
    /// Primary text color.
    pub text: Option<Color>,
    /// Description text color.
    pub description_text: Option<Color>,
    /// UI font family description.
    pub font_family: Option<String>,
    /// Monospace font family for password fields.
    pub field_font_family: Option<String>,
    /// Heading font size (`12.0..=48.0`).
    pub title_size: Option<f32>,
    /// Body font size (`10.0..=32.0`).
    pub body_size: Option<f32>,
    /// Input field font size (`10.0..=32.0`).
    pub field_size: Option<f32>,
    /// Icon badge background color.
    pub icon_background: Option<Color>,
    /// Icon glyph color.
    pub icon_color: Option<Color>,
    /// Input field background color.
    pub field_background: Option<Color>,
    /// Focused input field background color.
    pub field_focus_background: Option<Color>,
    /// Input field border color.
    pub field_border: Option<Color>,
    /// Focused input field border color.
    pub field_focus_border: Option<Color>,
    /// Placeholder text color.
    pub field_placeholder: Option<Color>,
    /// Selection highlight color.
    pub field_selection: Option<Color>,
    /// Reveal eye icon color.
    pub reveal_color: Option<Color>,
    /// Error banner background color.
    pub error_background: Option<Color>,
    /// Error banner text color.
    pub error_text: Option<Color>,
    /// Info banner background color.
    pub info_background: Option<Color>,
    /// Info banner text color.
    pub info_text: Option<Color>,
    /// Strength bar track color.
    pub strength_track: Option<Color>,
    /// Strength weak color.
    pub strength_weak: Option<Color>,
    /// Strength medium color.
    pub strength_medium: Option<Color>,
    /// Strength strong color.
    pub strength_strong: Option<Color>,
    /// Confirm button background color.
    pub confirm_background: Option<Color>,
    /// Confirm button hover color.
    pub confirm_hover: Option<Color>,
    /// Confirm button text color.
    pub confirm_text: Option<Color>,
    /// Cancel button background color.
    pub cancel_background: Option<Color>,
    /// Cancel button hover color.
    pub cancel_hover: Option<Color>,
    /// Cancel button text color.
    pub cancel_text: Option<Color>,
    /// Hint key color.
    pub hint_key: Option<Color>,
    /// Hint label color.
    pub hint_word: Option<Color>,
}

impl Theme {
    /// Merge `overrides` on top of `self` and validate all numeric ranges.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::InvalidThemeValue`] if any numeric dimension is non-finite or out of range.
    pub fn apply_overrides(mut self, overrides: ThemeOverrides) -> Result<Self, CoreError> {
        if let Some(v) = overrides.backdrop {
            self.backdrop = v;
        }
        if let Some(v) = overrides.card_background {
            self.card_background = v;
        }
        if let Some(v) = overrides.card_border {
            self.card_border = v;
        }
        if let Some(v) = overrides.card_border_width {
            self.card_border_width = check_range("card_border_width", v, 0.0, 16.0)?;
        }
        if let Some(v) = overrides.card_radius {
            self.card_radius = check_range("card_radius", v, 0.0, 48.0)?;
        }
        if let Some(v) = overrides.card_width {
            self.card_width = check_range("card_width", v, 280.0, 960.0)?;
        }
        if let Some(v) = overrides.card_padding_x {
            self.card_padding_x = check_range("card_padding_x", v, 8.0, 80.0)?;
        }
        if let Some(v) = overrides.card_padding_y {
            self.card_padding_y = check_range("card_padding_y", v, 8.0, 80.0)?;
        }
        if let Some(v) = overrides.section_gap {
            self.section_gap = check_range("section_gap", v, 4.0, 48.0)?;
        }
        if let Some(v) = overrides.shadow_color {
            self.shadow_color = v;
        }
        if let Some(v) = overrides.text {
            self.text = v;
        }
        if let Some(v) = overrides.description_text {
            self.description_text = v;
        }
        if let Some(v) = overrides.font_family {
            if v.trim().is_empty() {
                return Err(CoreError::InvalidThemeValue {
                    field: "font_family",
                    reason: "must not be empty".into(),
                });
            }
            self.font_family = v;
        }
        if let Some(v) = overrides.field_font_family {
            if v.trim().is_empty() {
                return Err(CoreError::InvalidThemeValue {
                    field: "field_font_family",
                    reason: "must not be empty".into(),
                });
            }
            self.field_font_family = v;
        }
        if let Some(v) = overrides.title_size {
            self.title_size = check_range("title_size", v, 12.0, 48.0)?;
        }
        if let Some(v) = overrides.body_size {
            self.body_size = check_range("body_size", v, 10.0, 32.0)?;
        }
        if let Some(v) = overrides.field_size {
            self.field_size = check_range("field_size", v, 10.0, 32.0)?;
        }
        if let Some(v) = overrides.icon_background {
            self.icon_background = v;
        }
        if let Some(v) = overrides.icon_color {
            self.icon_color = v;
        }
        if let Some(v) = overrides.field_background {
            self.field_background = v;
        }
        if let Some(v) = overrides.field_focus_background {
            self.field_focus_background = v;
        }
        if let Some(v) = overrides.field_border {
            self.field_border = v;
        }
        if let Some(v) = overrides.field_focus_border {
            self.field_focus_border = v;
        }
        if let Some(v) = overrides.field_placeholder {
            self.field_placeholder = v;
        }
        if let Some(v) = overrides.field_selection {
            self.field_selection = v;
        }
        if let Some(v) = overrides.reveal_color {
            self.reveal_color = v;
        }
        if let Some(v) = overrides.error_background {
            self.error_background = v;
        }
        if let Some(v) = overrides.error_text {
            self.error_text = v;
        }
        if let Some(v) = overrides.info_background {
            self.info_background = v;
        }
        if let Some(v) = overrides.info_text {
            self.info_text = v;
        }
        if let Some(v) = overrides.strength_track {
            self.strength_track = v;
        }
        if let Some(v) = overrides.strength_weak {
            self.strength_weak = v;
        }
        if let Some(v) = overrides.strength_medium {
            self.strength_medium = v;
        }
        if let Some(v) = overrides.strength_strong {
            self.strength_strong = v;
        }
        if let Some(v) = overrides.confirm_background {
            self.confirm_background = v;
        }
        if let Some(v) = overrides.confirm_hover {
            self.confirm_hover = v;
        }
        if let Some(v) = overrides.confirm_text {
            self.confirm_text = v;
        }
        if let Some(v) = overrides.cancel_background {
            self.cancel_background = v;
        }
        if let Some(v) = overrides.cancel_hover {
            self.cancel_hover = v;
        }
        if let Some(v) = overrides.cancel_text {
            self.cancel_text = v;
        }
        if let Some(v) = overrides.hint_key {
            self.hint_key = v;
        }
        if let Some(v) = overrides.hint_word {
            self.hint_word = v;
        }
        Ok(self)
    }
}

fn check_range(field: &'static str, value: f32, min: f32, max: f32) -> Result<f32, CoreError> {
    if value.is_finite() && (min..=max).contains(&value) {
        Ok(value)
    } else {
        Err(CoreError::InvalidThemeValue {
            field,
            reason: format!("value {value} must be between {min} and {max}"),
        })
    }
}
