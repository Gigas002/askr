//! Assuan wire format, as spoken between `gpg-agent` and a pinentry: command lines,
//! percent-escaping, `D` data lines and GnuPG error codes.

use zeroize::Zeroizing;

#[cfg(test)]
mod tests;

/// Longest line Assuan allows, in bytes, without its line ending.
pub const MAX_LINE_BYTES: usize = 1000;

/// GnuPG's number for errors that come from a pinentry (`GPG_ERR_SOURCE_PINENTRY`).
const SOURCE_PINENTRY: u32 = 5;

/// `libgpg-error` codes a pinentry reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpgError {
    /// The user did not answer in time.
    Timeout,
    /// No dialog can be shown.
    NoPinEntry,
    /// The user cancelled the operation.
    Canceled,
    /// The user answered "no".
    NotConfirmed,
    /// Unknown `OPTION`.
    UnknownOption,
    /// A line exceeds [`MAX_LINE_BYTES`].
    LineTooLong,
    /// Unknown command.
    UnknownCommand,
    /// Invalid command argument.
    Parameter,
}

impl GpgError {
    /// Error value as sent on the wire: the pinentry error source and the error code.
    #[must_use]
    pub fn value(self) -> u32 {
        let code = match self {
            Self::Timeout => 62,
            Self::NoPinEntry => 85,
            Self::Canceled => 99,
            Self::NotConfirmed => 114,
            Self::UnknownOption => 174,
            Self::LineTooLong => 263,
            Self::UnknownCommand => 275,
            Self::Parameter => 280,
        };
        (SOURCE_PINENTRY << 24) | code
    }

    /// Description as `libgpg-error` words it.
    #[must_use]
    pub fn description(self) -> &'static str {
        match self {
            Self::Timeout => "Timeout",
            Self::NoPinEntry => "No pinentry",
            Self::Canceled => "Operation cancelled",
            Self::NotConfirmed => "Not confirmed",
            Self::UnknownOption => "Unknown option",
            Self::LineTooLong => "Line passed to IPC too long",
            Self::UnknownCommand => "Unknown IPC command",
            Self::Parameter => "IPC parameter error",
        }
    }
}

/// Split a line into its upper-cased command and its argument.
#[must_use]
pub fn split_command(line: &str) -> (String, &str) {
    let line = line.trim_end_matches(['\r', '\n']);
    let (command, argument) = line.split_once([' ', '\t']).unwrap_or((line, ""));
    (command.to_ascii_uppercase(), argument.trim_start())
}

/// Split the argument of `OPTION`: `name`, `name=value`, `name = value` or `name value`,
/// with optional leading dashes.
#[must_use]
pub fn split_option(argument: &str) -> (&str, &str) {
    let argument = argument.trim().trim_start_matches('-');
    let Some(end) = argument.find(|c: char| c == '=' || c.is_ascii_whitespace()) else {
        return (argument, "");
    };
    let (name, rest) = argument.split_at(end);
    let rest = rest.trim_start();
    (name, rest.strip_prefix('=').unwrap_or(rest).trim_start())
}

/// Decode `%XX` escapes. An invalid escape is kept as it is, and bytes that aren't UTF-8 are
/// replaced.
#[must_use]
pub fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(&[high, low]) = bytes.get(i + 1..i + 3)
            && let (Some(high), Some(low)) = (hex_digit(high), hex_digit(low))
        {
            out.push(high << 4 | low);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_digit(digit: u8) -> Option<u8> {
    char::from(digit)
        .to_digit(16)
        .and_then(|d| u8::try_from(d).ok())
}

/// Encode `data` as complete `D` lines, each within [`MAX_LINE_BYTES`]. Empty data has no
/// lines. The buffer is zeroized on drop and never reallocated, so a secret leaves no copy
/// behind.
#[must_use]
pub fn data_lines(data: &[u8]) -> Zeroizing<Vec<u8>> {
    const PREFIX: &[u8] = b"D ";
    // Every byte may become three, and each line holds at least `MAX_LINE_BYTES - 4` of them.
    let escaped = data.len() * 3;
    let lines = escaped / (MAX_LINE_BYTES - 4) + 1;
    let mut out = Zeroizing::new(Vec::with_capacity(escaped + lines * (PREFIX.len() + 1)));
    let mut line_len = 0;
    for &byte in data {
        let escape = matches!(byte, b'%' | b'\r' | b'\n');
        let width = if escape { 3 } else { 1 };
        if line_len + width > MAX_LINE_BYTES {
            out.push(b'\n');
            line_len = 0;
        }
        if line_len == 0 {
            out.extend_from_slice(PREFIX);
            line_len = PREFIX.len();
        }
        match byte {
            b'%' => out.extend_from_slice(b"%25"),
            b'\r' => out.extend_from_slice(b"%0D"),
            b'\n' => out.extend_from_slice(b"%0A"),
            _ => out.push(byte),
        }
        line_len += width;
    }
    if line_len > 0 {
        out.push(b'\n');
    }
    out
}

/// Decode a button label: `_` marks the next letter as an accelerator and is dropped, `__`
/// is a literal underscore.
#[must_use]
pub fn strip_accelerator(label: &str) -> String {
    let mut out = String::with_capacity(label.len());
    let mut chars = label.chars();
    while let Some(c) = chars.next() {
        if c == '_' {
            out.extend(chars.next());
        } else {
            out.push(c);
        }
    }
    out
}
