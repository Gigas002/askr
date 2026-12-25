//! Interactive overlay runner wiring `askr-core` (`DialogState`), `askr-gui-ui` (`vello_cpu`
//! and `parley`), and `askr-wayland` (`DisplayPort` / `LayerOverlay`) to implement `PromptUi`,
//! `ConversationUi`, and `PinentryUi`.

use std::sync::mpsc;
use std::time::Duration;

#[cfg(feature = "pinentry")]
use askr_app::pinentry::{PinentryFailure, PinentryUi};
use askr_app::{
    CancelToken, ConversationChannel, ConversationReply, ConversationUi, ConversationUpdate,
    PromptUi,
};
use askr_core::{
    DialogCommand, DialogEvent, DialogState, DialogViewModel, HitTarget, KeyCode, Modifiers,
    PasswordStrength, PromptOutcome, PromptSpec, Theme,
};
use askr_gui_ui::atoms::text::TextEngine;
use askr_gui_ui::molecules::prompt::{
    HitId, HitRegion, PromptFieldProps, PromptProps, hit_test, render_prompt,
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
        background: theme.background.to_rgba(),
        border_color: theme.border_color.to_rgba(),
        border_width: f64::from(theme.border_width),
        outline_color: theme.outline_color.to_rgba(),
        outline_width: f64::from(theme.outline_width),
        corner_radius: f64::from(theme.corner_radius),
        width: f64::from(theme.width),
        padding_x: f64::from(theme.padding_x),
        padding_y: f64::from(theme.padding_y),
        line_gap: f64::from(theme.line_gap),
        font_family: theme.font_family.clone(),
        font_size: theme.font_size,
        title_size: theme.title_size,
        text: theme.text.to_rgba(),
        muted: theme.muted.to_rgba(),
        accent: theme.accent.to_rgba(),
        prompt: theme.prompt.to_rgba(),
        input: theme.input.to_rgba(),
        cursor: theme.cursor.to_rgba(),
        selection: theme.selection.to_rgba(),
        error: theme.error.to_rgba(),
        info: theme.info.to_rgba(),
    }
}

fn to_hit_id(target: HitTarget) -> Option<HitId> {
    match target {
        HitTarget::PrimaryField => Some(HitId::PrimaryField),
        HitTarget::ConfirmField => Some(HitId::ConfirmField),
        HitTarget::Choice => Some(HitId::Choice),
        HitTarget::IdentityOption(i) => Some(HitId::IdentityOption(i)),
        HitTarget::RejectButton => Some(HitId::RejectButton),
        HitTarget::CancelButton => Some(HitId::CancelButton),
        HitTarget::ConfirmButton => Some(HitId::ConfirmButton),
        HitTarget::Backdrop => None,
    }
}

fn from_hit_id(id: Option<HitId>) -> Option<HitTarget> {
    Some(match id? {
        HitId::PrimaryField => HitTarget::PrimaryField,
        HitId::ConfirmField => HitTarget::ConfirmField,
        HitId::Choice => HitTarget::Choice,
        HitId::IdentityOption(i) => HitTarget::IdentityOption(i),
        HitId::RejectButton => HitTarget::RejectButton,
        HitId::CancelButton => HitTarget::CancelButton,
        HitId::ConfirmButton => HitTarget::ConfirmButton,
    })
}

