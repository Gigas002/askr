//! Pure Elm-like interactive dialog state machine and view model.
//!
//! No IO, no Wayland, no pixels: takes [`DialogEvent`], updates [`DialogState`], emits
//! [`DialogCommand`], and projects a plain [`DialogViewModel`] for rendering.

use zeroize::Zeroize;

use crate::prompt::{
    IdentityOption, PromptMode, PromptOutcome, PromptSpec, sanitize_single_line, sanitize_text,
};
use crate::secret::{PasswordStrength, SecretString};

#[cfg(test)]
mod tests;

/// Maximum password length accepted in an input buffer (guards against runaway paste).
pub const MAX_SECRET_CHARS: usize = 1024;

/// Which interactive control currently holds keyboard focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusTarget {
    /// Primary password/response field.
    PrimaryField,
    /// Password confirmation field.
    ConfirmField,
    /// Optional boolean choice checkbox.
    Choice,
    /// Optional reject ("no") button.
    RejectButton,
    /// Cancel button.
    CancelButton,
    /// Primary submit/confirm button.
    ConfirmButton,
}

/// Interactive region reported by pointer hit-testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitTarget {
    /// Primary input field.
    PrimaryField,
    /// Confirmation input field.
    ConfirmField,
    /// Optional checkbox row.
    Choice,
    /// Identity selector entry at `index`.
    IdentityOption(usize),
    /// Optional reject ("no") action.
    RejectButton,
    /// Cancel action.
    CancelButton,
    /// Primary confirm/unlock/authenticate action.
    ConfirmButton,
    /// Overlay area outside the box.
    Backdrop,
}

/// Modifier key flags accompanying a key press.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// Control key held.
    pub ctrl: bool,
    /// Shift key held.
    pub shift: bool,
    /// Alt key held.
    pub alt: bool,
}

/// Logical key event fed into [`DialogState::handle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCode {
    /// Printable character.
    Char(char),
    /// Backspace.
    Backspace,
    /// Forward delete.
    Delete,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Home key.
    Home,
    /// End key.
    End,
    /// Tab key.
    Tab,
    /// Return / Enter key.
    Enter,
    /// Escape key.
    Escape,
    /// Space bar.
    Space,
}

/// Input event delivered to the dialog state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogEvent {
    /// A key press.
    Key {
        /// Logical key.
        code: KeyCode,
        /// Active modifiers.
        modifiers: Modifiers,
    },
    /// Text pasted from the clipboard.
    Paste(String),
    /// Pointer hovered over `target` (`None` if not over an interactive zone).
    PointerMove(Option<HitTarget>),
    /// Primary pointer button pressed on `target`.
    PointerDown(Option<HitTarget>),
    /// Primary pointer button released on `target`.
    PointerUp(Option<HitTarget>),
    /// External cancellation (D-Bus `StopPrompting` / `CancelAuthentication` / watchdog).
    CancelExternal,
}

/// Command emitted by [`DialogState::handle`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogCommand {
    /// Nothing changed; no redraw needed.
    None,
    /// Visual state changed; repaint the surface.
    Redraw,
    /// Dialog completed with an outcome (submit, cancel, or identity switch).
    Complete(PromptOutcome),
}

/// Plain text-field view model projected from an input buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldViewModel {
    /// Visible text (either masked characters or plaintext when revealed/echoed).
    pub display_text: String,
    /// Prompt label shown before the field (e.g. `"Password"`).
    pub label: String,
    /// Cursor position in characters (`0..=display_text.chars().count()`).
    pub cursor: usize,
    /// Whether the entire field text is currently selected.
    pub all_selected: bool,
    /// Whether this field currently has keyboard focus.
    pub focused: bool,
}

