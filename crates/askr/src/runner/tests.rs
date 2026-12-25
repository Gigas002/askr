use std::sync::atomic::Ordering;

use askr_app::prompter::ConversationPeer;
use askr_core::SecretString;
use askr_wayland::ScriptedDisplay;

use super::*;

#[test]
fn prompt_runner_renders_handles_typing_and_closes_display() {
    let display = ScriptedDisplay::new([
        PlatformEvent::Configure {
            width: 800,
            height: 600,
            scale: 1.5,
        },
        PlatformEvent::Paste("my-secret".into()),
        PlatformEvent::Key {
            action: KeyAction::Enter,
            modifiers: KeyModifiers::default(),
        },
    ]);
    let closed = display.closed_flag();

    let outcome = run_prompt_on_display(
        display,
        PromptSpec::unlock("Unlock Keyring", Some("Login keyring".into())),
        &Theme::default(),
        Duration::from_secs(10),
        &CancelToken::new(),
    )
    .unwrap();

    assert_eq!(
        outcome,
        PromptOutcome::Submitted {
            secret: Some(SecretString::new("my-secret")),
            choice: false,
        }
    );
    assert!(closed.load(Ordering::SeqCst));
}

#[test]
fn prompt_runner_stops_immediately_when_already_cancelled() {
    let display = ScriptedDisplay::new([]);
    let closed = display.closed_flag();
    let cancel = CancelToken::new();
    cancel.trigger();

    let outcome = run_prompt_on_display(
        display,
        PromptSpec::unlock("Unlock", None),
        &Theme::default(),
        Duration::from_secs(10),
        &cancel,
    )
    .unwrap();

    assert_eq!(outcome, PromptOutcome::Cancelled);
    assert!(closed.load(Ordering::SeqCst));
}

#[test]
fn conversation_runner_drives_pam_prompt_and_sends_reply() {
    let (peer, chan) = ConversationPeer::pair();
    peer.send_update(ConversationUpdate::Start(Box::new(PromptSpec::unlock(
        "Authentication required",
        Some("Run pkexec".into()),
    ))));
    peer.send_update(ConversationUpdate::Prompt {
        echo_on: false,
        label: "Password: ".into(),
    });

    let display = ScriptedDisplay::new([
        PlatformEvent::Configure {
            width: 800,
            height: 600,
            scale: 1.0,
        },
        PlatformEvent::Paste("admin-pw".into()),
        PlatformEvent::Key {
            action: KeyAction::Enter,
            modifiers: KeyModifiers::default(),
        },
        PlatformEvent::Closed,
    ]);
    let closed = display.closed_flag();

    run_conversation_on_display(
        display,
        chan,
        &Theme::default(),
        Duration::from_secs(10),
        &CancelToken::new(),
    )
    .unwrap();

    assert_eq!(
        peer.try_recv_reply(),
        Some(ConversationReply::Response(SecretString::new("admin-pw")))
    );
    assert!(closed.load(Ordering::SeqCst));
}

#[cfg(feature = "pinentry")]
mod pinentry {
    use askr_wayland::{Waker, WaylandError};

    use super::*;

    /// A display on which nothing happens until it is woken.
    struct IdleDisplay {
        wake: mpsc::Sender<()>,
        woken: mpsc::Receiver<()>,
    }

    impl DisplayPort for IdleDisplay {
        fn waker(&self) -> Waker {
            let wake = self.wake.clone();
            Waker::new(move || {
                let _ = wake.send(());
            })
        }

        fn next_event(&mut self) -> Result<PlatformEvent, WaylandError> {
            self.woken.recv().expect("the display holds a sender");
            Ok(PlatformEvent::Wake)
        }

        fn present(&mut self, _: FrameSlice<'_>) -> Result<(), WaylandError> {
            Ok(())
        }

        fn set_cursor(&mut self, _: CursorKind) {}

        fn close(self) {}
    }

    #[test]
    fn expired_watchdog_is_a_timeout() {
        let (wake, woken) = mpsc::channel();
        assert_eq!(
            run_pinentry_on_display(
                IdleDisplay { wake, woken },
                PromptSpec::unlock("Unlock", None),
                &Theme::default(),
                Duration::ZERO,
            ),
            Err(PinentryFailure::TimedOut)
        );
    }

    #[test]
    fn escape_is_a_cancel_not_a_timeout() {
        let display = ScriptedDisplay::new([PlatformEvent::Key {
            action: KeyAction::Escape,
            modifiers: KeyModifiers::default(),
        }]);
        assert_eq!(
            run_pinentry_on_display(
                display,
                PromptSpec::unlock("Unlock", None),
                &Theme::default(),
                Duration::from_secs(3600),
            ),
            Ok(PromptOutcome::Cancelled)
        );
    }

    #[test]
    fn reject_button_reaches_the_client() {
        let key = |action| PlatformEvent::Key {
            action,
            modifiers: KeyModifiers::default(),
        };
        let display = ScriptedDisplay::new([
            PlatformEvent::Configure {
                width: 800,
                height: 600,
                scale: 1.0,
            },
            key(KeyAction::Tab),
            key(KeyAction::Enter),
        ]);
        let spec = PromptSpec {
            reject_label: Some("No".into()),
            ..PromptSpec::confirm("Trust?", None)
        };
        assert_eq!(
            run_pinentry_on_display(display, spec, &Theme::default(), Duration::from_secs(3600)),
            Ok(PromptOutcome::Rejected)
        );
    }
}
