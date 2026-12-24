//! Interactive overlay runner wiring `askr-core` (`DialogState`), `askr-gui-ui` (`vello_cpu`
//! and `parley`), and `askr-wayland` (`DisplayPort` / `LayerOverlay`) to implement `PromptUi`
//! and `ConversationUi`.

use std::sync::mpsc;
use std::time::Duration;

use askr_app::{
    CancelToken, ConversationChannel, ConversationReply, ConversationUi, ConversationUpdate,
    PromptUi,
};
use askr_core::{
    DialogCommand, DialogEvent, DialogState, DialogViewModel, HitTarget, KeyCode, Modifiers,
    PasswordStrength, PromptOutcome, PromptSpec, Theme,
};
use askr_gui_ui::atoms::strength::StrengthLevel;
use askr_gui_ui::atoms::text::TextEngine;
use askr_gui_ui::molecules::card::{
    CardFieldProps, CardProps, HitId, HitRegion, hit_test, render_card,
};
use askr_gui_ui::tokens::ThemeTokens;
use askr_wayland::{
    CursorKind, DisplayPort, FrameSlice, KeyAction, KeyModifiers, LayerOverlay, PlatformEvent,
};

use crate::error::FrontendError;

#[cfg(test)]
mod tests;

/// Convert a core [`Theme`] into design-system [`ThemeTokens`].
#[must_use]
pub fn theme_to_tokens(theme: &Theme) -> ThemeTokens {
    ThemeTokens {
        backdrop: theme.backdrop.to_rgba(),
        card_background: theme.card_background.to_rgba(),
        card_border: theme.card_border.to_rgba(),
        card_border_width: f64::from(theme.card_border_width),
        card_radius: f64::from(theme.card_radius),
        card_width: f64::from(theme.card_width),
        card_padding_x: f64::from(theme.card_padding_x),
        card_padding_y: f64::from(theme.card_padding_y),
        section_gap: f64::from(theme.section_gap),
        shadow_color: theme.shadow_color.to_rgba(),
        text: theme.text.to_rgba(),
        description_text: theme.description_text.to_rgba(),
        font_family: theme.font_family.clone(),
        field_font_family: theme.field_font_family.clone(),
        title_size: theme.title_size,
        body_size: theme.body_size,
        field_size: theme.field_size,
        icon_background: theme.icon_background.to_rgba(),
        icon_color: theme.icon_color.to_rgba(),
        field_background: theme.field_background.to_rgba(),
        field_focus_background: theme.field_focus_background.to_rgba(),
        field_border: theme.field_border.to_rgba(),
        field_focus_border: theme.field_focus_border.to_rgba(),
        field_placeholder: theme.field_placeholder.to_rgba(),
        field_selection: theme.field_selection.to_rgba(),
        reveal_color: theme.reveal_color.to_rgba(),
        error_background: theme.error_background.to_rgba(),
        error_text: theme.error_text.to_rgba(),
        info_background: theme.info_background.to_rgba(),
        info_text: theme.info_text.to_rgba(),
        strength_track: theme.strength_track.to_rgba(),
        strength_weak: theme.strength_weak.to_rgba(),
        strength_medium: theme.strength_medium.to_rgba(),
        strength_strong: theme.strength_strong.to_rgba(),
        confirm_background: theme.confirm_background.to_rgba(),
        confirm_hover: theme.confirm_hover.to_rgba(),
        confirm_text: theme.confirm_text.to_rgba(),
        cancel_background: theme.cancel_background.to_rgba(),
        cancel_hover: theme.cancel_hover.to_rgba(),
        cancel_text: theme.cancel_text.to_rgba(),
        hint_key: theme.hint_key.to_rgba(),
        hint_word: theme.hint_word.to_rgba(),
    }
}

fn to_hit_id(target: HitTarget) -> Option<HitId> {
    match target {
        HitTarget::PrimaryField => Some(HitId::PrimaryField),
        HitTarget::RevealButton => Some(HitId::RevealButton),
        HitTarget::ConfirmField => Some(HitId::ConfirmField),
        HitTarget::Choice => Some(HitId::Choice),
        HitTarget::IdentityOption(i) => Some(HitId::IdentityOption(i)),
        HitTarget::CancelButton => Some(HitId::CancelButton),
        HitTarget::ConfirmButton => Some(HitId::ConfirmButton),
        HitTarget::Backdrop => None,
    }
}

fn from_hit_id(id: Option<HitId>) -> Option<HitTarget> {
    Some(match id? {
        HitId::PrimaryField => HitTarget::PrimaryField,
        HitId::RevealButton => HitTarget::RevealButton,
        HitId::ConfirmField => HitTarget::ConfirmField,
        HitId::Choice => HitTarget::Choice,
        HitId::IdentityOption(i) => HitTarget::IdentityOption(i),
        HitId::CancelButton => HitTarget::CancelButton,
        HitId::ConfirmButton => HitTarget::ConfirmButton,
    })
}