fn cursor_for_hit(hit: Option<HitId>) -> CursorKind {
    match hit {
        Some(HitId::PrimaryField | HitId::ConfirmField) => CursorKind::Text,
        Some(
            HitId::Choice
            | HitId::IdentityOption(_)
            | HitId::RejectButton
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

fn strength_tag(strength: Option<PasswordStrength>) -> Option<String> {
    match strength? {
        PasswordStrength::Empty => None,
        PasswordStrength::Weak => Some("[weak]".to_owned()),
        PasswordStrength::Medium => Some("[medium]".to_owned()),
        PasswordStrength::Strong => Some("[strong]".to_owned()),
    }
}

/// Project a pure [`DialogViewModel`] into design-system [`PromptProps`].
#[must_use]
pub fn view_model_to_prompt_props(vm: &DialogViewModel) -> PromptProps {
    let primary_tag = strength_tag(vm.strength);
    let map_field = |f: &askr_core::dialog::FieldViewModel, tag: Option<String>| PromptFieldProps {
        label: f.label.clone(),
        display_text: f.display_text.clone(),
        cursor: f.cursor,
        all_selected: f.all_selected,
        focused: f.focused,
        tag,
    };
    PromptProps {
        heading: vm.heading.clone(),
        description: vm.description.clone(),
        info_lines: vm.info_lines.clone(),
        error_banner: vm.error_banner.clone(),
        primary_field: vm.primary_field.as_ref().map(|f| map_field(f, primary_tag)),
        confirm_field: vm.confirm_field.as_ref().map(|f| map_field(f, None)),
        choice: vm.choice.clone(),
        identities: vm.identities.iter().map(|i| i.username.clone()).collect(),
        selected_identity: vm.selected_identity,
        reject_label: vm.reject_label.clone(),
        reject_focused: vm.reject_focused,
        cancel_label: vm.cancel_label.clone(),
        cancel_focused: vm.cancel_focused,
        confirm_label: vm.confirm_label.clone(),
        confirm_focused: vm.confirm_focused,
        hovered: vm.hovered.and_then(to_hit_id),
        pressed: vm.pressed.and_then(to_hit_id),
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

struct PaintState<'a> {
    engine: &'a mut TextEngine,
    tokens: &'a ThemeTokens,
    hidden_char: &'a str,
    size: (u32, u32),
    scale: f64,
}

fn repaint<D: DisplayPort>(
    display: &mut D,
    paint: &mut PaintState<'_>,
    dialog: &DialogState,
    regions: &mut Vec<HitRegion>,
) -> Result<(), FrontendError> {
    if paint.size.0 == 0 || paint.size.1 == 0 {
        return Ok(());
    }
    let props = view_model_to_prompt_props(&dialog.view_model_with_mask(paint.hidden_char));
    let (frame, new_regions) = render_prompt(
        paint.engine,
        paint.tokens,
        &props,
        paint.size.0,
        paint.size.1,
        paint.scale,
    )?;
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
    let mut paint = PaintState {
        engine: &mut engine,
        tokens: &tokens,
        hidden_char: &theme.hidden_char,
        size: (0, 0),
        scale: 1.0,
    };
    let mut dialog = DialogState::new(spec);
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
                scale,
            } => {
                paint.size = (width, height);
                paint.scale = scale;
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
                if let Err(err) = repaint(&mut display, &mut paint, &dialog, &mut regions) {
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

/// Run a single modal prompt for a pinentry client on `display`, telling a timeout from the
/// user cancelling.
///
/// # Errors
///
/// Returns [`PinentryFailure`] if the prompt timed out, or if rendering or display presentation
/// fails.
#[cfg(feature = "pinentry")]
pub fn run_pinentry_on_display<D: DisplayPort>(
    display: D,
    spec: PromptSpec,
    theme: &Theme,
    timeout: Duration,
) -> Result<PromptOutcome, PinentryFailure> {
    // Only the watchdog holds this token, so a triggered one means the time ran out.
    let watchdog = CancelToken::new();
    match run_prompt_on_display(display, spec, theme, timeout, &watchdog) {
        Ok(PromptOutcome::Cancelled) if watchdog.is_cancelled() => Err(PinentryFailure::TimedOut),
        Ok(outcome) => Ok(outcome),
        Err(err) => Err(unavailable(&err)),
    }
}

#[cfg(feature = "pinentry")]
fn unavailable(err: &FrontendError) -> PinentryFailure {
    tracing::error!(error = %err, "Wayland prompt failed");
    PinentryFailure::Unavailable(err.to_string())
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
    let mut paint = PaintState {
        engine: &mut engine,
        tokens: &tokens,
        hidden_char: &theme.hidden_char,
        size: (0, 0),
        scale: 1.0,
    };
    let mut dialog = DialogState::new(PromptSpec::unlock("Authentication required", None));
    dialog.set_waiting();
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
        if dirty && let Err(err) = repaint(&mut display, &mut paint, &dialog, &mut regions) {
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
                scale,
            } => {
                paint.size = (width, height);
                paint.scale = scale;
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
                if let Err(err) = repaint(&mut display, &mut paint, &dialog, &mut regions) {
                    break Err(err);
                }
            }
            DialogCommand::Complete(PromptOutcome::Submitted {
                secret: Some(secret),
                ..
            }) => {
                let _ = channel.replies.send(ConversationReply::Response(secret));
                dialog.set_waiting();
                let _ = repaint(&mut display, &mut paint, &dialog, &mut regions);
            }
            DialogCommand::Complete(PromptOutcome::SwitchIdentity(idx)) => {
                dialog.set_selected_identity(idx);
                let _ = channel.replies.send(ConversationReply::SwitchIdentity(idx));
            }
            DialogCommand::Complete(PromptOutcome::Cancelled | PromptOutcome::Rejected)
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

/// Real Wayland prompter implementing the UI ports of `askr-app` by opening a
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

#[cfg(feature = "pinentry")]
impl PinentryUi for WaylandPrompter {
    fn prompt(
        &self,
        spec: PromptSpec,
        timeout: Option<Duration>,
    ) -> Result<PromptOutcome, PinentryFailure> {
        let overlay = LayerOverlay::open("askr").map_err(|err| unavailable(&err.into()))?;
        run_pinentry_on_display(overlay, spec, &self.theme, timeout.unwrap_or(self.timeout))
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
