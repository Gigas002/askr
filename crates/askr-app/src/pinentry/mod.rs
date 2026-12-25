//! Pinentry server: answers `gpg-agent` (or any other Assuan client) on a pair of byte
//! streams and asks the user through the [`PinentryUi`] port.

use std::io::{self, BufRead, Read, Write};
use std::time::Duration;

use askr_core::assuan::{
    GpgError, MAX_LINE_BYTES, data_lines, percent_decode, split_command, split_option,
    strip_accelerator,
};
use askr_core::{PromptMode, PromptOutcome, PromptSpec, sanitize_single_line, sanitize_text};

use crate::error::AppError;

#[cfg(test)]
mod tests;

/// Longest prompt timeout a client may set with `SETTIMEOUT`, in seconds.
const MAX_TIMEOUT_SECS: u64 = 3600;

/// Options a client may set that have no effect here: they concern terminals, X11 grabs and
/// labels of controls `askr` doesn't have. `gpg-agent` gives up when some of them are refused.
const IGNORED_OPTIONS: &[&str] = &[
    "allow-emacs-prompt",
    "default-capshint",
    "default-cf-visi",
    "default-no",
    "default-pwmngr",
    "default-tt-hide",
    "default-tt-visi",
    "default-yes",
    "display",
    "grab",
    "invisible-char",
    "lc-ctype",
    "lc-messages",
    "no-grab",
    "owner",
    "parent-wid",
    "touch-file",
    "ttyalert",
    "ttyname",
    "ttytype",
];

/// Why a prompt ended without the user answering it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinentryFailure {
    /// The user did not answer in time.
    TimedOut,
    /// The dialog could not be shown, with the reason.
    Unavailable(String),
}

/// Port implemented by a frontend to ask the user on behalf of a pinentry client.
pub trait PinentryUi {
    /// Run a modal prompt for `spec` until the user responds or `timeout` (the frontend's own
    /// if `None`) expires.
    ///
    /// # Errors
    ///
    /// Returns [`PinentryFailure`] if the prompt timed out or could not be shown.
    fn prompt(
        &self,
        spec: PromptSpec,
        timeout: Option<Duration>,
    ) -> Result<PromptOutcome, PinentryFailure>;
}

/// Serve one pinentry client until it says `BYE` or closes `input`.
///
/// `output` receives passphrases: give it an unbuffered writer, so that none stay behind in
/// a buffer.
///
/// # Errors
///
/// Returns [`AppError::Pinentry`] if reading a request or writing a reply fails.
pub fn serve(
    input: impl BufRead,
    output: impl Write,
    ui: &impl PinentryUi,
) -> Result<(), AppError> {
    converse(input, output, ui).map_err(AppError::Pinentry)
}

fn converse(
    mut input: impl BufRead,
    mut output: impl Write,
    ui: &impl PinentryUi,
) -> io::Result<()> {
    let mut session = Session::default();
    let mut line = Vec::new();
    output.write_all(b"OK Pleased to meet you\n")?;
    loop {
        let reply = match read_line(&mut input, &mut line)? {
            Line::End => return Ok(()),
            Line::TooLong => Err(Refusal::from(GpgError::LineTooLong)),
            Line::Complete => {
                let text = String::from_utf8_lossy(&line);
                let (command, argument) = split_command(&text);
                // Empty lines and comments get no reply.
                if command.is_empty() || command.starts_with('#') {
                    continue;
                }
                tracing::debug!(command, "pinentry request");
                if command == "BYE" {
                    output.write_all(b"OK closing connection\n")?;
                    return Ok(());
                }
                session.handle(&command, argument, &mut output, ui)?
            }
        };
        match reply {
            Ok(()) => output.write_all(b"OK\n")?,
            Err(refusal) => output.write_all(refusal.line().as_bytes())?,
        }
    }
}

enum Line {
    Complete,
    TooLong,
    End,
}

/// Read the next line into `line`, holding at most [`MAX_LINE_BYTES`] of it in memory.
fn read_line(input: &mut impl BufRead, line: &mut Vec<u8>) -> io::Result<Line> {
    // The line and its ending, `\r\n` at most.
    let limit = MAX_LINE_BYTES as u64 + 2;
    let mut too_long = false;
    loop {
        line.clear();
        if input.by_ref().take(limit).read_until(b'\n', line)? == 0 {
            return Ok(if too_long { Line::TooLong } else { Line::End });
        }
        if line.last() == Some(&b'\n') {
            break;
        }
        // Either the last line of the input, or the start of one that is too long.
        if (line.len() as u64) < limit {
            break;
        }
        too_long = true;
    }
    Ok(if too_long {
        Line::TooLong
    } else {
        Line::Complete
    })
}

