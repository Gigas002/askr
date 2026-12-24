//! PolicyKit1 authentication agent over `zbus-polkit-agent` 0.6 (`zbus` 6).
//!
//! Supports full PAM conversations: password prompts, echoed input prompts, informational
//! messages (including FIDO2 / security-key touch waits without a password field), error
//! banners, retries, multi-user identity switching, and `CancelAuthentication`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use askr_core::{
    IdentityOption, PromptMode, PromptSpec, SecretString, sanitize_single_line, sanitize_text,
};
use tokio::sync::Semaphore;
use zbus_polkit_agent::agent_session::{Message as PolkitMessage, PolkitAgentSession, Response};
use zbus_polkit_agent::reexport::User;
use zbus_polkit_agent::server::Error as PolkitError;
use zbus_polkit_agent::{Identity, UnixUser, polkit_agent_instance};

use crate::error::AppError;
use crate::prompter::{
    CancelToken, ConversationPeer, ConversationReply, ConversationUi, ConversationUpdate,
};

#[cfg(test)]
mod tests;

/// Default D-Bus object path exported for the PolicyKit1 authentication agent.
pub const DEFAULT_OBJECT_PATH: &str = "/org/askr/PolicyKit1/AuthenticationAgent";

/// Configuration for the polkit authentication agent.
#[derive(Debug, Clone)]
pub struct PolkitConfig {
    /// D-Bus object path registered with `org.freedesktop.PolicyKit1.Authority`.
    pub object_path: String,
    /// Maximum PAM authentication attempts before failing (`1..=10`).
    pub max_retries: u8,
}

impl Default for PolkitConfig {
    fn default() -> Self {
        Self {
            object_path: DEFAULT_OBJECT_PATH.to_owned(),
            max_retries: 3,
        }
    }
}

/// Messages produced by a polkit PAM session helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PamMessage {
    /// Prompt for input (`echo_on == false` for passwords).
    Request {
        /// Whether input should be visible.
        echo_on: bool,
        /// Prompt label from PAM.
        prompt: String,
    },
    /// Error text from PAM.
    Error(String),
    /// Informational text from PAM (e.g. `"Touch your security key"`).
    Info(String),
    /// Session finished (`true` = authenticated, `false` = failed).
    Complete(bool),
}

/// Port abstracting [`PolkitAgentSession`] so the PAM conversation driver can be tested
/// deterministically without root or `/run/polkit/agent-helper.socket`.
pub trait PolkitSessionPort: Send {
    /// Read the next [`PamMessage`] from the helper.
    fn next_message(&mut self) -> Result<PamMessage, String>;
    /// Send a user response string to PAM.
    fn respond(&mut self, secret: &SecretString) -> Result<(), String>;
    /// Restart the session for another attempt with the current user.
    fn restart(&mut self) -> Result<(), String>;
    /// Restart the session for a different Unix user.
    fn restart_with_uid(&mut self, uid: u32) -> Result<(), String>;
}

struct RealPolkitSession {
    inner: PolkitAgentSession,
}

impl PolkitSessionPort for RealPolkitSession {
    fn next_message(&mut self) -> Result<PamMessage, String> {
        let msg = self.inner.dispatch().map_err(|e| e.to_string())?;
        Ok(match msg {
            PolkitMessage::Request { echo_on, prompt } => PamMessage::Request { echo_on, prompt },
            PolkitMessage::Error(text) => PamMessage::Error(text),
            PolkitMessage::Info(text) => PamMessage::Info(text),
            PolkitMessage::Complete(ok) => PamMessage::Complete(ok),
        })
    }

    fn respond(&mut self, secret: &SecretString) -> Result<(), String> {
        self.inner
            .response(Response {
                password: secret.expose(),
            })
            .map_err(|e| e.to_string())
    }

    fn restart(&mut self) -> Result<(), String> {
        self.inner.restart().map_err(|e| e.to_string())
    }

    fn restart_with_uid(&mut self, uid: u32) -> Result<(), String> {
        self.inner
            .restart_with_uid(UnixUser { uid })
            .map_err(|e| e.to_string())
    }
}

/// Outcome of driving one polkit authentication conversation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthOutcome {
    /// Authentication succeeded.
    Authenticated,
    /// Authentication failed (exhausted retries or helper error).
    Failed,
    /// Authentication was cancelled by the user or by `CancelAuthentication`.
    Cancelled,
}

/// Build the initial [`PromptSpec`] for a polkit authentication request.
#[must_use]
pub fn build_polkit_spec(
    message: &str,
    action_id: &str,
    identities: Vec<IdentityOption>,
) -> PromptSpec {
    let mut description = sanitize_text(message);
    if !action_id.is_empty() {
        let clean_action = sanitize_single_line(action_id);
        if description.is_empty() {
            description = clean_action;
        } else {
            description.push_str("\nAction: ");
            description.push_str(&clean_action);
        }
    }
    PromptSpec {
        mode: PromptMode::Waiting,
        heading: "Authentication required".to_owned(),
        description: (!description.is_empty()).then_some(description),
        warning: None,
        info_lines: Vec::new(),
        placeholder: "Password".to_owned(),
        repeat_placeholder: String::new(),
        continue_label: "Authenticate".to_owned(),
        cancel_label: "Cancel".to_owned(),
        choice_label: None,
        initial_choice: false,
        identities,
        selected_identity: 0,
    }
}

