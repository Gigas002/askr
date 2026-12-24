use std::collections::VecDeque;

use crate::prompter::ConversationChannel;

use super::*;

struct FakePolkitSession {
    script: VecDeque<PamMessage>,
    expected_password: String,
    restarts: usize,
    switched_uids: Vec<u32>,
}

impl FakePolkitSession {
    fn new(expected_password: &str, script: impl IntoIterator<Item = PamMessage>) -> Self {
        Self {
            script: script.into_iter().collect(),
            expected_password: expected_password.to_owned(),
            restarts: 0,
            switched_uids: Vec::new(),
        }
    }
}

impl PolkitSessionPort for FakePolkitSession {
    fn next_message(&mut self) -> Result<PamMessage, String> {
        self.script
            .pop_front()
            .ok_or_else(|| "unexpected end of script".to_owned())
    }

    fn respond(&mut self, secret: &SecretString) -> Result<(), String> {
        let ok = secret.expose() == self.expected_password;
        self.script.push_front(PamMessage::Complete(ok));
        Ok(())
    }

    fn restart(&mut self) -> Result<(), String> {
        self.restarts += 1;
        self.script.push_front(PamMessage::Request {
            echo_on: false,
            prompt: "Password: ".to_owned(),
        });
        Ok(())
    }

    fn restart_with_uid(&mut self, uid: u32) -> Result<(), String> {
        self.switched_uids.push(uid);
        self.script.push_front(PamMessage::Request {
            echo_on: false,
            prompt: format!("Password for uid {uid}: "),
        });
        Ok(())
    }
}

struct ScriptedConversationUi {
    replies: Mutex<VecDeque<ConversationReply>>,
    seen_updates: Arc<Mutex<Vec<ConversationUpdate>>>,
}

impl ScriptedConversationUi {
    fn new(
        replies: impl IntoIterator<Item = ConversationReply>,
    ) -> (Arc<Self>, Arc<Mutex<Vec<ConversationUpdate>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        (
            Arc::new(Self {
                replies: Mutex::new(replies.into_iter().collect()),
                seen_updates: seen.clone(),
            }),
            seen,
        )
    }
}

impl ConversationUi for ScriptedConversationUi {
    fn run_conversation(&self, channel: ConversationChannel, _cancel: &CancelToken) {
        while let Ok(update) = channel.updates.recv() {
            let is_done = matches!(update, ConversationUpdate::Done { .. });
            let is_prompt = matches!(update, ConversationUpdate::Prompt { .. });
            self.seen_updates.lock().unwrap().push(update);
            if is_prompt && let Some(reply) = self.replies.lock().unwrap().pop_front() {
                let _ = channel.replies.send(reply);
            }
            if is_done {
                break;
            }
        }
    }
}

#[tokio::test]
async fn authenticates_after_retry_on_wrong_password() {
    let session = FakePolkitSession::new(
        "correct-pw",
        [PamMessage::Request {
            echo_on: false,
            prompt: "Password: ".into(),
        }],
    );
    let (ui, seen) = ScriptedConversationUi::new([
        ConversationReply::Response(SecretString::new("wrong-pw")),
        ConversationReply::Response(SecretString::new("correct-pw")),
    ]);

    let spec = build_polkit_spec("Run root command", "org.freedesktop.policykit.exec", vec![]);
    let outcome = drive_conversation(ui, session, spec, 3, CancelToken::new()).await;

    assert_eq!(outcome, AuthOutcome::Authenticated);
    let updates = seen.lock().unwrap();
    assert!(
        updates
            .iter()
            .any(|u| matches!(u, ConversationUpdate::Error(_)))
    );
    assert!(matches!(
        updates.last(),
        Some(ConversationUpdate::Done { success: true })
    ));
}

#[tokio::test]
async fn supports_fido2_touch_info_without_password_prompt() {
    let session = FakePolkitSession::new(
        "",
        [
            PamMessage::Info("Please touch your FIDO2 security key.".into()),
            PamMessage::Complete(true),
        ],
    );
    let (ui, seen) = ScriptedConversationUi::new([]);
    let spec = build_polkit_spec("Authenticate", "org.test.touch", vec![]);

    let outcome = drive_conversation(ui, session, spec, 3, CancelToken::new()).await;
    assert_eq!(outcome, AuthOutcome::Authenticated);
    let updates = seen.lock().unwrap();
    assert!(
        updates
            .iter()
            .any(|u| matches!(u, ConversationUpdate::Info(t) if t.contains("FIDO2")))
    );
}

#[tokio::test]
async fn supports_switching_identity_mid_conversation() {
    let session = FakePolkitSession::new(
        "root-pw",
        [PamMessage::Request {
            echo_on: false,
            prompt: "Password: ".into(),
        }],
    );
    let (ui, _) = ScriptedConversationUi::new([
        ConversationReply::SwitchIdentity(1),
        ConversationReply::Response(SecretString::new("root-pw")),
    ]);
    let spec = build_polkit_spec(
        "Admin action",
        "org.test.admin",
        vec![
            IdentityOption {
                index: 0,
                uid: 1000,
                username: "alice".into(),
            },
            IdentityOption {
                index: 1,
                uid: 0,
                username: "root".into(),
            },
        ],
    );

    let outcome = drive_conversation(ui, session, spec, 3, CancelToken::new()).await;
    assert_eq!(outcome, AuthOutcome::Authenticated);
}

#[tokio::test]
async fn user_cancel_aborts_authentication() {
    let session = FakePolkitSession::new(
        "pw",
        [PamMessage::Request {
            echo_on: false,
            prompt: "Password: ".into(),
        }],
    );
    let (ui, _) = ScriptedConversationUi::new([ConversationReply::Cancel]);
    let spec = build_polkit_spec("Admin action", "org.test.cancel", vec![]);

    let outcome = drive_conversation(ui, session, spec, 3, CancelToken::new()).await;
    assert_eq!(outcome, AuthOutcome::Cancelled);
}
