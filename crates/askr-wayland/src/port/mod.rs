//! Display port trait and hand-written [`ScriptedDisplay`] fake for headless testing.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::error::WaylandError;
use crate::event::{CursorKind, PlatformEvent};

#[cfg(test)]
mod tests;

/// Borrowed premultiplied BGRA pixel frame to present onto the Wayland surface.
#[derive(Debug, Clone, Copy)]
pub struct FrameSlice<'a> {
    /// Physical buffer width in pixels.
    pub width: u32,
    /// Physical buffer height in pixels.
    pub height: u32,
    /// Row stride in bytes.
    pub stride: u32,
    /// Premultiplied BGRA pixel bytes.
    pub data: &'a [u8],
}

/// Thread-safe handle that wakes a blocked [`DisplayPort::next_event`] call.
#[derive(Clone)]
pub struct Waker {
    inner: Arc<dyn Fn() + Send + Sync>,
}

impl std::fmt::Debug for Waker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Waker(..)")
    }
}

impl Waker {
    /// Wrap a wakeup closure.
    pub fn new(f: impl Fn() + Send + Sync + 'static) -> Self {
        Self { inner: Arc::new(f) }
    }

    /// Wake the display event loop.
    pub fn wake(&self) {
        (self.inner)();
    }
}

/// Port abstracting the Wayland layer-shell overlay so frontend loops run in tests without a
/// compositor.
pub trait DisplayPort {
    /// Return a thread-safe waker for interrupting [`Self::next_event`].
    fn waker(&self) -> Waker;

    /// Block until the next [`PlatformEvent`] arrives.
    ///
    /// # Errors
    ///
    /// Returns [`WaylandError`] if the display connection fails.
    fn next_event(&mut self) -> Result<PlatformEvent, WaylandError>;

    /// Present a premultiplied BGRA frame onto the surface.
    ///
    /// # Errors
    ///
    /// Returns [`WaylandError`] if buffer allocation or submission fails.
    fn present(&mut self, frame: FrameSlice<'_>) -> Result<(), WaylandError>;

    /// Update the pointer cursor shape.
    fn set_cursor(&mut self, cursor: CursorKind);

    /// Tear down the surface and release exclusive grabs.
    fn close(self);
}

/// Hand-written fake [`DisplayPort`] for deterministic headless UI loop tests.
#[derive(Debug)]
pub struct ScriptedDisplay {
    events: VecDeque<PlatformEvent>,
    woken: Arc<AtomicBool>,
    presented_frames: usize,
    last_frame_size: Option<(u32, u32)>,
    last_cursor: CursorKind,
    closed: Arc<AtomicBool>,
}

impl ScriptedDisplay {
    /// Create a fake display playing back `events` in order.
    #[must_use]
    pub fn new(events: impl IntoIterator<Item = PlatformEvent>) -> Self {
        Self {
            events: events.into_iter().collect(),
            woken: Arc::new(AtomicBool::new(false)),
            presented_frames: 0,
            last_frame_size: None,
            last_cursor: CursorKind::Default,
            closed: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Number of frames presented via [`DisplayPort::present`].
    #[must_use]
    pub fn presented_frames(&self) -> usize {
        self.presented_frames
    }

    /// Physical dimensions of the last presented frame.
    #[must_use]
    pub fn last_frame_size(&self) -> Option<(u32, u32)> {
        self.last_frame_size
    }

    /// Last cursor shape requested via [`DisplayPort::set_cursor`].
    #[must_use]
    pub fn last_cursor(&self) -> CursorKind {
        self.last_cursor
    }

    /// Shared flag turned `true` when [`DisplayPort::close`] is called.
    #[must_use]
    pub fn closed_flag(&self) -> Arc<AtomicBool> {
        self.closed.clone()
    }
}

impl DisplayPort for ScriptedDisplay {
    fn waker(&self) -> Waker {
        let woken = self.woken.clone();
        Waker::new(move || woken.store(true, Ordering::SeqCst))
    }

    fn next_event(&mut self) -> Result<PlatformEvent, WaylandError> {
        if self.woken.swap(false, Ordering::SeqCst) {
            return Ok(PlatformEvent::Wake);
        }
        Ok(self.events.pop_front().unwrap_or(PlatformEvent::Closed))
    }

    fn present(&mut self, frame: FrameSlice<'_>) -> Result<(), WaylandError> {
        self.presented_frames += 1;
        self.last_frame_size = Some((frame.width, frame.height));
        Ok(())
    }

    fn set_cursor(&mut self, cursor: CursorKind) {
        self.last_cursor = cursor;
    }

    fn close(self) {
        self.closed.store(true, Ordering::SeqCst);
    }
}
