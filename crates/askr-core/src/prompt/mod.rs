//! Domain prompt specification and outcome types.

use crate::secret::SecretString;

#[cfg(test)]
mod tests;

/// Maximum characters kept in untrusted text fields (heading, description, banners) so a
/// misbehaving D-Bus caller cannot cause unbounded allocation or layout work.
pub const MAX_TEXT_CHARS: usize = 2048;

/// What kind of interaction the prompt dialog performs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptMode {
    /// Collect a password (or echoed input when `masked == false`), optionally with a
    /// confirmation field and strength bar (e.g., creating a new keyring).
    Password {
        /// Whether input characters are masked with bullets.
        masked: bool,
        /// Show a second confirmation input that must match before submitting.
        confirm: bool,
        /// Show the live password strength meter.
        show_strength: bool,
    },
    /// Confirm or cancel an action without collecting a secret.
    Confirm,
    /// Show a message with a single acknowledge button and no cancel button.
    Message,
    /// Wait for an external authentication step (e.g., FIDO2/YubiKey touch) while showing
    /// status text and a Cancel button.
    Waiting,
}

/// An administrative user identity offered by polkit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityOption {
    /// Index in the polkit identity list.
    pub index: usize,
    /// Unix UID.
    pub uid: u32,
    /// Display username.
    pub username: String,
}

/// Everything the UI needs to know about a prompt request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptSpec {
    /// Interaction mode.
    pub mode: PromptMode,
    /// Primary heading (e.g. `"Unlock Keyring"`, `"Authentication required"`).
    pub heading: String,
    /// Optional explanatory body text.
    pub description: Option<String>,
    /// Optional warning or error banner text.
    pub warning: Option<String>,
    /// Informational lines (e.g. PAM info prompts like `"Touch your security key"`).
    pub info_lines: Vec<String>,
    /// Placeholder text inside the primary input field.
    pub placeholder: String,
    /// Placeholder text inside the confirmation field when `confirm == true`.
    pub repeat_placeholder: String,
    /// Label of the primary confirm/unlock/authenticate button.
    pub continue_label: String,
    /// Label of the cancel button.
    pub cancel_label: String,
    /// Optional label of a third "no" button that rejects the question, distinct from
    /// cancelling it. Only shown in [`PromptMode::Confirm`].
    pub reject_label: Option<String>,
    /// Whether the cancel button holds the initial focus in [`PromptMode::Confirm`].
    pub focus_cancel: bool,
    /// Error shown when the confirmation field does not match.
    pub mismatch_message: String,
    /// Optional checkbox label (e.g. `"Automatically unlock this keyring"`).
    pub choice_label: Option<String>,
    /// Initial checked state of the optional checkbox.
    pub initial_choice: bool,
    /// Optional list of selectable identities (polkit multi-user authentication).
    pub identities: Vec<IdentityOption>,
    /// Currently selected identity index within `identities`.
    pub selected_identity: usize,
}

impl PromptSpec {
    /// Create a sensible default password unlock prompt specification.
    #[must_use]
    pub fn unlock(heading: impl Into<String>, description: Option<String>) -> Self {
        Self {
            mode: PromptMode::Password {
                masked: true,
                confirm: false,
                show_strength: false,
            },
            heading: sanitize_single_line(&heading.into()),
            description: description.map(|d| sanitize_text(&d)),
            warning: None,
            info_lines: Vec::new(),
            placeholder: "Password".to_owned(),
            repeat_placeholder: "Confirm password".to_owned(),
            continue_label: "Unlock".to_owned(),
            cancel_label: "Cancel".to_owned(),
            reject_label: None,
            focus_cancel: false,
            mismatch_message: "Passwords do not match.".to_owned(),
            choice_label: None,
            initial_choice: false,
            identities: Vec::new(),
            selected_identity: 0,
        }
    }

    /// Create a new-password prompt specification (confirmation field + strength meter).
    #[must_use]
    pub fn new_password(heading: impl Into<String>, description: Option<String>) -> Self {
        Self {
            mode: PromptMode::Password {
                masked: true,
                confirm: true,
                show_strength: true,
            },
            continue_label: "Create".to_owned(),
            ..Self::unlock(heading, description)
        }
    }

    /// Create a confirm/cancel prompt specification without password fields.
    #[must_use]
    pub fn confirm(heading: impl Into<String>, description: Option<String>) -> Self {
        Self {
            mode: PromptMode::Confirm,
            continue_label: "Continue".to_owned(),
            ..Self::unlock(heading, description)
        }
    }

    /// Create a message prompt specification with a single acknowledge button.
    #[must_use]
    pub fn message(heading: impl Into<String>, description: Option<String>) -> Self {
        Self {
            mode: PromptMode::Message,
            continue_label: "OK".to_owned(),
            ..Self::unlock(heading, description)
        }
    }
}

/// The result of a user prompt interaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptOutcome {
    /// The user submitted a secret (for [`PromptMode::Password`]) or confirmed
    /// ([`PromptMode::Confirm`]).
    Submitted {
        /// Entered secret, if in password mode.
        secret: Option<SecretString>,
        /// Final checkbox state (`false` when no checkbox was shown).
        choice: bool,
    },
    /// The user picked the reject button ([`PromptSpec::reject_label`]).
    Rejected,
    /// The user dismissed/cancelled the prompt, or it was cancelled externally.
    Cancelled,
    /// The user selected a different polkit identity index to authenticate as.
    SwitchIdentity(usize),
}

/// Sanitize untrusted multi-line text: strip ANSI/control characters (keeping `\n`), normalize
/// tabs to spaces, and bound length to [`MAX_TEXT_CHARS`].
#[must_use]
pub fn sanitize_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len().min(MAX_TEXT_CHARS));
    let mut count = 0usize;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if count >= MAX_TEXT_CHARS {
            break;
        }
        // Strip ESC sequences (`\x1b[...<letter>`) so external callers cannot smuggle ANSI codes.
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for next in chars.by_ref() {
                    if next.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        let mapped = match c {
            '\n' => '\n',
            '\t' => ' ',
            ch if ch.is_control() => continue,
            ch => ch,
        };
        out.push(mapped);
        count += 1;
    }
    out.trim().to_owned()
}

/// Sanitize untrusted single-line text: collapses newlines and tabs to spaces and strips
/// control characters.
#[must_use]
pub fn sanitize_single_line(input: &str) -> String {
    sanitize_text(input).replace('\n', " ")
}