/// Pure view model describing everything the renderer draws for one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct DialogViewModel {
    /// Heading line.
    pub heading: String,
    /// Optional description paragraph.
    pub description: Option<String>,
    /// Informational PAM lines.
    pub info_lines: Vec<String>,
    /// Warning or error line (includes confirm mismatch message when active).
    pub error_banner: Option<String>,
    /// Primary password/input field, if active.
    pub primary_field: Option<FieldViewModel>,
    /// Optional confirmation field (for new keyring password).
    pub confirm_field: Option<FieldViewModel>,
    /// Optional password strength classification.
    pub strength: Option<PasswordStrength>,
    /// Optional checkbox (`(label, checked, focused)`).
    pub choice: Option<(String, bool, bool)>,
    /// Selectable identities (shown when more than one identity is present).
    pub identities: Vec<IdentityOption>,
    /// Selected identity index.
    pub selected_identity: usize,
    /// Reject action label, if the prompt offers one.
    pub reject_label: Option<String>,
    /// Whether reject currently has keyboard focus.
    pub reject_focused: bool,
    /// Cancel action label (`None` in [`PromptMode::Message`]).
    pub cancel_label: Option<String>,
    /// Whether cancel currently has keyboard focus.
    pub cancel_focused: bool,
    /// Confirm action label (`None` in [`PromptMode::Waiting`]).
    pub confirm_label: Option<String>,
    /// Whether confirm currently has keyboard focus.
    pub confirm_focused: bool,
    /// Currently hovered hit target.
    pub hovered: Option<HitTarget>,
    /// Currently pressed hit target.
    pub pressed: Option<HitTarget>,
}

/// Zeroized editable character buffer for a password field.
#[derive(Default)]
struct SecretBuffer {
    chars: Vec<char>,
    cursor: usize,
    all_selected: bool,
}

impl Drop for SecretBuffer {
    fn drop(&mut self) {
        self.clear();
    }
}

impl SecretBuffer {
    fn clear(&mut self) {
        for c in &mut self.chars {
            let mut code = *c as u32;
            code.zeroize();
            *c = '\0';
        }
        self.chars.clear();
        self.cursor = 0;
        self.all_selected = false;
    }

    fn insert_char(&mut self, c: char) -> bool {
        if c.is_control() {
            return false;
        }
        if self.all_selected {
            self.clear();
        }
        if self.chars.len() >= MAX_SECRET_CHARS {
            return false;
        }
        self.chars.insert(self.cursor, c);
        self.cursor += 1;
        true
    }

    fn insert_str(&mut self, text: &str) -> bool {
        let mut changed = false;
        for c in text.chars() {
            if c == '\n' || c == '\r' {
                break;
            }
            if self.insert_char(c) {
                changed = true;
            }
        }
        changed
    }

    fn backspace(&mut self) -> bool {
        if self.all_selected {
            let had = !self.chars.is_empty();
            self.clear();
            return had;
        }
        if self.cursor == 0 {
            return false;
        }
        self.cursor -= 1;
        self.chars.remove(self.cursor);
        true
    }

    fn delete_forward(&mut self) -> bool {
        if self.all_selected {
            let had = !self.chars.is_empty();
            self.clear();
            return had;
        }
        if self.cursor >= self.chars.len() {
            return false;
        }
        self.chars.remove(self.cursor);
        true
    }

    fn delete_word_back(&mut self) -> bool {
        if self.all_selected {
            let had = !self.chars.is_empty();
            self.clear();
            return had;
        }
        if self.cursor == 0 {
            return false;
        }
        while self.cursor > 0 && self.chars[self.cursor - 1].is_whitespace() {
            self.cursor -= 1;
            self.chars.remove(self.cursor);
        }
        while self.cursor > 0 && !self.chars[self.cursor - 1].is_whitespace() {
            self.cursor -= 1;
            self.chars.remove(self.cursor);
        }
        true
    }

    fn move_left(&mut self) -> bool {
        self.all_selected = false;
        if self.cursor > 0 {
            self.cursor -= 1;
            true
        } else {
            false
        }
    }

    fn move_right(&mut self) -> bool {
        self.all_selected = false;
        if self.cursor < self.chars.len() {
            self.cursor += 1;
            true
        } else {
            false
        }
    }

    fn move_home(&mut self) -> bool {
        self.all_selected = false;
        if self.cursor != 0 {
            self.cursor = 0;
            true
        } else {
            false
        }
    }

