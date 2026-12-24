//! Theme configuration model and hex color parsing.
//!
//! Minimalist `tofi-rs`/`abar`-style defaults: flat dark translucent box, crisp border,
//! monospace text, zero icons or shadows.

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
    /// Full-screen overlay backdrop color (`#00000000` for transparent).
    pub backdrop: Color,
    /// Prompt box background color.
    pub background: Color,
    /// Prompt box border color.
    pub border_color: Color,
    /// Prompt box border width in logical pixels (`0.0` = no border).
    pub border_width: f32,
    /// Optional outer outline color drawn around the border.
    pub outline_color: Color,
    /// Outer outline width in logical pixels (`0.0` = no outline).
    pub outline_width: f32,
    /// Box corner radius in logical pixels (`0.0` = sharp corners).
    pub corner_radius: f32,
    /// Preferred box width in logical pixels.
    pub width: f32,
    /// Horizontal inner padding in logical pixels.
    pub padding_x: f32,
    /// Vertical inner padding in logical pixels.
    pub padding_y: f32,
    /// Vertical gap between lines/sections in logical pixels.
    pub line_gap: f32,
    /// Monospace or UI font family list.
    pub font_family: String,
    /// Body and input font size in logical pixels.
    pub font_size: f32,
    /// Heading font size in logical pixels.
    pub title_size: f32,
    /// Primary text color.
    pub text: Color,
    /// Muted/secondary text color.
    pub muted: Color,
    /// Accent color (title, focused controls, active selection).
    pub accent: Color,
    /// Prompt label color (e.g. `Password:`).
    pub prompt: Color,
    /// Typed input / masked characters color.
    pub input: Color,
    /// Text caret color.
    pub cursor: Color,
    /// Text selection highlight fill color.
    pub selection: Color,
    /// Error / mismatch text color.
    pub error: Color,
    /// Informational status text color.
    pub info: Color,
    /// Masking string drawn per secret character (`""` hides length completely).
    pub hidden_char: String,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            backdrop: Color::rgba(0x00, 0x00, 0x00, 0x00),
            background: Color::rgba(0x16, 0x19, 0x25, 0xee),
            border_color: Color::rgb(0xc7, 0x4d, 0xed),
            border_width: 2.0,
            outline_color: Color::rgba(0x00, 0x00, 0x00, 0x00),
            outline_width: 0.0,
            corner_radius: 12.0,
            width: 460.0,
            padding_x: 20.0,
            padding_y: 16.0,
            line_gap: 8.0,
            font_family: "CaskaydiaCove Nerd Font Mono, DejaVu Sans Mono, Monospace".to_owned(),
            font_size: 14.0,
            title_size: 16.0,
            text: Color::rgb(0xc3, 0xc7, 0xc8),
            muted: Color::rgb(0x7a, 0x80, 0x8d),
            accent: Color::rgb(0xc7, 0x4d, 0xed),
            prompt: Color::rgb(0xf9, 0xdc, 0x5c),
            input: Color::rgb(0x00, 0xc1, 0xe4),
            cursor: Color::rgb(0xff, 0xff, 0xff),
            selection: Color::rgba(0xc7, 0x4d, 0xed, 0x55),
            error: Color::rgb(0xed, 0x25, 0x4e),
            info: Color::rgb(0xf9, 0xdc, 0x5c),
            hidden_char: "*".to_owned(),
        }
    }
}