/// An `ERR` reply: the code the client acts on, and a detail for its log.
struct Refusal {
    error: GpgError,
    detail: Option<String>,
}

impl From<GpgError> for Refusal {
    fn from(error: GpgError) -> Self {
        Self {
            error,
            detail: None,
        }
    }
}

impl From<PinentryFailure> for Refusal {
    fn from(failure: PinentryFailure) -> Self {
        match failure {
            PinentryFailure::TimedOut => GpgError::Timeout.into(),
            PinentryFailure::Unavailable(reason) => Self {
                error: GpgError::NoPinEntry,
                detail: Some(reason),
            },
        }
    }
}

impl Refusal {
    fn line(&self) -> String {
        let detail = self.detail.as_deref().unwrap_or("Pinentry");
        let text = format!(
            "ERR {} {} <{}>",
            self.error.value(),
            self.error.description(),
            sanitize_single_line(detail)
        );
        let end = text.floor_char_boundary(MAX_LINE_BYTES);
        format!("{}\n", &text[..end])
    }
}

type Reply = Result<(), Refusal>;

/// What the client has set so far.
#[derive(Debug, Default)]
struct Session {
    options: Options,
    texts: Texts,
}

/// Settings that `RESET` keeps.
#[derive(Debug, Default)]
struct Options {
    default_ok: Option<String>,
    default_cancel: Option<String>,
    default_prompt: Option<String>,
    timeout: Option<Duration>,
}

/// Settings of the next prompts, dropped by `RESET`.
#[derive(Debug, Default)]
struct Texts {
    title: Option<String>,
    description: Option<String>,
    error: Option<String>,
    prompt: Option<String>,
    ok: Option<String>,
    not_ok: Option<String>,
    cancel: Option<String>,
    repeat: Option<String>,
    repeat_error: Option<String>,
    quality_bar: bool,
}

impl Session {
    /// Run one command. The outer error is a broken `output`, the inner one goes to the
    /// client.
    fn handle(
        &mut self,
        command: &str,
        argument: &str,
        output: &mut impl Write,
        ui: &impl PinentryUi,
    ) -> io::Result<Reply> {
        let texts = &mut self.texts;
        match command {
            "SETTITLE" => texts.title = text(argument),
            "SETDESC" => texts.description = text(argument),
            "SETERROR" => texts.error = text(argument),
            "SETPROMPT" => texts.prompt = prompt_label(argument),
            "SETOK" => texts.ok = button_label(argument),
            "SETNOTOK" => texts.not_ok = button_label(argument),
            "SETCANCEL" => texts.cancel = button_label(argument),
            "SETREPEAT" => {
                texts.repeat = Some(prompt_label(argument).unwrap_or_else(|| "Repeat".to_owned()));
            }
            "SETREPEATERROR" => texts.repeat_error = text(argument),
            "SETQUALITYBAR" => texts.quality_bar = true,
            "SETTIMEOUT" => return Ok(self.set_timeout(argument)),
            "OPTION" => return Ok(self.set_option(argument)),
            "RESET" => self.texts = Texts::default(),
            // Texts of controls `askr` doesn't have, and the key of a password cache.
            "SETKEYINFO" | "SETREPEATOK" | "SETQUALITYBAR_TT" | "CLEARPASSPHRASE" | "NOP" => {}
            "GETINFO" => return get_info(argument, output),
            "GETPIN" => return self.get_pin(output, ui),
            "CONFIRM" => return Ok(self.confirm(argument, ui)),
            "MESSAGE" => return Ok(self.message(ui)),
            _ => return Ok(Err(GpgError::UnknownCommand.into())),
        }
        Ok(Ok(()))
    }

    fn set_timeout(&mut self, argument: &str) -> Reply {
        let secs: u64 = argument.trim().parse().map_err(|_| GpgError::Parameter)?;
        // Zero asks for no timeout, but the keyboard is never grabbed without one.
        self.options.timeout = (secs > 0).then(|| Duration::from_secs(secs.min(MAX_TIMEOUT_SECS)));
        Ok(())
    }

    fn set_option(&mut self, argument: &str) -> Reply {
        let (name, value) = split_option(argument);
        match name {
            "default-ok" => self.options.default_ok = button_label(value),
            "default-cancel" => self.options.default_cancel = button_label(value),
            "default-prompt" => self.options.default_prompt = prompt_label(value),
            _ if IGNORED_OPTIONS.contains(&name) => {}
            _ => return Err(GpgError::UnknownOption.into()),
        }
        Ok(())
    }