    fn move_end(&mut self) -> bool {
        self.all_selected = false;
        if self.cursor != self.chars.len() {
            self.cursor = self.chars.len();
            true
        } else {
            false
        }
    }

    fn select_all(&mut self) -> bool {
        if self.chars.is_empty() || self.all_selected {
            return false;
        }
        self.all_selected = true;
        self.cursor = self.chars.len();
        true
    }

    fn as_secret_string(&self) -> SecretString {
        let s: String = self.chars.iter().collect();
        SecretString::new(s)
    }

    fn take_secret(&mut self) -> SecretString {
        let secret = self.as_secret_string();
        self.clear();
        secret
    }

    fn matches(&self, other: &Self) -> bool {
        self.chars == other.chars
    }

    fn display_text(&self, masked: bool, hidden_char: &str) -> (String, usize) {
        if masked {
            let text = hidden_char.repeat(self.chars.len());
            let cursor = self.cursor * hidden_char.chars().count();
            (text, cursor)
        } else {
            (self.chars.iter().collect(), self.cursor)
        }
    }
}

/// Pure interactive state for an open prompt dialog.
pub struct DialogState {
    spec: PromptSpec,
    primary: SecretBuffer,
    confirm: SecretBuffer,
    reveal: bool,
    choice: bool,
    focus: FocusTarget,
    hovered: Option<HitTarget>,
    pressed: Option<HitTarget>,
    mismatch: bool,
}

impl DialogState {
    /// Create a fresh dialog state from a [`PromptSpec`].
    #[must_use]
    pub fn new(spec: PromptSpec) -> Self {
        let focus = match spec.mode {
            PromptMode::Password { .. } => FocusTarget::PrimaryField,
            PromptMode::Confirm if spec.focus_cancel => FocusTarget::CancelButton,
            PromptMode::Confirm | PromptMode::Message => FocusTarget::ConfirmButton,
            PromptMode::Waiting => FocusTarget::CancelButton,
        };
        let choice = spec.initial_choice;
        Self {
            spec,
            primary: SecretBuffer::default(),
            confirm: SecretBuffer::default(),
            reveal: false,
            choice,
            focus,
            hovered: None,
            pressed: None,
            mismatch: false,
        }
    }

    /// Update the dialog with a new PAM informational message (polkit conversation).
    pub fn push_info(&mut self, text: &str) {
        let clean = sanitize_text(text);
        if !clean.is_empty() {
            self.spec.info_lines.push(clean);
        }
    }

    /// Update the dialog with a PAM error banner (polkit conversation).
    pub fn set_error(&mut self, text: &str) {
        let clean = sanitize_text(text);
        self.spec.warning = (!clean.is_empty()).then_some(clean);
    }

    /// Transition into an active PAM prompt request (polkit conversation).
    pub fn set_pam_request(&mut self, echo_on: bool, prompt_label: &str) {
        self.primary.clear();
        self.confirm.clear();
        self.reveal = echo_on;
        self.mismatch = false;
        let label = sanitize_single_line(prompt_label);
        self.spec.placeholder = if label.is_empty() {
            "Password".to_owned()
        } else {
            label.trim_end_matches(':').trim().to_owned()
        };
        self.spec.mode = PromptMode::Password {
            masked: !echo_on,
            confirm: false,
            show_strength: false,
        };
        self.focus = FocusTarget::PrimaryField;
    }

    /// Transition into a waiting state (after submitting a PAM response, waiting for result
    /// or hardware-key touch).
    pub fn set_waiting(&mut self) {
        self.primary.clear();
        self.confirm.clear();
        self.spec.mode = PromptMode::Waiting;
        self.focus = FocusTarget::CancelButton;
    }

    /// Update the selected identity index (after a polkit identity switch).
    pub fn set_selected_identity(&mut self, index: usize) {
        if index < self.spec.identities.len() {
            self.spec.selected_identity = index;
        }
    }

    /// Return the current focus target.
    #[must_use]
    pub fn focus(&self) -> FocusTarget {
        self.focus
    }