fn cursor_for_hit(hit: Option<HitId>) -> CursorKind {
    match hit {
        Some(HitId::PrimaryField | HitId::ConfirmField) => CursorKind::Text,
        Some(
            HitId::RevealButton
            | HitId::Choice
            | HitId::IdentityOption(_)
            | HitId::CancelButton
            | HitId::ConfirmButton,
        ) => CursorKind::Pointer,
        None => CursorKind::Default,
    }
}

fn translate_key(action: KeyAction, modifiers: KeyModifiers) -> DialogEvent {
    let code = match action {
        KeyAction::Char(c) => KeyCode::Char(c),
        KeyAction::Backspace => KeyCode::Backspace,
        KeyAction::Delete => KeyCode::Delete,
        KeyAction::Left => KeyCode::Left,
        KeyAction::Right => KeyCode::Right,
        KeyAction::Home => KeyCode::Home,
        KeyAction::End => KeyCode::End,
        KeyAction::Tab => KeyCode::Tab,
        KeyAction::Enter => KeyCode::Enter,
        KeyAction::Escape => KeyCode::Escape,
        KeyAction::Space => KeyCode::Space,
    };
    DialogEvent::Key {
        code,
        modifiers: Modifiers {
            ctrl: modifiers.ctrl,
            shift: modifiers.shift,
            alt: modifiers.alt,
        },
    }
}

/// Project a pure [`DialogViewModel`] into design-system [`CardProps`].
#[must_use]
pub fn view_model_to_card_props(vm: &DialogViewModel) -> CardProps {
    let map_field = |f: &askr_core::dialog::FieldViewModel| CardFieldProps {
        display_text: f.display_text.clone(),
        placeholder: f.placeholder.clone(),
        cursor: f.cursor,
        all_selected: f.all_selected,
        focused: f.focused,
        show_reveal: f.show_reveal,
        revealed: f.revealed,
    };
    let strength = vm.strength.map(|(ratio, level)| {
        let lvl = match level {
            PasswordStrength::Empty => StrengthLevel::Empty,
            PasswordStrength::Weak => StrengthLevel::Weak,
            PasswordStrength::Medium => StrengthLevel::Medium,
            PasswordStrength::Strong => StrengthLevel::Strong,
        };
        (ratio, lvl)
    });
    CardProps {
        heading: vm.heading.clone(),
        description: vm.description.clone(),
        info_lines: vm.info_lines.clone(),
        error_banner: vm.error_banner.clone(),
        primary_field: vm.primary_field.as_ref().map(map_field),
        confirm_field: vm.confirm_field.as_ref().map(map_field),
        strength,
        choice: vm.choice.clone(),
        identities: vm.identities.iter().map(|i| i.username.clone()).collect(),
        selected_identity: vm.selected_identity,
        cancel_label: vm.cancel_label.clone(),
        confirm_label: vm.confirm_label.clone(),
        hovered: vm.hovered.and_then(to_hit_id),
        pressed: vm.pressed.and_then(to_hit_id),
        hints: vm.hints.clone(),
    }
}

fn spawn_watchdog(timeout: Duration, cancel: CancelToken) -> mpsc::Sender<()> {
    let (done_tx, done_rx) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        if let Err(mpsc::RecvTimeoutError::Timeout) = done_rx.recv_timeout(timeout) {
            tracing::warn!(
                timeout_secs = timeout.as_secs(),
                "prompt timed out; releasing keyboard grab"
            );
            cancel.trigger();
        }
    });
    done_tx
}

fn repaint<D: DisplayPort>(
    display: &mut D,
    engine: &mut TextEngine,
    tokens: &ThemeTokens,
    dialog: &DialogState,
    size: (u32, u32),
    scale: f64,
    regions: &mut Vec<HitRegion>,
) -> Result<(), FrontendError> {
    if size.0 == 0 || size.1 == 0 {
        return Ok(());
    }
    let props = view_model_to_card_props(&dialog.view_model());
    let (frame, new_regions) = render_card(engine, tokens, &props, size.0, size.1, scale)?;
    *regions = new_regions;
    display.present(FrameSlice {
        width: frame.width,
        height: frame.height,
        stride: frame.stride,
        data: &frame.data,
    })?;
    Ok(())
}

