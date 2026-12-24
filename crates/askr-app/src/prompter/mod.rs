//! Ports abstracting the interactive GUI prompter and polkit PAM conversation UI.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};

use askr_core::{PromptOutcome, PromptSpec, SecretString};

#[cfg(test)]
mod tests;

type WakeHook = Box<dyn Fn() + Send + Sync>;

/// Cooperative cancellation token shared between D-Bus handlers and the active UI dialog.
///
/// A frontend registers a wakeup callback (e.g. Wayland `calloop` ping) via
/// [`CancelToken::on_cancel`] so external cancellation interrupts a blocking event loop
/// immediately.
#[derive(Clone, Default)]
pub struct CancelToken {
    cancelled: Arc<AtomicBool>,
    hook: Arc<Mutex<Option<WakeHook>>>,
}

impl std::fmt::Debug for CancelToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CancelToken")
            .field("cancelled", &self.is_cancelled())
            .finish()
    }
}

impl CancelToken {
    /// Create a fresh uncancelled token.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Trigger cancellation and invoke any registered wakeup callback.
    pub fn trigger(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        if let Ok(guard) = self.hook.lock()
            && let Some(ref wake) = *guard
        {
            wake();
        }
    }

    /// Whether cancellation has been triggered.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// Register a wakeup callback invoked immediately if already cancelled, or upon future
    /// [`Self::trigger`].
    pub fn on_cancel(&self, wake: impl Fn() + Send + Sync + 'static) {
        if let Ok(mut guard) = self.hook.lock() {
            *guard = Some(Box::new(wake));
        }
        if self.is_cancelled()
            && let Ok(guard) = self.hook.lock()
            && let Some(ref wake) = *guard
        {
            wake();
        }
    }
}

/// Port implemented by a frontend to display a single keyring/confirm prompt and return the
/// user's [`PromptOutcome`].
pub trait PromptUi: Send + Sync + 'static {
    /// Run a modal prompt for `spec` until the user responds or `cancel` is triggered.
    fn prompt(&self, spec: PromptSpec, cancel: &CancelToken) -> PromptOutcome;
}

/// Update sent from the polkit PAM conversation driver to an open dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConversationUpdate {
    /// Initialize the dialog with action details and available identities.
    Start(Box<PromptSpec>),
    /// Append a PAM informational message (e.g. hardware key touch prompt).
    Info(String),
    /// Display a PAM error banner.
    Error(String),
    /// Ask the user for a response (masked password or echoed input).
    Prompt {
        /// Whether characters should be echoed visibly.
        echo_on: bool,
        /// PAM prompt label (e.g. `"Password: "`).
        label: String,
    },
    /// Enter a waiting state (no active input field) while PAM verifies or waits for touch.
    Waiting,
    /// Conversation finished (`success == true` if authenticated).
    Done {
        /// Whether authentication succeeded.
        success: bool,
    },
}

/// Reply sent from the interactive dialog back to the polkit PAM conversation driver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConversationReply {
    /// User submitted a password/response.
    Response(SecretString),
    /// User selected a different identity index.
    SwitchIdentity(usize),
    /// User dismissed or cancelled the dialog.
    Cancel,
}

/// Handle passed to a [`ConversationUi`] so the backend can push [`ConversationUpdate`]s and
/// wake the UI loop immediately.
pub struct ConversationChannel {
    /// Receiver of updates from the polkit backend.
    pub updates: mpsc::Receiver<ConversationUpdate>,
    /// Sender of user replies back to the polkit backend.
    pub replies: mpsc::Sender<ConversationReply>,
    /// Wakeup registration slot: the UI installs its display waker here so every backend
    /// update triggers an immediate wake.
    waker: Arc<Mutex<Option<WakeHook>>>,
}

impl std::fmt::Debug for ConversationChannel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConversationChannel")
            .finish_non_exhaustive()
    }
}

impl ConversationChannel {
    /// Register a display waker called whenever the backend pushes a [`ConversationUpdate`].
    pub fn set_waker(&self, wake: impl Fn() + Send + Sync + 'static) {
        if let Ok(mut guard) = self.waker.lock() {
            *guard = Some(Box::new(wake));
        }
    }
}

/// Backend side of a [`ConversationChannel`].
pub struct ConversationPeer {
    updates: mpsc::Sender<ConversationUpdate>,
    replies: mpsc::Receiver<ConversationReply>,
    waker: Arc<Mutex<Option<WakeHook>>>,
}

impl ConversationPeer {
    /// Create a connected `(ConversationPeer, ConversationChannel)` pair.
    #[must_use]
    pub fn pair() -> (Self, ConversationChannel) {
        let (up_tx, up_rx) = mpsc::channel();
        let (rep_tx, rep_rx) = mpsc::channel();
        let waker = Arc::new(Mutex::new(None));
        (
            Self {
                updates: up_tx,
                replies: rep_rx,
                waker: waker.clone(),
            },
            ConversationChannel {
                updates: up_rx,
                replies: rep_tx,
                waker,
            },
        )
    }

    /// Push an update to the UI and wake its event loop.
    pub fn send_update(&self, update: ConversationUpdate) -> bool {
        let ok = self.updates.send(update).is_ok();
        if ok
            && let Ok(guard) = self.waker.lock()
            && let Some(ref wake) = *guard
        {
            wake();
        }
        ok
    }

    /// Non-blocking check for a reply from the UI.
    #[must_use]
    pub fn try_recv_reply(&self) -> Option<ConversationReply> {
        self.replies.try_recv().ok()
    }

    /// Consume and expose the reply receiver (for bridging into async channels).
    #[must_use]
    pub fn into_parts(self) -> (ConversationUpdateSender, mpsc::Receiver<ConversationReply>) {
        (
            ConversationUpdateSender {
                updates: self.updates,
                waker: self.waker,
            },
            self.replies,
        )
    }
}

/// Cloneable sender half for pushing [`ConversationUpdate`]s and waking the UI.
#[derive(Clone)]
pub struct ConversationUpdateSender {
    updates: mpsc::Sender<ConversationUpdate>,
    waker: Arc<Mutex<Option<WakeHook>>>,
}

impl ConversationUpdateSender {
    /// Push an update to the UI and invoke its registered waker.
    pub fn send(&self, update: ConversationUpdate) -> bool {
        let ok = self.updates.send(update).is_ok();
        if ok
            && let Ok(guard) = self.waker.lock()
            && let Some(ref wake) = *guard
        {
            wake();
        }
        ok
    }
}

/// Port implemented by a frontend to run an interactive multi-step polkit PAM conversation.
pub trait ConversationUi: Send + Sync + 'static {
    /// Drive a live PAM conversation over `channel` until `ConversationUpdate::Done`,
    /// cancellation, or user dismissal.
    fn run_conversation(&self, channel: ConversationChannel, cancel: &CancelToken);
}