    /// Process one [`DialogEvent`] and return the resulting [`DialogCommand`].
    pub fn handle(&mut self, event: DialogEvent) -> DialogCommand {
        match event {
            DialogEvent::CancelExternal => {
                self.primary.clear();
                self.confirm.clear();
                DialogCommand::Complete(PromptOutcome::Cancelled)
            }
            DialogEvent::Key { code, modifiers } => self.handle_key(code, modifiers),
            DialogEvent::Paste(text) => self.handle_paste(&text),
            DialogEvent::PointerMove(target) => {
                if self.hovered != target {
                    self.hovered = target;
                    DialogCommand::Redraw
                } else {
                    DialogCommand::None
                }
            }
            DialogEvent::PointerDown(target) => self.handle_pointer_down(target),
            DialogEvent::PointerUp(target) => self.handle_pointer_up(target),
        }
    }

    fn handle_key(&mut self, code: KeyCode, modifiers: Modifiers) -> DialogCommand {
        match code {
            KeyCode::Escape => {
                self.primary.clear();
                self.confirm.clear();
                return DialogCommand::Complete(PromptOutcome::Cancelled);
            }
            KeyCode::Tab => {
                self.step_focus(if modifiers.shift { -1 } else { 1 });
                return DialogCommand::Redraw;
            }
            KeyCode::Enter => return self.activate_enter(),
            KeyCode::Space if self.focus == FocusTarget::Choice => {
                self.choice = !self.choice;
                return DialogCommand::Redraw;
            }
            KeyCode::Space if self.focus == FocusTarget::RejectButton => {
                return DialogCommand::Complete(PromptOutcome::Rejected);
            }
            KeyCode::Space if self.focus == FocusTarget::CancelButton => {
                self.primary.clear();
                self.confirm.clear();
                return DialogCommand::Complete(PromptOutcome::Cancelled);
            }
            KeyCode::Space if self.focus == FocusTarget::ConfirmButton => {
                return self.submit();
            }
            KeyCode::Char('r' | 'R')
                if modifiers.ctrl
                    && matches!(self.spec.mode, PromptMode::Password { masked: true, .. }) =>
            {
                self.reveal = !self.reveal;
                return DialogCommand::Redraw;
            }
            _ => {}
        }

        if let Some(buf) = self.active_buffer_mut() {
            let changed = match code {
                KeyCode::Char('a') | KeyCode::Char('A') if modifiers.ctrl => buf.select_all(),
                KeyCode::Char('u') | KeyCode::Char('U') if modifiers.ctrl => {
                    let had = !buf.chars.is_empty();
                    buf.clear();
                    had
                }
                KeyCode::Char('w') | KeyCode::Char('W') if modifiers.ctrl => buf.delete_word_back(),
                KeyCode::Char(c) if !modifiers.ctrl && !modifiers.alt => buf.insert_char(c),
                KeyCode::Space if !modifiers.ctrl && !modifiers.alt => buf.insert_char(' '),
                KeyCode::Backspace => buf.backspace(),
                KeyCode::Delete => buf.delete_forward(),
                KeyCode::Left => buf.move_left(),
                KeyCode::Right => buf.move_right(),
                KeyCode::Home => buf.move_home(),
                KeyCode::End => buf.move_end(),
                _ => false,
            };
            if changed {
                self.mismatch = false;
                DialogCommand::Redraw
            } else {
                DialogCommand::None
            }
        } else {
            DialogCommand::None
        }
    }

    fn handle_paste(&mut self, text: &str) -> DialogCommand {
        if let Some(buf) = self.active_buffer_mut()
            && buf.insert_str(text)
        {
            self.mismatch = false;
            return DialogCommand::Redraw;
        }
        DialogCommand::None
    }