/// Run a single modal prompt on `display` (either a real [`LayerOverlay`] or a fake
/// [`askr_wayland::ScriptedDisplay`]).
///
/// # Errors
///
/// Returns [`FrontendError`] if rendering or display presentation fails.
pub fn run_prompt_on_display<D: DisplayPort>(
    mut display: D,
    spec: PromptSpec,
    theme: &Theme,
    timeout: Duration,
    cancel: &CancelToken,
) -> Result<PromptOutcome, FrontendError> {
    let waker = display.waker();
    cancel.on_cancel(move || waker.wake());
    let watchdog_done = spawn_watchdog(timeout, cancel.clone());

    let tokens = theme_to_tokens(theme);
    let mut engine = TextEngine::new();
    let mut dialog = DialogState::new(spec);
    let mut size = (0u32, 0u32);
    let mut scale = 1.0f64;
    let mut pointer = (0.0f64, 0.0f64);
    let mut regions: Vec<HitRegion> = Vec::new();

    let result = loop {
        if cancel.is_cancelled() {
            break Ok(PromptOutcome::Cancelled);
        }
        let event = match display.next_event() {
            Ok(ev) => ev,
            Err(err) => break Err(FrontendError::Wayland(err)),
        };
        if cancel.is_cancelled() {
            break Ok(PromptOutcome::Cancelled);
        }

        let cmd = match event {
            PlatformEvent::Configure {
                width,
                height,
                scale: s,
            } => {
                size = (width, height);
                scale = s;
                DialogCommand::Redraw
            }
            PlatformEvent::Key { action, modifiers } => {
                dialog.handle(translate_key(action, modifiers))
            }
            PlatformEvent::Paste(text) => dialog.handle(DialogEvent::Paste(text)),
            PlatformEvent::PointerMove { x, y } => {
                pointer = (x, y);
                let hit = hit_test(&regions, x, y);
                display.set_cursor(cursor_for_hit(hit));
                dialog.handle(DialogEvent::PointerMove(from_hit_id(hit)))
            }
            PlatformEvent::PointerButton {
                pressed,
                left: true,
            } => {
                let hit = hit_test(&regions, pointer.0, pointer.1);
                let ev = if pressed {
                    DialogEvent::PointerDown(from_hit_id(hit))
                } else {
                    DialogEvent::PointerUp(from_hit_id(hit))
                };
                dialog.handle(ev)
            }
            PlatformEvent::PointerButton { left: false, .. } | PlatformEvent::Wake => {
                DialogCommand::None
            }
            PlatformEvent::Closed => dialog.handle(DialogEvent::CancelExternal),
        };

        match cmd {
            DialogCommand::None => {}
            DialogCommand::Redraw => {
                if let Err(err) = repaint(
                    &mut display,
                    &mut engine,
                    &tokens,
                    &dialog,
                    size,
                    scale,
                    &mut regions,
                ) {
                    break Err(err);
                }
            }
            DialogCommand::Complete(outcome) => break Ok(outcome),
        }
    };

    let _ = watchdog_done.send(());
    display.close();
    result
}