/// Drive a polkit PAM conversation between `session` and `ui` with retries, multi-user
/// switching, and cooperative cancellation.
pub async fn drive_conversation<S: PolkitSessionPort + 'static>(
    ui: Arc<dyn ConversationUi>,
    mut session: S,
    spec: PromptSpec,
    max_retries: u8,
    cancel: CancelToken,
) -> AuthOutcome {
    let identities = spec.identities.clone();
    let (peer, channel) = ConversationPeer::pair();
    let (updates, replies_rx) = peer.into_parts();

    // Bridge blocking reply channel into an async tokio mpsc channel so tokio::select! can
    // race PAM dispatch, user cancel, and external cancellation without busy-polling.
    let (async_reply_tx, mut async_reply_rx) = tokio::sync::mpsc::unbounded_channel();
    let reply_bridge = tokio::task::spawn_blocking(move || {
        while let Ok(reply) = replies_rx.recv() {
            if async_reply_tx.send(reply).is_err() {
                break;
            }
        }
    });

    let ui_cancel = cancel.clone();
    let ui_task = tokio::task::spawn_blocking(move || {
        ui.run_conversation(channel, &ui_cancel);
    });

    if !updates.send(ConversationUpdate::Start(Box::new(spec))) {
        cancel.trigger();
        let _ = ui_task.await;
        let _ = reply_bridge.await;
        return AuthOutcome::Cancelled;
    }

    let mut attempts_left = max_retries.max(1);
    let outcome = loop {
        if cancel.is_cancelled() {
            break AuthOutcome::Cancelled;
        }

        // Dispatch the next PAM message on a blocking worker so we can still cancel immediately.
        let (tx_msg, mut rx_msg) = tokio::sync::oneshot::channel();
        tokio::task::spawn_blocking(move || {
            let res = session.next_message();
            let _ = tx_msg.send((session, res));
        });

        let (returned_session, msg_res) = tokio::select! {
            biased;
            reply = async_reply_rx.recv() => {
                match reply {
                    Some(ConversationReply::Cancel) | None => break AuthOutcome::Cancelled,
                    Some(ConversationReply::SwitchIdentity(_) | ConversationReply::Response(_)) => {
                        match rx_msg.await {
                            Ok((s, r)) => (s, r),
                            Err(_) => break AuthOutcome::Failed,
                        }
                    }
                }
            }
            res = &mut rx_msg => match res {
                Ok(pair) => pair,
                Err(_) => break AuthOutcome::Failed,
            },
        };
        session = returned_session;

        if cancel.is_cancelled() {
            break AuthOutcome::Cancelled;
        }

        let msg = match msg_res {
            Ok(m) => m,
            Err(err) => {
                tracing::warn!(error = %err, "polkit PAM session dispatch failed");
                break AuthOutcome::Failed;
            }
        };

        match msg {
            PamMessage::Info(text) => {
                if !updates.send(ConversationUpdate::Info(text)) {
                    break AuthOutcome::Cancelled;
                }
            }
            PamMessage::Error(text) => {
                if !updates.send(ConversationUpdate::Error(text)) {
                    break AuthOutcome::Cancelled;
                }
            }
            PamMessage::Request { echo_on, prompt } => {
                if !updates.send(ConversationUpdate::Prompt {
                    echo_on,
                    label: prompt,
                }) {
                    break AuthOutcome::Cancelled;
                }

                match async_reply_rx.recv().await {
                    Some(ConversationReply::Response(secret)) => {
                        let _ = updates.send(ConversationUpdate::Waiting);
                        let (tx_res, rx_res) = tokio::sync::oneshot::channel();
                        tokio::task::spawn_blocking(move || {
                            let res = session.respond(&secret);
                            let _ = tx_res.send((session, res));
                        });
                        match rx_res.await {
                            Ok((s, Ok(()))) => session = s,
                            Ok((_, Err(err))) => {
                                tracing::warn!(error = %err, "polkit PAM response failed");
                                break AuthOutcome::Failed;
                            }
                            Err(_) => break AuthOutcome::Failed,
                        }
                    }
                    Some(ConversationReply::SwitchIdentity(idx)) => {
                        let Some(opt) = identities.get(idx) else {
                            continue;
                        };
                        let uid = opt.uid;
                        let _ = updates.send(ConversationUpdate::Waiting);
                        let (tx_res, rx_res) = tokio::sync::oneshot::channel();
                        tokio::task::spawn_blocking(move || {
                            let res = session.restart_with_uid(uid);
                            let _ = tx_res.send((session, res));
                        });
                        match rx_res.await {
                            Ok((s, Ok(()))) => session = s,
                            Ok((_, Err(err))) => {
                                tracing::warn!(uid, error = %err, "failed to switch polkit identity");
                                break AuthOutcome::Failed;
                            }
                            Err(_) => break AuthOutcome::Failed,
                        }
                    }
                    Some(ConversationReply::Cancel) | None => break AuthOutcome::Cancelled,
                }
            }
            PamMessage::Complete(true) => break AuthOutcome::Authenticated,
            PamMessage::Complete(false) => {
                attempts_left = attempts_left.saturating_sub(1);
                if attempts_left == 0 {
                    break AuthOutcome::Failed;
                }
                let _ = updates.send(ConversationUpdate::Error(
                    "Authentication failed, please try again.".to_owned(),
                ));
                let (tx_res, rx_res) = tokio::sync::oneshot::channel();
                tokio::task::spawn_blocking(move || {
                    let res = session.restart();
                    let _ = tx_res.send((session, res));
                });
                match rx_res.await {
                    Ok((s, Ok(()))) => session = s,
                    Ok((_, Err(err))) => {
                        tracing::warn!(error = %err, "failed to restart polkit PAM session");
                        break AuthOutcome::Failed;
                    }
                    Err(_) => break AuthOutcome::Failed,
                }
            }
        }
    };

    let _ = updates.send(ConversationUpdate::Done {
        success: outcome == AuthOutcome::Authenticated,
    });
    cancel.trigger();
    let _ = ui_task.await;
    let _ = reply_bridge.await;
    outcome
}