    fn handle_pointer_down(&mut self, target: Option<HitTarget>) -> DialogCommand {
        self.pressed = target;
        match target {
            Some(HitTarget::PrimaryField) => {
                self.focus = FocusTarget::PrimaryField;
                DialogCommand::Redraw
            }
            Some(HitTarget::ConfirmField) => {
                self.focus = FocusTarget::ConfirmField;
                DialogCommand::Redraw
            }
            Some(HitTarget::Choice) => {
                self.focus = FocusTarget::Choice;
                self.choice = !self.choice;
                DialogCommand::Redraw
            }
            Some(HitTarget::IdentityOption(idx)) => {
                if idx < self.spec.identities.len() && idx != self.spec.selected_identity {
                    self.spec.selected_identity = idx;
                    self.primary.clear();
                    self.confirm.clear();
                    self.spec.warning = None;
                    DialogCommand::Complete(PromptOutcome::SwitchIdentity(idx))
                } else {
                    DialogCommand::None
                }
            }
            Some(HitTarget::RejectButton | HitTarget::CancelButton | HitTarget::ConfirmButton) => {
                DialogCommand::Redraw
            }
            Some(HitTarget::Backdrop) | None => DialogCommand::None,
        }
    }

    fn handle_pointer_up(&mut self, target: Option<HitTarget>) -> DialogCommand {
        let was_pressed = self.pressed.take();
        match (was_pressed, target) {
            (Some(HitTarget::CancelButton), Some(HitTarget::CancelButton)) => {
                self.primary.clear();
                self.confirm.clear();
                DialogCommand::Complete(PromptOutcome::Cancelled)
            }
            (Some(HitTarget::RejectButton), Some(HitTarget::RejectButton)) => {
                DialogCommand::Complete(PromptOutcome::Rejected)
            }
            (Some(HitTarget::ConfirmButton), Some(HitTarget::ConfirmButton)) => self.submit(),
            (Some(_), _) => DialogCommand::Redraw,
            (None, _) => DialogCommand::None,
        }
    }

    fn activate_enter(&mut self) -> DialogCommand {
        match self.focus {
            FocusTarget::RejectButton => DialogCommand::Complete(PromptOutcome::Rejected),
            FocusTarget::CancelButton => {
                self.primary.clear();
                self.confirm.clear();
                DialogCommand::Complete(PromptOutcome::Cancelled)
            }
            FocusTarget::PrimaryField
                if self.has_confirm_field() && self.confirm.chars.is_empty() =>
            {
                self.focus = FocusTarget::ConfirmField;
                DialogCommand::Redraw
            }
            _ => self.submit(),
        }
    }

    fn submit(&mut self) -> DialogCommand {
        match self.spec.mode {
            PromptMode::Password { confirm, .. } => {
                if confirm && !self.primary.matches(&self.confirm) {
                    self.mismatch = true;
                    return DialogCommand::Redraw;
                }
                let secret = self.primary.take_secret();
                self.confirm.clear();
                DialogCommand::Complete(PromptOutcome::Submitted {
                    secret: Some(secret),
                    choice: self.choice,
                })
            }
            PromptMode::Confirm | PromptMode::Message => {
                DialogCommand::Complete(PromptOutcome::Submitted {
                    secret: None,
                    choice: self.choice,
                })
            }
            PromptMode::Waiting => DialogCommand::None,
        }
    }

    fn has_confirm_field(&self) -> bool {
        matches!(self.spec.mode, PromptMode::Password { confirm: true, .. })
    }

    fn reject_label(&self) -> Option<&String> {
        self.spec
            .reject_label
            .as_ref()
            .filter(|_| self.spec.mode == PromptMode::Confirm)
    }

    fn active_buffer_mut(&mut self) -> Option<&mut SecretBuffer> {
        match self.focus {
            FocusTarget::PrimaryField if matches!(self.spec.mode, PromptMode::Password { .. }) => {
                Some(&mut self.primary)
            }
            FocusTarget::ConfirmField if self.has_confirm_field() => Some(&mut self.confirm),
            _ => None,
        }
    }

