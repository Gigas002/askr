use super::*;

#[test]
fn cancel_token_triggers_registered_hook_both_before_and_after() {
    let token = CancelToken::new();
    let woken = Arc::new(AtomicBool::new(false));
    let w = woken.clone();
    token.on_cancel(move || w.store(true, Ordering::SeqCst));
    assert!(!token.is_cancelled());
    assert!(!woken.load(Ordering::SeqCst));

    token.trigger();
    assert!(token.is_cancelled());
    assert!(woken.load(Ordering::SeqCst));

    // Registering a hook after cancellation invokes it immediately.
    let woken_late = Arc::new(AtomicBool::new(false));
    let wl = woken_late.clone();
    token.on_cancel(move || wl.store(true, Ordering::SeqCst));
    assert!(woken_late.load(Ordering::SeqCst));
}

#[test]
fn conversation_channel_delivers_updates_and_wakes() {
    let (peer, chan) = ConversationPeer::pair();
    let woken = Arc::new(AtomicBool::new(false));
    let w = woken.clone();
    chan.set_waker(move || w.store(true, Ordering::SeqCst));

    assert!(peer.send_update(ConversationUpdate::Info("Touch key".into())));
    assert!(woken.load(Ordering::SeqCst));
    assert_eq!(
        chan.updates.recv().unwrap(),
        ConversationUpdate::Info("Touch key".into())
    );

    chan.replies.send(ConversationReply::Cancel).unwrap();
    assert_eq!(peer.try_recv_reply(), Some(ConversationReply::Cancel));
}