/// Drive a multi-step polkit PAM conversation on `display`.
///
/// # Errors
///
/// Returns [`FrontendError`] if rendering or display presentation fails.
pub fn run_conversation_on_display<D: DisplayPort>(
    mut display: D,
    channel: ConversationChannel,
    theme: &Theme,
    timeout: Duration,
    cancel: &CancelToken,
) -> Result<(), FrontendError> {
    let cancel_waker = display.waker();
    cancel.on_cancel(move || cancel_waker.wake());

    let update_waker = display.waker();
    channel.set_waker(move || update_waker.wake());

    let watchdog_done = spawn_watchdog(timeout, cancel.clone());
    let tokens = theme_to_tokens(theme);
    let mut engine = TextEngine::new();
    let mut dialog = DialogState::new(PromptSpec::unlock("Authentication required", None));
    dialog.set_waiting();
    let mut size = (0u32, 0u32);
    let mut scale = 1.0f64;
    let mut pointer = (0.0f64, 0.0f64);
    let mut regions: Vec<HitRegion> = Vec::new();

    let result = loop {
        let mut dirty = false;
        let mut finished = false;
        while let Ok(update) = channel.updates.try_recv() {
            match update {
                ConversationUpdate::Start(spec) => {
                    dialog = DialogState::new(*spec);
                    dirty = true;
                }
                ConversationUpdate::Info(text) => {
                    dialog.push_info(&text);
                    dirty = true;
                }
                ConversationUpdate::Error(text) => {
                    dialog.set_error(&text);
                    dirty = true;
                }
                ConversationUpdate::Prompt { echo_on, label } => {
                    dialog.set_pam_request(echo_on, &label);
                    dirty = true;
                }
                ConversationUpdate::Waiting => {
                    dialog.set_waiting();
                    dirty = true;
                }
                ConversationUpdate::Done { .. } => {
                    finished = true;
                    break;
                }
            }
        }
        if finished || cancel.is_cancelled() {
            break Ok(());
        }
        if dirty
            && let Err(err) = repaint(
                &mut display,
                &mut engine,
                &tokens,
                &dialog,
                size,
                scale,
                &mut regions,
            )
        {
            break Err(err);
        }

        let event = match display.next_event() {
            Ok(ev) => ev,
            Err(err) => break Err(FrontendError::Wayland(err)),
        };
        if cancel.is_cancelled() {
            break Ok(());
        }

        let cmd = match event {
            PlatformEvent::Configure {
                width,
                height,
                scale: s,
            } => {
                size = (width, height);
                scale = s;
                DialogCommand::Redraw
            }
            PlatformEvent::Key { action, modifiers } => {
                dialog.handle(translate_key(action, modifiers))
            }
            PlatformEvent::Paste(text) => dialog.handle(DialogEvent::Paste(text)),
            PlatformEvent::PointerMove { x, y } => {
                pointer = (x, y);
                let hit = hit_test(&regions, x, y);
                display.set_cursor(cursor_for_hit(hit));
                dialog.handle(DialogEvent::PointerMove(from_hit_id(hit)))
            }
            PlatformEvent::PointerButton {
                pressed,
                left: true,
            } => {
                let hit = hit_test(&regions, pointer.0, pointer.1);
                let ev = if pressed {
                    DialogEvent::PointerDown(from_hit_id(hit))
                } else {
                    DialogEvent::PointerUp(from_hit_id(hit))
                };
                dialog.handle(ev)
            }
            PlatformEvent::PointerButton { left: false, .. } | PlatformEvent::Wake => {
                DialogCommand::None
            }
            PlatformEvent::Closed => dialog.handle(DialogEvent::CancelExternal),
        };

        match cmd {
            DialogCommand::None => {}
            DialogCommand::Redraw => {
                if let Err(err) = repaint(
                    &mut display,
                    &mut engine,
                    &tokens,
                    &dialog,
                    size,
                    scale,
                    &mut regions,
                ) {
                    break Err(err);
                }
            }
            DialogCommand::Complete(PromptOutcome::Submitted {
                secret: Some(secret),
                ..
            }) => {
                let _ = channel.replies.send(ConversationReply::Response(secret));
                dialog.set_waiting();
                let _ = repaint(
                    &mut display,
                    &mut engine,
                    &tokens,
                    &dialog,
                    size,
                    scale,
                    &mut regions,
                );
            }
            DialogCommand::Complete(PromptOutcome::SwitchIdentity(idx)) => {
                dialog.set_selected_identity(idx);
                let _ = channel.replies.send(ConversationReply::SwitchIdentity(idx));
            }
            DialogCommand::Complete(PromptOutcome::Cancelled)
            | DialogCommand::Complete(PromptOutcome::Submitted { secret: None, .. }) => {
                let _ = channel.replies.send(ConversationReply::Cancel);
                break Ok(());
            }
        }
    };

    let _ = watchdog_done.send(());
    display.close();
    result
}

/// Real Wayland prompter implementing both [`PromptUi`] and [`ConversationUi`] by opening a
/// fresh [`LayerOverlay`] on demand and destroying it on completion.
#[derive(Debug, Clone)]
pub struct WaylandPrompter {
    theme: Theme,
    timeout: Duration,
}

impl WaylandPrompter {
    /// Construct a Wayland prompter with resolved `theme` and watchdog `timeout`.
    #[must_use]
    pub fn new(theme: Theme, timeout: Duration) -> Self {
        Self { theme, timeout }
    }

    /// Run a single prompt directly and propagate Wayland/rendering errors (used by `askr-demo`).
    ///
    /// # Errors
    ///
    /// Returns [`FrontendError`] if opening the Wayland overlay or rendering fails.
    pub fn prompt_checked(
        &self,
        spec: PromptSpec,
        cancel: &CancelToken,
    ) -> Result<PromptOutcome, FrontendError> {
        let overlay = LayerOverlay::open("askr")?;
        run_prompt_on_display(overlay, spec, &self.theme, self.timeout, cancel)
    }
}

impl PromptUi for WaylandPrompter {
    fn prompt(&self, spec: PromptSpec, cancel: &CancelToken) -> PromptOutcome {
        match self.prompt_checked(spec, cancel) {
            Ok(outcome) => outcome,
            Err(err) => {
                tracing::error!(error = %err, "Wayland prompt failed");
                PromptOutcome::Cancelled
            }
        }
    }
}

impl ConversationUi for WaylandPrompter {
    fn run_conversation(&self, channel: ConversationChannel, cancel: &CancelToken) {
        match LayerOverlay::open("askr") {
            Ok(overlay) => {
                if let Err(err) =
                    run_conversation_on_display(overlay, channel, &self.theme, self.timeout, cancel)
                {
                    tracing::error!(error = %err, "Wayland polkit conversation failed");
                }
            }
            Err(err) => {
                tracing::error!(error = %err, "cannot open Wayland overlay for polkit");
                let _ = channel.replies.send(ConversationReply::Cancel);
            }
        }
    }
}