    fn focus_ring(&self) -> Vec<FocusTarget> {
        let mut ring = Vec::new();
        if let PromptMode::Password { confirm, .. } = self.spec.mode {
            ring.push(FocusTarget::PrimaryField);
            if confirm {
                ring.push(FocusTarget::ConfirmField);
            }
        }
        if self.spec.choice_label.is_some() && !matches!(self.spec.mode, PromptMode::Waiting) {
            ring.push(FocusTarget::Choice);
        }
        if self.reject_label().is_some() {
            ring.push(FocusTarget::RejectButton);
        }
        if self.spec.mode != PromptMode::Message {
            ring.push(FocusTarget::CancelButton);
        }
        if !matches!(self.spec.mode, PromptMode::Waiting) {
            ring.push(FocusTarget::ConfirmButton);
        }
        ring
    }

    fn step_focus(&mut self, delta: isize) {
        let ring = self.focus_ring();
        if ring.is_empty() {
            return;
        }
        let current = ring.iter().position(|&f| f == self.focus);
        let next = match current {
            Some(i) => (i as isize + delta).rem_euclid(ring.len() as isize) as usize,
            None => 0,
        };
        self.focus = ring[next];
    }

    /// Build a pure [`DialogViewModel`] from the current dialog state using `"*"` as the
    /// default mask character.
    #[must_use]
    pub fn view_model(&self) -> DialogViewModel {
        self.view_model_with_mask("*")
    }

    /// Build a pure [`DialogViewModel`] using `hidden_char` to mask secret characters.
    #[must_use]
    pub fn view_model_with_mask(&self, hidden_char: &str) -> DialogViewModel {
        let (primary_field, confirm_field, strength) = match self.spec.mode {
            PromptMode::Password {
                masked,
                confirm,
                show_strength,
            } => {
                let is_masked = masked && !self.reveal;
                let (p_text, p_cursor) = self.primary.display_text(is_masked, hidden_char);
                let primary = FieldViewModel {
                    display_text: p_text,
                    label: self.spec.placeholder.clone(),
                    cursor: p_cursor,
                    all_selected: self.primary.all_selected,
                    focused: self.focus == FocusTarget::PrimaryField,
                };
                let confirm_vm = confirm.then(|| {
                    let (c_text, c_cursor) = self.confirm.display_text(is_masked, hidden_char);
                    FieldViewModel {
                        display_text: c_text,
                        label: self.spec.repeat_placeholder.clone(),
                        cursor: c_cursor,
                        all_selected: self.confirm.all_selected,
                        focused: self.focus == FocusTarget::ConfirmField,
                    }
                });
                let strength_vm = show_strength.then(|| {
                    let secret = self.primary.as_secret_string();
                    PasswordStrength::estimate(secret.expose())
                });
                (Some(primary), confirm_vm, strength_vm)
            }
            PromptMode::Confirm | PromptMode::Message | PromptMode::Waiting => (None, None, None),
        };

        let error_banner = if self.mismatch {
            Some(self.spec.mismatch_message.clone())
        } else {
            self.spec.warning.clone()
        };

        let choice = self
            .spec
            .choice_label
            .as_ref()
            .filter(|_| !matches!(self.spec.mode, PromptMode::Waiting))
            .map(|label| {
                (
                    label.clone(),
                    self.choice,
                    self.focus == FocusTarget::Choice,
                )
            });

        let confirm_label = (!matches!(self.spec.mode, PromptMode::Waiting))
            .then(|| self.spec.continue_label.clone());

        DialogViewModel {
            heading: self.spec.heading.clone(),
            description: self.spec.description.clone(),
            info_lines: self.spec.info_lines.clone(),
            error_banner,
            primary_field,
            confirm_field,
            strength,
            choice,
            identities: if self.spec.identities.len() > 1 {
                self.spec.identities.clone()
            } else {
                Vec::new()
            },
            selected_identity: self.spec.selected_identity,
            reject_label: self.reject_label().cloned(),
            reject_focused: self.focus == FocusTarget::RejectButton,
            cancel_label: (self.spec.mode != PromptMode::Message)
                .then(|| self.spec.cancel_label.clone()),
            cancel_focused: self.focus == FocusTarget::CancelButton,
            confirm_label,
            confirm_focused: self.focus == FocusTarget::ConfirmButton,
            hovered: self.hovered,
            pressed: self.pressed,
        }
    }
}