/// Optional TOML overrides loaded from `theme.toml`. Unknown fields are rejected.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeOverrides {
    /// Full-screen overlay backdrop color (`#00000000` for transparent).
    pub backdrop: Option<Color>,
    /// Prompt box background color.
    pub background: Option<Color>,
    /// Prompt box border color.
    pub border_color: Option<Color>,
    /// Prompt box border width (`0.0..=16.0`).
    pub border_width: Option<f32>,
    /// Optional outer outline color.
    pub outline_color: Option<Color>,
    /// Outer outline width (`0.0..=16.0`).
    pub outline_width: Option<f32>,
    /// Box corner radius (`0.0..=48.0`).
    pub corner_radius: Option<f32>,
    /// Box width (`240.0..=960.0`).
    pub width: Option<f32>,
    /// Horizontal inner padding (`4.0..=80.0`).
    pub padding_x: Option<f32>,
    /// Vertical inner padding (`4.0..=80.0`).
    pub padding_y: Option<f32>,
    /// Vertical line gap (`0.0..=32.0`).
    pub line_gap: Option<f32>,
    /// Font family list.
    pub font_family: Option<String>,
    /// Body and input font size (`8.0..=36.0`).
    pub font_size: Option<f32>,
    /// Heading font size (`10.0..=48.0`).
    pub title_size: Option<f32>,
    /// Primary text color.
    pub text: Option<Color>,
    /// Muted text color.
    pub muted: Option<Color>,
    /// Accent color.
    pub accent: Option<Color>,
    /// Prompt label color.
    pub prompt: Option<Color>,
    /// Typed input text color.
    pub input: Option<Color>,
    /// Caret color.
    pub cursor: Option<Color>,
    /// Selection highlight fill color.
    pub selection: Option<Color>,
    /// Error text color.
    pub error: Option<Color>,
    /// Info text color.
    pub info: Option<Color>,
    /// Masking character(s) shown per secret character (at most 4 chars; `""` = invisible).
    pub hidden_char: Option<String>,
}

impl Theme {
    /// Merge `overrides` on top of `self` and validate all numeric ranges.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::InvalidThemeValue`] if any dimension is non-finite or out of range,
    /// `font_family` is blank, or `hidden_char` is longer than 4 characters.
    pub fn apply_overrides(mut self, overrides: ThemeOverrides) -> Result<Self, CoreError> {
        if let Some(v) = overrides.backdrop {
            self.backdrop = v;
        }
        if let Some(v) = overrides.background {
            self.background = v;
        }
        if let Some(v) = overrides.border_color {
            self.border_color = v;
        }
        if let Some(v) = overrides.border_width {
            self.border_width = check_range("border_width", v, 0.0, 16.0)?;
        }
        if let Some(v) = overrides.outline_color {
            self.outline_color = v;
        }
        if let Some(v) = overrides.outline_width {
            self.outline_width = check_range("outline_width", v, 0.0, 16.0)?;
        }
        if let Some(v) = overrides.corner_radius {
            self.corner_radius = check_range("corner_radius", v, 0.0, 48.0)?;
        }
        if let Some(v) = overrides.width {
            self.width = check_range("width", v, 240.0, 960.0)?;
        }
        if let Some(v) = overrides.padding_x {
            self.padding_x = check_range("padding_x", v, 4.0, 80.0)?;
        }
        if let Some(v) = overrides.padding_y {
            self.padding_y = check_range("padding_y", v, 4.0, 80.0)?;
        }
        if let Some(v) = overrides.line_gap {
            self.line_gap = check_range("line_gap", v, 0.0, 32.0)?;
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
        if let Some(v) = overrides.font_size {
            self.font_size = check_range("font_size", v, 8.0, 36.0)?;
        }
        if let Some(v) = overrides.title_size {
            self.title_size = check_range("title_size", v, 10.0, 48.0)?;
        }
        if let Some(v) = overrides.text {
            self.text = v;
        }
        if let Some(v) = overrides.muted {
            self.muted = v;
        }
        if let Some(v) = overrides.accent {
            self.accent = v;
        }
        if let Some(v) = overrides.prompt {
            self.prompt = v;
        }
        if let Some(v) = overrides.input {
            self.input = v;
        }
        if let Some(v) = overrides.cursor {
            self.cursor = v;
        }
        if let Some(v) = overrides.selection {
            self.selection = v;
        }
        if let Some(v) = overrides.error {
            self.error = v;
        }
        if let Some(v) = overrides.info {
            self.info = v;
        }
        if let Some(v) = overrides.hidden_char {
            if v.chars().count() > 4 || v.chars().any(char::is_control) {
                return Err(CoreError::InvalidThemeValue {
                    field: "hidden_char",
                    reason: "must be at most 4 printable characters".into(),
                });
            }
            self.hidden_char = v;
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
