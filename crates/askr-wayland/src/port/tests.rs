use super::*;

#[test]
fn scripted_display_delivers_events_tracks_frames_and_wakes() {
    let mut display = ScriptedDisplay::new([PlatformEvent::Configure {
        width: 1280,
        height: 720,
        scale: 1.0,
    }]);
    let waker = display.waker();
    let closed = display.closed_flag();

    assert_eq!(
        display.next_event().unwrap(),
        PlatformEvent::Configure {
            width: 1280,
            height: 720,
            scale: 1.0,
        }
    );

    waker.wake();
    assert_eq!(display.next_event().unwrap(), PlatformEvent::Wake);
    assert_eq!(display.next_event().unwrap(), PlatformEvent::Closed);

    let pixels = vec![0u8; 16];
    display
        .present(FrameSlice {
            width: 2,
            height: 2,
            stride: 8,
            data: &pixels,
        })
        .unwrap();
    assert_eq!(display.presented_frames(), 1);
    assert_eq!(display.last_frame_size(), Some((2, 2)));

    display.set_cursor(CursorKind::Pointer);
    assert_eq!(display.last_cursor(), CursorKind::Pointer);

    display.close();
    assert!(closed.load(Ordering::SeqCst));
}