struct AgentState {
    ui: Arc<dyn ConversationUi>,
    max_retries: u8,
    dialog_slot: Arc<Semaphore>,
    cancels: Mutex<HashMap<String, CancelToken>>,
}

async fn handle_authenticate(
    agent: &AgentState,
    action_id: &str,
    message: &str,
    _icon_name: &str,
    _details: HashMap<&str, &str>,
    cookie: &str,
    identities: Vec<Identity<'_>>,
) -> Result<(), PolkitError> {
    let users: Vec<UnixUser> = identities
        .into_iter()
        .filter_map(|id| id.try_into().ok())
        .collect();
    let Some(first_user) = users.first().copied() else {
        return Err(PolkitError::FailedReason(
            "Polkit offered no Unix user identities".into(),
        ));
    };

    let identity_options: Vec<IdentityOption> = users
        .iter()
        .enumerate()
        .map(|(index, u)| {
            let username = User::from_uid(u.uid.into())
                .ok()
                .flatten()
                .map(|user| user.name)
                .unwrap_or_else(|| format!("uid:{}", u.uid));
            IdentityOption {
                index,
                uid: u.uid,
                username,
            }
        })
        .collect();

    let cancel = CancelToken::new();
    agent
        .cancels
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(cookie.to_owned(), cancel.clone());

    let Ok(_permit) = agent.dialog_slot.acquire().await else {
        agent
            .cancels
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(cookie);
        return Err(PolkitError::Cancelled);
    };

    if cancel.is_cancelled() {
        agent
            .cancels
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(cookie);
        return Err(PolkitError::Cancelled);
    }

    let cookie_owned = cookie.to_owned();
    let session = tokio::task::spawn_blocking(move || {
        PolkitAgentSession::new(first_user, cookie_owned.as_str())
    })
    .await
    .map_err(|_| PolkitError::Failed)?
    .map_err(PolkitError::from)?;

    let spec = build_polkit_spec(message, action_id, identity_options);
    let outcome = drive_conversation(
        agent.ui.clone(),
        RealPolkitSession { inner: session },
        spec,
        agent.max_retries,
        cancel,
    )
    .await;

    agent
        .cancels
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(cookie);

    match outcome {
        AuthOutcome::Authenticated => Ok(()),
        AuthOutcome::Failed => Err(PolkitError::Failed),
        AuthOutcome::Cancelled => Err(PolkitError::Cancelled),
    }
}

async fn handle_cancel(agent: &AgentState, cookie: &str) -> Result<(), PolkitError> {
    if let Some(cancel) = agent
        .cancels
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(cookie)
    {
        cancel.trigger();
    }
    Ok(())
}

/// Register the PolicyKit1 authentication agent for the current session and serve requests.
///
/// # Errors
///
/// Returns [`AppError::Polkit`] if connecting to the system bus or registering the agent fails.
pub async fn serve(ui: Arc<dyn ConversationUi>, config: PolkitConfig) -> Result<(), AppError> {
    let max_retries = config.max_retries.clamp(1, 10);
    let object_path = config.object_path.clone();

    let _connection = polkit_agent_instance(
        move || AgentState {
            ui,
            max_retries,
            dialog_slot: Arc::new(Semaphore::new(1)),
            cancels: Mutex::new(HashMap::new()),
        },
        handle_authenticate,
        handle_cancel,
    )
    .connect(object_path.as_str())
    .await
    .map_err(|e| AppError::Polkit(e.to_string()))?;

    tracing::info!(object_path = %object_path, max_retries, "polkit authentication agent ready");
    std::future::pending::<()>().await;
    Ok(())
}
