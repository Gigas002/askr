//! Zeroized secret storage and password strength estimation.

use std::fmt;
use zeroize::Zeroizing;

#[cfg(test)]
mod tests;

/// A UTF-8 secret whose memory is zeroized on drop and redacted in `Debug` and `Display`.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretString(Zeroizing<String>);

impl SecretString {
    /// Wrap a string as a zeroized secret.
    pub fn new(value: impl Into<String>) -> Self {
        Self(Zeroizing::new(value.into()))
    }

    /// Borrow the underlying secret string slice.
    #[must_use]
    pub fn expose(&self) -> &str {
        self.0.as_str()
    }

    /// Borrow the underlying secret bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }

    /// Whether the secret is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Length in UTF-8 bytes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl Default for SecretString {
    fn default() -> Self {
        Self::new(String::new())
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretString([REDACTED])")
    }
}

impl fmt::Display for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

/// Estimated strength of a newly chosen password.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PasswordStrength {
    /// Empty password.
    Empty,
    /// Weak password.
    Weak,
    /// Medium-strength password.
    Medium,
    /// Strong password.
    Strong,
}

impl PasswordStrength {
    /// Estimate strength from password characters (length and character-class diversity).
    #[must_use]
    pub fn estimate(password: &str) -> Self {
        let chars = password.chars().count();
        if chars == 0 {
            return Self::Empty;
        }
        let mut classes = 0u8;
        if password.chars().any(|c| c.is_ascii_lowercase()) {
            classes += 1;
        }
        if password.chars().any(|c| c.is_ascii_uppercase()) {
            classes += 1;
        }
        if password.chars().any(|c| c.is_ascii_digit()) {
            classes += 1;
        }
        if password
            .chars()
            .any(|c| !c.is_ascii_alphanumeric() && !c.is_control())
        {
            classes += 1;
        }

        let score = (chars / 4).min(4) + usize::from(classes);
        match score {
            0..=3 => Self::Weak,
            4..=5 => Self::Medium,
            _ => Self::Strong,
        }
    }

    /// Normalized fill ratio (`0.0..=1.0`) for UI progress bars.
    #[must_use]
    pub fn ratio(self) -> f32 {
        match self {
            Self::Empty => 0.0,
            Self::Weak => 0.33,
            Self::Medium => 0.66,
            Self::Strong => 1.0,
        }
    }

    /// Numeric GCR `password-strength` score (`0` = empty, `1` = weak, `2` = medium, `3` = strong).
    #[must_use]
    pub fn gcr_score(self) -> i32 {
        match self {
            Self::Empty => 0,
            Self::Weak => 1,
            Self::Medium => 2,
            Self::Strong => 3,
        }
    }
}