    fn get_pin(&mut self, output: &mut impl Write, ui: &impl PinentryUi) -> io::Result<Reply> {
        let repeated = self.texts.repeat.is_some();
        let spec = self.pin_spec();
        let answer = ui.prompt(spec, self.options.timeout);
        // These apply to one passphrase only.
        self.texts.error = None;
        self.texts.repeat = None;
        self.texts.quality_bar = false;

        match answer {
            Ok(PromptOutcome::Submitted { secret, .. }) => {
                let secret = secret.unwrap_or_default();
                if repeated && !secret.is_empty() {
                    output.write_all(b"S PIN_REPEATED\n")?;
                }
                output.write_all(&data_lines(secret.as_bytes()))?;
                Ok(Ok(()))
            }
            Ok(_) => Ok(Err(GpgError::Canceled.into())),
            Err(failure) => Ok(Err(failure.into())),
        }
    }

    fn confirm(&mut self, argument: &str, ui: &impl PinentryUi) -> Reply {
        let has_flag = |flag: &str| argument.split_ascii_whitespace().any(|word| word == flag);
        if has_flag("--one-button") {
            return self.message(ui);
        }
        let spec = PromptSpec {
            reject_label: self.texts.not_ok.clone(),
            focus_cancel: has_flag("--focus=cancel"),
            ..self.spec(PromptMode::Confirm, "Confirmation required")
        };
        match self.ask(spec, ui)? {
            PromptOutcome::Submitted { .. } => Ok(()),
            PromptOutcome::Rejected => Err(GpgError::NotConfirmed.into()),
            PromptOutcome::Cancelled | PromptOutcome::SwitchIdentity(_) => {
                Err(GpgError::Canceled.into())
            }
        }
    }

    /// Show a message. Dismissing it in any way acknowledges it.
    fn message(&mut self, ui: &impl PinentryUi) -> Reply {
        let spec = self.spec(PromptMode::Message, "Message");
        self.ask(spec, ui)?;
        Ok(())
    }

    fn ask(
        &mut self,
        spec: PromptSpec,
        ui: &impl PinentryUi,
    ) -> Result<PromptOutcome, PinentryFailure> {
        self.texts.error = None;
        self.texts.quality_bar = false;
        ui.prompt(spec, self.options.timeout)
    }

    fn pin_spec(&self) -> PromptSpec {
        let Texts {
            prompt,
            repeat,
            repeat_error,
            quality_bar,
            ..
        } = &self.texts;
        let mode = PromptMode::Password {
            masked: true,
            confirm: repeat.is_some(),
            show_strength: *quality_bar,
        };
        let heading = if repeat.is_some() {
            "New passphrase"
        } else {
            "Authentication required"
        };
        let mut spec = self.spec(mode, heading);
        if let Some(label) = prompt.as_ref().or(self.options.default_prompt.as_ref()) {
            spec.placeholder.clone_from(label);
        }
        if let Some(label) = repeat {
            spec.repeat_placeholder.clone_from(label);
        }
        if let Some(message) = repeat_error {
            spec.mismatch_message.clone_from(message);
        }
        spec
    }

    fn spec(&self, mode: PromptMode, default_heading: &str) -> PromptSpec {
        let Self { options, texts } = self;
        let label = |set: &Option<String>, default: &Option<String>, fallback: &str| {
            set.as_ref()
                .or(default.as_ref())
                .map_or_else(|| fallback.to_owned(), Clone::clone)
        };
        PromptSpec {
            mode,
            warning: texts.error.clone(),
            placeholder: "PIN".to_owned(),
            continue_label: label(&texts.ok, &options.default_ok, "OK"),
            cancel_label: label(&texts.cancel, &options.default_cancel, "Cancel"),
            ..PromptSpec::unlock(
                texts.title.as_deref().unwrap_or(default_heading),
                texts.description.clone(),
            )
        }
    }
}

fn get_info(what: &str, output: &mut impl Write) -> io::Result<Reply> {
    let info = match what.trim() {
        "version" => env!("CARGO_PKG_VERSION").to_owned(),
        "pid" => std::process::id().to_string(),
        "flavor" => "askr".to_owned(),
        // Terminal name, type, display, terminal mode, owner and Emacs state: none used.
        "ttyinfo" => "- - - - - -".to_owned(),
        _ => return Ok(Err(GpgError::Parameter.into())),
    };
    output.write_all(&data_lines(info.as_bytes()))?;
    Ok(Ok(()))
}

/// Decode an untrusted text argument; an empty one unsets the text.
fn text(argument: &str) -> Option<String> {
    let text = sanitize_text(&percent_decode(argument));
    (!text.is_empty()).then_some(text)
}

fn button_label(argument: &str) -> Option<String> {
    text(argument).map(|label| strip_accelerator(&sanitize_single_line(&label)))
}

/// Decode a field label; the dialog adds its own colon.
fn prompt_label(argument: &str) -> Option<String> {
    let label = button_label(argument)?;
    let label = label.trim_end_matches(':').trim_end();
    (!label.is_empty()).then(|| label.to_owned())
}
